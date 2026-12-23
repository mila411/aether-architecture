//! Independent minimization from the initial field. Unlike the forward
//! solver, this instrument keeps a cut, a phase ruler and an outside time.
use aether_ebb::{
    preparation::{fork, pair, waves},
    Cascade, Field, Result,
};

fn direct(u: &Field, x: f64, t: f64) -> f64 {
    assert!(t > 0.);
    let l = u.period();
    let mean = u.momentum() / l;
    let q = (x - mean * t).rem_euclid(l);
    let mut height = 0.;
    let mut origin = 0.;
    let mut best = f64::INFINITY;
    let mut result = f64::NAN;
    for a in u.parts() {
        let v = a.start - mean;
        let m = (a.finish - a.start) / a.width;
        let end = height + a.width * (v + 0.5 * m * a.width);
        for k in [-1., 0., 1.] {
            let offset = q - (origin + k * l);
            let mut consider = |b: f64| {
                let distance = offset - b;
                // Use the nearer endpoint. Cancellation of a full lobe can
                // obscure a primitive gap many orders below its height.
                let level = if b < 0.5 * a.width {
                    height + b * (v + 0.5 * b * m)
                } else {
                    let h = b - a.width;
                    end + h * (a.finish - mean + 0.5 * h * m)
                };
                let cost = level + 0.5 * distance * distance / t;
                if cost < best {
                    best = cost;
                    result = mean + distance / t;
                }
            };
            consider(0.);
            consider(a.width);
            if 1. + t * m > 0. {
                let b = (offset - t * v) / (1. + t * m);
                if b > 0. && b < a.width {
                    consider(b);
                }
            }
        }
        origin += a.width;
        height = end;
    }
    assert!(result.is_finite());
    result
}

// Carry a phase origin solely for this comparison. The production
// evolution intentionally discards it when a part vanishes.
pub(super) fn follow(mut u: Field, t: f64) -> Result<(Field, f64)> {
    let mut left = t;
    let mut origin = 0.;
    loop {
        let f = u.flight()?;
        let dt = f.duration().unwrap_or(left).min(left);
        let change = Some(dt) == f.duration();
        let i = if change { f.kept()[0] } else { 0 };
        let parts = u.parts();
        let old = origin;
        origin += parts[..i].iter().map(|a| a.width).sum::<f64>();
        let r = parts[i];
        let l = parts[(i + parts.len() - 1) % parts.len()];
        let v = if l.finish == r.start {
            r.start
        } else {
            let a = (1. + l.slope() * dt).sqrt();
            let b = (1. + r.slope() * dt).sqrt();
            (b * l.finish + a * r.start) / (a + b)
        };
        origin += dt * v;
        let next = f.at(dt)?;
        // At a slowly moving shock a tiny error in its speed can move
        // the cut by a whole phase. Prefer a surviving smooth seam.
        if l.finish != r.start {
            for (j, p) in next.parts().iter().enumerate() {
                let k = if change { f.kept()[j] } else { j };
                if parts[k].start == parts[(k + parts.len() - 1) % parts.len()].finish
                    && p.start
                        == next.parts()[(j + next.parts().len() - 1) % next.parts().len()].finish
                {
                    origin = old + parts[..k].iter().map(|a| a.width).sum::<f64>() + p.start * dt
                        - next.parts()[..j].iter().map(|a| a.width).sum::<f64>();
                    break;
                }
            }
        }
        if dt == left {
            return Ok((next, origin));
        }
        left -= dt;
        u = next;
    }
}

fn sample(u: &Field, x: f64) -> f64 {
    let mut y = x.rem_euclid(u.period());
    for a in u.parts() {
        if y < a.width {
            return a.start + a.slope() * y;
        }
        y -= a.width;
    }
    u.parts()[0].start
}

fn cases() -> Vec<(&'static str, Field)> {
    let mut fields = vec![
        ("still", Field::through(6., &[0.]).unwrap()),
        ("tie", fork(0.).unwrap()),
        ("biased", fork(-0.25).unwrap()),
        ("pair", pair(0.5).unwrap()),
        ("wide", pair(5.5).unwrap()),
        ("after", Cascade::After.truncate(5).unwrap()),
        (
            "rough",
            Field::through(6., &[1., -2., 0., 1., 3., -1., 0., -2.]).unwrap(),
        ),
        (
            "current",
            Field::through(6., &[3., 0., 2., 3., 5., 1., 2., 0.]).unwrap(),
        ),
        (
            "tilted",
            Field::through(7., &[3., 0., 1., -2., 1., 0., -2., 0.]).unwrap(),
        ),
    ];
    for (name, z) in [("minus", -1.), ("plus", 1.)] {
        let (a, b) = waves(32, z, 0.1).unwrap();
        fields.push((
            name,
            Field::through(
                std::f64::consts::TAU,
                &a.iter().zip(b).map(|(x, y)| x + y).collect::<Vec<_>>(),
            )
            .unwrap(),
        ));
    }
    fields
}

pub fn action() {
    println!("shape,time,probes,shocks,max_error,rms_error");
    for (name, u) in cases() {
        for t in [
            0.125, 0.375, 0.5, 0.625, 0.95, 1., 1.23, 1.53125, 2.5, 5., 11.5, 21., 129.,
        ] {
            let (v, q) = follow(u.clone(), t).unwrap();
            let mut max = 0f64;
            let mut sq = 0.;
            let k = 193;
            for i in 0..k {
                let x = (i as f64 + 0.371173) * u.period() / k as f64;
                let e = sample(&v, x - q) - direct(&u, x, t);
                max = max.max(e.abs());
                sq += e * e;
            }
            println!(
                "{name},{t},{k},{},{max:.12e},{:.12e}",
                v.shocks(),
                (sq / k as f64).sqrt()
            );
        }
    }
}

pub fn stillness() {
    println!("exponent,amplitude,energy,focus,arrival,before,after,direct_before,direct_after,translation_first,translation_shocks");
    for k in [
        0, 1, 2, 4, 8, 12, 16, 24, 32, 40, 48, 60, 80, 120, 160, 200, 240,
    ] {
        let a = 2f64.powi(-k);
        let u = Field::through(6., &[0., a, 0., 0., 0., 0.]).unwrap();
        let focus = u.flight().unwrap().duration().unwrap();
        let mut lo = focus;
        let mut hi = 18. * focus;
        // The moving leading edge crosses the laboratory phase 4.
        for _ in 0..64 {
            let mid = 0.5 * (lo + hi);
            let (v, q) = follow(u.clone(), mid).unwrap();
            if v.parts()[0].width + q >= 4. {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let read = |t: f64| {
            let (v, q) = follow(u.clone(), t).unwrap();
            sample(&v, 4. - q)
        };
        let (p, r) = (6.5 * focus, 7.5 * focus);
        // Linear translation u(x-t) has the same number of jumps
        // as the launch. Trace the leading edge from its support.
        let edge = u.parts()[..2].iter().map(|p| p.width).sum::<f64>();
        assert!(sample(&u, 4. - 1.5) == 0. && sample(&u, 4. - 2.5) > 0.);
        println!(
            "{k},{a:.14e},{:.14e},{focus:.14e},{hi:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{},{}",
            u.energy(),
            read(p),
            read(r),
            direct(&u, 4., p),
            direct(&u, 4., r),
            4. - edge,
            u.shocks()
        );
    }
}

pub fn budgets() {
    println!("shape,time,period,shocks,largest,maximum,motion,ceiling");
    for (name, u) in cases() {
        for t in [
            0.25, 0.5, 0.95, 1., 2., 3., 4., 8., 16., 32., 64., 128., 1024.,
        ] {
            let (v, _) = follow(u.clone(), t).unwrap();
            let f = v.flight().unwrap();
            let j = f.fluxes().iter().map(|g| g.jump()).fold(0f64, f64::max);
            let l = u.period();
            let m = v.energy() - 0.5 * v.momentum().powi(2) / v.period();
            println!(
                "{name},{t},{l:.12e},{},{j:.12e},{:.12e},{m:.12e},{:.12e}",
                v.shocks(),
                l / t,
                l.powi(3) / (24. * t * t)
            );
        }
    }
}

// Two external readings from the moving field and from the action.
// Search only a neighbourhood of the predicted crossing in the negative
// member. The analytic argument, not this search, excludes earlier ones.
fn crossing(start: f64, stop: f64, read: impl Fn(f64) -> Result<f64>) -> Result<f64> {
    let (mut a, mut b) = (start, stop);
    if read(a)? != 0. || read(b)? >= 0. {
        return Err("miss");
    }
    loop {
        let m = a + (b - a) / 2.;
        if m == a || m == b {
            return Ok(b);
        }
        if read(m)? < 0. {
            b = m
        } else {
            a = m
        }
    }
}

pub fn window() {
    println!(
        "exponent,bias,x,energy,before,after,quiet,late,direct,forward,raw_before,raw_after,status"
    );
    for k in 3..=52 {
        let d = 2f64.powi(-k);
        for x in [-0.5f64, 0., 0.5] {
            let date = (5. - x).powi(2) / (2. * d) - 1.;
            let (p, r) = (date * 0.96875, date * 1.03125);
            for b in [-d, 0., d] {
                let u = aether_ebb::preparation::aperture(b).unwrap();
                let at = x - (1. - 2. * b);
                let exact = |t| Ok(direct(&u, at, t));
                let march = |t| {
                    let (v, cut) = follow(u.clone(), t)?;
                    Ok(sample(&v, at - cut))
                };
                let a = exact(p).unwrap();
                let z = exact(r).unwrap();
                let direct_time = super::date((b < 0.).then(|| crossing(p, r, exact).unwrap()));
                let raw = |q: Result<f64>| match q {
                    Ok(v) => v.to_string(),
                    Err(_) => "na".to_string(),
                };
                let (l, h) = (march(p), march(r));
                let forward = if b < 0. {
                    crossing(p, r, march).map(Some)
                } else {
                    Ok(None)
                };
                let (date, status) = match (l, h, forward) {
                    (Ok(l), Ok(h), Ok(t)) => {
                        let fine = l == 0.
                            && (h - z).abs() <= 1e-10 * z.abs()
                            && t.is_none_or(|v| (v / date - 1.).abs() <= 1e-10);
                        (super::date(t), if fine { "agree" } else { "drift" })
                    }
                    (_, _, Err("miss")) => ("na".into(), "miss"),
                    _ => ("na".into(), "invalid"),
                };
                println!(
                    "{k},{b},{x},{},{p},{r},{a},{z},{direct_time},{date},{},{},{status}",
                    u.energy(),
                    raw(l),
                    raw(h)
                );
            }
        }
    }
}

pub fn union() {
    println!("time,parts_a,parts_b,energy_a,energy_b,shocks_a,shocks_b,exact,probes,forward,direct,error");
    let [a, b] = [false, true].map(|r| aether_ebb::preparation::reordered(r).unwrap());
    for t in [
        0.125,
        0.5,
        0.75,
        11. / 14.,
        0.99,
        1.,
        49. / 46.,
        1.25,
        2.,
        3.,
        3.5,
        3.99,
        4.,
        4.125,
        5.,
        10.,
        256.,
        1048576.,
    ] {
        let (x, o) = follow(a.clone(), t).unwrap();
        let (y, p) = follow(b.clone(), t).unwrap();
        let (mut forward, mut independent, mut error) = (0f64, 0f64, 0f64);
        let n = 257;
        for i in 0..n {
            // Merging the two collinear pieces at zero moved the first
            // drawing knot to -3 in A and -1 in B. Restore a common cut.
            let q = 10. * (i as f64 + 0.397) / n as f64;
            let r = sample(&x, q + 3. - o);
            let s = sample(&y, q + 1. - p);
            let m = direct(&a, q + 3., t);
            let k = direct(&b, q + 1., t);
            independent = independent.max((m - k).abs());
            forward = forward.max((r - s).abs());
            error = error.max((r - m).abs()).max((s - k).abs());
        }
        println!(
            "{t},{},{},{},{},{},{},{},{n},{forward:.14e},{independent:.14e},{error:.14e}",
            x.parts().len(),
            y.parts().len(),
            x.energy(),
            y.energy(),
            x.shocks(),
            y.shocks(),
            u8::from(x.parts() == y.parts())
        );
    }
}
