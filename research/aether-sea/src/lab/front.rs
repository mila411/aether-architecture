//! Reconstruct a section of the observed front. None of this geometry
//! is supplied to the medium, or to an optical clock.
use super::radar::{record_in, Trial};
use aether_sea::{
    chronometer::{read, turns},
    prepare, Result, Sea,
};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};
const N: usize = 32;
const REFERENCE: usize = 14;

fn direction(j: usize) -> [f64; 2] {
    let (s, c) = (TAU * j as f64 / N as f64).sin_cos();
    [c, s]
}

// Cubic interpolation between physical samples of the optical component.
fn cubic([a, b, c, d]: [f64; 4], x: f64) -> f64 {
    b + 0.5 * x * ((c - a) + x * ((2. * a - 5. * b + 4. * c - d) + x * (-a + 3. * b - 3. * c + d)))
}

fn light(w: &Sea, x: f64, y: f64) -> f64 {
    let n = w.shape()[0] / 2;
    let h = w.spacing();
    let (i, j) = (n as f64 + x / h, n as f64 + y / h);
    let row = |b| {
        cubic(
            std::array::from_fn(|a| w.at((i as usize - 1) + a, (j as usize - 1) + b).unwrap().n[3]),
            i.fract(),
        )
    };
    cubic(std::array::from_fn(row), j.fract())
}

// First resolved negative trough when scanning inwards from the exterior.
fn trough(w: &Sea, [x, y]: [f64; 2], [a, b]: [f64; 2]) -> Result<f64> {
    let step = w.spacing() * 0.25;
    let mut r = 23.;
    let value = |u: f64| light(w, x + a * u, y + b * u);
    let mut last = value(r + step);
    let mut mid = value(r);
    while r > 4. {
        let next = value(r - step);
        if mid < -0.001 && mid < last && mid <= next {
            return Ok(r + 0.5 * step * (next - last) / (next - 2. * mid + last));
        }
        r -= step;
        last = mid;
        mid = next;
    }
    Err("no resolved outer trough")
}

/// Axis-aligned conic A x² + B y² + C x = 1. Fit measured points
/// without constraining either axis or the offset. Reflection about x
/// is part of this preparation. Check the residual at every angle.
struct Fit {
    cx: f64,
    a: f64,
    b: f64,
    err: f64,
}
fn fit(radii: &[f64; N]) -> Result<Fit> {
    let mut normal = [[0.; 4]; 3];
    for (j, r) in radii.iter().enumerate() {
        let [x, y] = direction(j).map(|u| u * r);
        let row = [x * x, y * y, x, 1.];
        for (i, line) in normal.iter_mut().enumerate() {
            for k in 0..4 {
                line[k] += row[i] * row[k];
            }
        }
    }
    for i in 0..3 {
        let pivot = normal[i][i];
        if pivot.abs() < 1e-12 {
            return Err("unresolved conic");
        }
        let row = normal[i].map(|x| x / pivot);
        for (k, line) in normal.iter_mut().enumerate() {
            if k != i {
                let factor = line[i];
                for j in 0..4 {
                    line[j] -= factor * row[j];
                }
            }
        }
        normal[i] = row;
    }
    let [xx, yy, x] = normal.map(|r| r[3]);
    if xx <= 0. || yy <= 0. {
        return Err("observed contour was not elliptic");
    }
    let cx = -0.5 * x / xx;
    let c = 1. + xx * cx * cx;
    let a = (c / xx).sqrt();
    let b = (c / yy).sqrt();
    let err = radii
        .iter()
        .enumerate()
        .map(|(j, r)| {
            let [x, y] = direction(j).map(|u| u * r);
            (((x - cx) / a).hypot(y / b) - 1.).abs()
        })
        .fold(0., f64::max);
    Ok(Fit { cx, a, b, err })
}

fn adjustment(ramp: f64, dir: [f64; 2]) -> Result<f64> {
    let o = record_in(Trial::new(ramp, false), dir)?;
    read(&o.first, &o.second)?
        .complete()
        .map(|r| r.correction())
        .ok_or("calibration failed")
}

fn section(
    ramp: f64,
    n: usize,
    ticks: usize,
    front_delta: f64,
    rear_delta: f64,
    diagonal_delta: f64,
) -> Result {
    let mut w = prepare::pair(
        [n, n],
        64. / n as f64,
        prepare::clear(),
        [0., 0.],
        [ramp, 0.],
        0.2,
        false,
    )?;
    let mut trace = Vec::new();
    let mut radii = Vec::new();
    let mut centres = Vec::new();
    for i in 0..=18 * ticks {
        if i != 0 {
            w.step(1. / ticks as f64)?;
        }
        let p = w.patches();
        let [source] = p.as_slice() else {
            return Err("missing front source");
        };
        trace.push(source.reading);
        centres.push(source.centre[0]);
        let mut r = [0.; N];
        if i >= 10 * ticks {
            for (j, d) in r.iter_mut().enumerate() {
                *d = trough(&w, source.centre, direction(j))?;
            }
        }
        radii.push(r);
    }
    let clock = turns(&trace)?;
    let reference = REFERENCE * ticks;
    let lab = radii[reference];
    // Empirical interpolation between two optical adjustments at ±17.
    // Their common response delay cancels. No speed enters this slice.
    let slope = (front_delta - rear_delta) / 34.;
    let mut local = [0.; N];
    let mut times = [0.; N];
    for j in 0..N {
        let x = direction(j)[0];
        let delta = |i: usize| clock[i] - clock[reference] + slope * x * radii[i][j];
        let i = (10 * ticks + 1..clock.len())
            .find(|&i| delta(i - 1) <= 0. && delta(i) >= 0.)
            .ok_or("local wavefront not bracketed")?;
        let f = -delta(i - 1) / (delta(i) - delta(i - 1));
        local[j] = (1. - f) * radii[i - 1][j] + f * radii[i][j];
        times[j] = (i as f64 - 1. + f) / ticks as f64;
    }
    let a = fit(&lab)?;
    let b = fit(&local)?;
    let check = 0.5 * (front_delta + rear_delta) + 17. * FRAC_1_SQRT_2 * slope;
    for j in 0..N {
        let [cos, sin] = direction(j);
        let r = lab[j];
        let s = local[j];
        let x = centres[reference];
        println!("{ramp},{n},{ticks},{REFERENCE},{x:.9e},{:.2},{:.9e},{:.9e},{r:.9e},{:.9e},{:.9e},{:.9e},{s:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{front_delta:.9e},{rear_delta:.9e},{diagonal_delta:.9e},{check:.9e}",
            360.*j as f64/N as f64,x+cos*r,sin*r,times[j],cos*s,sin*s,
            a.cx,a.a,a.b,a.err,b.cx,b.a,b.b,b.err);
    }
    Ok(())
}

pub fn fronts() -> Result {
    println!("ramp,n,ticks,lab_t,source_x,angle,lab_x,lab_y,moving_r,local_lab_t,local_x,local_y,local_r,lab_centre,lab_a,lab_b,lab_residual,local_centre,local_a,local_b,local_residual,forward,backward,diagonal_observed,diagonal_interpolated");
    for ramp in [0., 0.3, 0.5] {
        let front = adjustment(ramp, [1., 0.])?;
        let rear = if ramp == 0. {
            front
        } else {
            adjustment(-ramp, [1., 0.])?
        };
        let diagonal = adjustment(ramp, [FRAC_1_SQRT_2; 2])?;
        section(ramp, 128, 6, front, rear, diagonal)?;
        if ramp == 0.5 {
            section(ramp, 192, 10, front, rear, diagonal)?;
        }
    }
    Ok(())
}
