//! No moment hierarchy, RK4, or spectral readout. The grid is a
//! quadrature in the rotating frame. Its cells are never observers.
use super::*;
use crate::lab::phase_grid::{polynomial, sample, Grid};

// Pull every cell face back through the monotone displacement map and
// sum the overlaps with piecewise constant old cells, including the seam.
fn push(p: &mut [f64], dx: f64, kick: [f64; 2]) {
    if kick == [0.; 2] {
        return;
    }
    let old = p.to_vec();
    let inverse = |i: usize| {
        let y = (i as f64 - 0.5) * dx;
        let (mut lo, mut hi) = (y - 0.4, y + 0.4);
        for _ in 0..54 {
            let mid = 0.5 * (lo + hi);
            if mid + displacement(mid, kick) < y {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi) / dx + 0.5
    };
    let mut left = inverse(0);
    for (i, z) in p.iter_mut().enumerate() {
        let right = inverse(i + 1);
        *z = 0.;
        for j in left.floor() as isize..right.ceil() as isize {
            let w = right.min((j + 1) as f64) - left.max(j as f64);
            *z += w * old[j.rem_euclid(old.len() as isize) as usize];
        }
        left = right;
    }
}

fn euler(
    grid: &Grid,
    law: Relaxation,
    p: &[f64],
    [q, v]: [f64; 2],
    out: &mut [f64],
) -> Result<[f64; 2]> {
    let z = grid.moment(p);
    grid.flux(p, z, Drive::default(), grid.law.second * q * q, out)?;
    let dt = grid.dt / law.time;
    Ok([
        q + dt * v,
        v + dt * (z[0] * z[0] + z[1] * z[1] - q - 2. * law.damping * v),
    ])
}

fn look(p: &[f64], dx: f64) -> (usize, usize, Vec<Light>) {
    let mut peaks = Vec::new();
    let (mut n, mut raw) = (0, 0);
    for (i, &v) in p.iter().enumerate() {
        let left = p[(i + p.len() - 1) % p.len()];
        if v > GATE && left <= GATE {
            n += 1;
        }
        if v <= left || v < p[(i + 1) % p.len()] {
            continue;
        }
        raw += 1;
        if v <= GATE {
            continue;
        }
        let [_, a, b, c, d] = polynomial(p, i as isize);
        let (mut lo, mut hi) = (-0.6, 0.6);
        for _ in 0..44 {
            let u = 0.5 * (lo + hi);
            if a + u * (2. * b + u * (3. * c + 4. * d * u)) > 0. {
                lo = u;
            } else {
                hi = u;
            }
        }
        let at = i as f64 + 0.5 * (lo + hi);
        let l = Light {
            early: sample(p, at - APERTURE / dx),
            crest: sample(p, at),
            late: sample(p, at + APERTURE / dx),
        };
        peaks.push(((at * dx + PI).rem_euclid(TAU) - PI, l));
    }
    peaks.sort_by(|a, b| a.0.total_cmp(&b.0));
    (n, raw, peaks.into_iter().map(|x| x.1).collect())
}

pub(super) fn run() -> Result {
    println!("code,cells,dt,t,low,mass_error,q,p,zones,peaks,bright,early_a,crest_a,late_a,early_b,crest_b,late_b");
    let cfg = Setup::default();
    for code in ["00", "+-", "-+"] {
        for (cells, rate) in [(128, 400), (256, 800), (512, 2400)] {
            let grid = Grid::new(cells, rate, cfg.law);
            let mut rho = grid.ripple(cfg.seed);
            let (mut a, mut b) = (vec![0.; cells], vec![0.; cells]);
            let mut state = [0.; 2];
            let (mut low, mut error) = (1_f64, 0_f64);
            for k in 1..=18 * rate {
                let first = euler(&grid, cfg.response, &rho, state, &mut a)?;
                let last = euler(&grid, cfg.response, &a, first, &mut b)?;
                state = std::array::from_fn(|i| 0.5 * (state[i] + last[i]));
                for (v, w) in rho.iter_mut().zip(&b) {
                    *v = 0.5 * (*v + *w);
                }
                let t = k as f64 / rate as f64;
                if t == FIRST || t == LAST {
                    let s = if t == FIRST { cfg.pulse } else { -cfg.pulse };
                    push(&mut rho, grid.dx, signs(code)?.map(|v| s * v));
                }
                let mut total = 0.;
                for &v in &rho {
                    low = low.min(v);
                    total += v;
                }
                error = error.max((total / cells as f64 - 1.).abs());
                if !(low >= 0. && error < 1e-10 && total.is_finite()) {
                    return Err("nonphysical phase grid");
                }
                if k % (rate / 20) != 0 || t < 4. {
                    continue;
                }
                let (n, r, peaks) = look(&rho, grid.dx);
                let show = |i| {
                    if n == peaks.len() {
                        if let Some(l) = peaks.get(i) {
                            let l: &Light = l;
                            return format!("{:.13},{:.13},{:.13}", l.early, l.crest, l.late);
                        }
                    }
                    ",,".to_owned()
                };
                let [q, p] = state;
                println!("{code},{cells},{:.12},{t},{low:.6e},{error:.4e},{q:.12},{p:.12},{n},{r},{},{},{}",grid.dt,peaks.len(),show(0),show(1));
            }
        }
    }
    Ok(())
}
