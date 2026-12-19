use aether_sea::{
    prepare::{self, wrap},
    Law, Result, Sea,
};

fn outside(w: &Sea, centre: [f64; 2], r: f64) -> f64 {
    let [nx, ny] = w.shape();
    let h = w.spacing();
    let mut wave = 0.;
    for (i, c) in w.samples().iter().enumerate() {
        let x = i % nx;
        let y = i / nx;
        let dx = wrap((x as f64 - (nx / 2) as f64) * h - centre[0], h * nx as f64);
        let dy = wrap((y as f64 - (ny / 2) as f64) * h - centre[1], h * ny as f64);
        if dx * dx + dy * dy < r * r {
            continue;
        }
        // Share each bond equally between its endpoints. Crediting
        // only a positive edge would bias this aperture under reflection.
        let strain = [
            ((x + 1) % nx, y),
            ((x + nx - 1) % nx, y),
            (x, (y + 1) % ny),
            (x, (y + ny - 1) % ny),
        ]
        .into_iter()
        .map(|(i, j)| (w.at(i, j).unwrap().n[3] - c.n[3]).powi(2))
        .sum::<f64>();
        wave += 0.5 * (h * c.p[3]).powi(2) + 0.25 * w.law().light.powi(2) * strain;
    }
    wave
}

fn run(name: &str, mut w: Sea, ticks: usize, until: usize) -> Result {
    let dt = 1. / ticks as f64;
    let n = w.shape()[0];
    let h = w.spacing();
    let energy = w.budget().energy;
    let mut exported = 0.;
    let mut previous = None;
    let mut displacement = 0.;
    let mut lit = 0f64;
    let mut min = usize::MAX;
    let mut max = 0;
    for i in 0..=until * ticks {
        if i > 0 {
            exported += w.step(dt)?;
        }
        let p = w.patches();
        if i >= 8 * ticks {
            min = min.min(p.len());
            max = max.max(p.len());
        }
        let a = p
            .iter()
            .max_by(|a, b| a.area.total_cmp(&b.area))
            .copied()
            .unwrap_or_default();
        if p.len() == 1 {
            if let Some(x) = previous {
                displacement += wrap(a.centre[0] - x, h * n as f64);
            } else {
                displacement = a.centre[0];
            }
            previous = Some(a.centre[0]);
        } else {
            previous = None;
        }
        if i % ticks != 0 {
            continue;
        }
        let t = i / ticks;
        let far = outside(&w, a.centre, 4.5);
        lit = lit.max(far);
        if !matches!(
            t,
            0 | 1 | 2 | 4 | 8 | 12 | 16 | 20 | 24 | 32 | 40 | 60 | 80 | 100 | 120 | 160 | 200
        ) {
            continue;
        }
        let b = w.budget();
        let m = w.samples().iter().map(|c| c.hollow()).fold(0., f64::max);
        let err = (b.energy + exported - energy) / energy;
        let x = if p.len() == 1 {
            format!("{displacement:.8e}")
        } else {
            String::new()
        };
        let counts = if t < 8 {
            ",".to_owned()
        } else {
            format!("{min},{max}")
        };
        println!("{name},{n},{h:.6},{ticks},{t},{},{counts},{m:.9e},{x},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{far:.9e},{lit:.9e},{:.9e},{exported:.9e},{err:.9e}",
            p.len(),a.area,a.radius[0],a.radius[1],a.spin,b.spin,b.momentum[0],b.wave,b.energy);
    }
    Ok(())
}

pub fn holes() -> Result {
    println!("case,n,h,ticks,t,count,min_since_8,max_since_8,max_depletion,x,area,width_x,width_y,core_spin,total_spin,px,light,outside,peak_outside,energy,exported,error");
    let k = prepare::luminous();
    for n in [25, 50, 75, 100] {
        run("birth", prepare::cloud(n, k, 0.25, 0.85)?, n / 5, 40)?;
        run(
            "rest_profile",
            prepare::single(n, 15., Law::default(), 0.69, 0.30, 0.25)?,
            n / 5,
            40,
        )?;
    }
    for (name, law, grad, rate, ticks, end) in [
        ("fine_time", k, 0.25, 0.85, 20, 40),
        ("long", k, 0.25, 0.85, 10, 200),
        ("backward", k, -0.25, 0.85, 10, 40),
        ("no_ramp", k, 0., 0.85, 10, 40),
        ("no_spin", k, 0.25, 0., 10, 40),
        ("no_skew", Law::default(), 0.25, 0.85, 10, 40),
        ("no_optics", Law { coupling: 0., ..k }, 0.25, 0.85, 10, 40),
        ("strong_drag", Law { drag: 0.36, ..k }, 0.25, 0.85, 10, 40),
        ("lossless", k.conservative(), 0.25, 0.85, 10, 40),
    ] {
        run(name, prepare::cloud(50, law, grad, rate)?, ticks, end)?;
    }
    Ok(())
}

/// A separate check of inertia, starting a resting hole with no phase
/// gradient. Rotate the *ambient* polarization far from the hole once.
fn incidence(n: usize, sign: f64, strength: f64, skew: Option<f64>) -> Result<Sea> {
    let law = Law {
        skew: skew.unwrap_or(0.),
        ..Law::default()
    };
    let h = 51.2 / n as f64;
    let base = if skew.is_some() {
        prepare::cloud_in(n, 51.2, law, 0., 0.85)?
    } else {
        prepare::single(n, 51.2, law, 0.69, 0., 0.)?
    };
    Sea::new([n, n], h, law, |i, j| {
        let mut v = *base.at(i, j).unwrap();
        let x = (i as f64 - (n / 2) as f64) * h;
        let y = (j as f64 - (n / 2) as f64) * h;
        let dx = x + sign * 11.;
        let q = strength * (-0.5 * ((dx / 1.25).powi(2) + (y / 3.).powi(2))).exp();
        let (s, c) = q.sin_cos();
        let angular = sign * dx * q / 1.25f64.powi(2);
        v.n[3] = s * v.n[4];
        v.n[4] *= c;
        v.p[3] = angular * v.n[4];
        v.p[4] = -angular * v.n[3];
        v
    })
}

// Interior translation and optical momentum flux are distinct. Integrate
// the centred, signed material momentum over a disk attached to the hole.
fn near_momentum(w: &Sea, centre: [f64; 2]) -> [f64; 2] {
    let [nx, ny] = w.shape();
    let h = w.spacing();
    let mut p = [0.; 2];
    for (k, a) in w.samples().iter().enumerate() {
        let (i, j) = (k % nx, k / nx);
        let x = (i as f64 - (nx / 2) as f64) * h - centre[0];
        let y = (j as f64 - (ny / 2) as f64) * h - centre[1];
        if x * x + y * y > 25. {
            continue;
        }
        let left = w.at((i + nx - 1) % nx, j).unwrap();
        let right = w.at((i + 1) % nx, j).unwrap();
        for (d, speed) in a.p.into_iter().enumerate() {
            let term = -0.5 * h * speed * (right.n[d] - left.n[d]);
            p[0] += term;
            if d == 3 {
                p[1] += term;
            }
        }
    }
    p
}

pub fn recoil() -> Result {
    println!("n,sign,strength,t,x,peak,tilt,total_px,near_px,near_optical_px,wave,exported,error,case,cores,skew");
    let source = prepare::luminous().skew;
    for (n, sign, angle, skew) in [
        (128, 1., 0., None),
        (128, 1., 0.125, None),
        (128, 1., 0.25, None),
        (128, -1., 0.25, None),
        (128, 1., -0.25, None),
        (128, 1., 0.5, None),
        (160, 1., 0.25, None),
        (128, 1., 0., Some(source)),
        (128, 1., 0.25, Some(source)),
        (128, -1., 0.25, Some(source)),
        (128, 1., -0.25, Some(source)),
        (160, 1., 0.25, Some(source)),
        (160, 1., -0.25, Some(source)),
        (128, 1., 0.25, Some(0.)),
        (128, 1., -0.25, Some(0.)),
        (128, 1., 0.25, Some(-source)),
        (128, 1., -0.25, Some(-source)),
    ] {
        let birth = skew.is_some();
        let name = if birth { "birth" } else { "rest" };
        let mut w = incidence(n, sign, angle, skew)?;
        let eta = w.law().skew;
        let initial = w.budget().energy;
        let ticks = n / 16;
        let mut heat = 0.;
        for t in (0..=36).step_by(3) {
            if t > 0 {
                heat += w.advance(3 * ticks, 1. / ticks as f64)?;
            }
            let p = w.patches();
            let b = w.budget();
            let err = (b.energy + heat - initial) / initial;
            let [body] = p.as_slice() else {
                if birth && t == 0 && p.is_empty() {
                    // No invented position, aperture or reading before birth.
                    println!("{n},{sign},{angle},{t},,,,{:.9e},,,{:.9e},{heat:.9e},{err:.9e},{name},0,{eta}",b.momentum[0],b.wave);
                    continue;
                }
                return Err("lost the isolated hole");
            };
            let [total, optical] = near_momentum(&w, body.centre);
            println!("{n},{sign},{angle},{t},{:.9e},{:.9e},{:.9e},{:.9e},{total:.9e},{optical:.9e},{:.9e},{heat:.9e},{err:.9e},{name},1,{eta}",
            body.centre[0],body.peak,body.reading.tilt,b.momentum[0],b.wave);
        }
    }
    Ok(())
}
