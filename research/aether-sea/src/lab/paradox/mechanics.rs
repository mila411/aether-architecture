use super::{empty, law, material, num, Check, Model, World};
use aether_sea::{
    continuum::{Constraint, Gravity, Mesh, Pair, Reaction},
    prepare,
};
use std::f64::consts::TAU;

fn magnitude(v: Pair) -> f64 {
    v[0].hypot(v[1])
}

// Sine modes live in the support, independent of the published clock
// records. The small-amplitude formula is used only for the comparison.
fn wave(n: usize, steps: usize, ratio: f64, gravity: f64, axis: usize) -> Check {
    let model = Model {
        longitudinal: ratio,
        gravity: if gravity == 0. {
            Gravity::Off
        } else {
            Gravity::Contrast(gravity)
        },
        ..Model::default()
    };
    let k = TAU / 16.;
    let init = |[x, _]: Pair| 1e-4 * (k * x).sin();
    let mut w = World::new(empty(n, 16.)?, model, |q| {
        let mut d = [0.; 2];
        d[axis] = init(q);
        (d, [0.; 2])
    })?;
    let mesh = w.mesh();
    let basis = (0..mesh.cells())
        .map(|i| init(mesh.point(i)))
        .collect::<Vec<_>>();
    let norm = basis.iter().map(|x| x * x).sum::<f64>();
    let kh = 2. * (k * mesh.h() / 2.).sin() / mesh.h();
    let rho = w.sea().law().density();
    let omega2 = (kh * w.speed()).powi(2) * if axis == 0 { ratio.powi(2) } else { 1. }
        - if axis == 0 { rho * gravity } else { 0. };
    let b = w.budget()?;
    let mut last = 1.;
    let mut first = None;
    let mut err = 0f64;
    for j in 1..=4 * steps {
        w.step(1. / steps as f64)?;
        let amp = w
            .displacement()
            .iter()
            .zip(&basis)
            .map(|(d, v)| v * d[axis])
            .sum::<f64>()
            / norm;
        let time = j as f64 / steps as f64;
        if amp < 0. && last >= 0. && first.is_none() {
            first = Some(time - amp / (amp - last) / steps as f64);
        }
        let angle = time * omega2.abs().sqrt();
        let expected = if omega2 < 0. {
            angle.cosh()
        } else {
            angle.cos()
        };
        err = err.max((amp - expected).abs());
        last = amp;
    }
    let end = w.budget()?;
    let pol = if axis == 0 {
        "longitudinal"
    } else {
        "transverse"
    };
    println!(
        "{pol},{n},{steps},{ratio},{gravity},{kh:.10e},{omega2:.10e},{},{last:.10e},\
         {err:.10e},{:.10e},{:.10e},{:.10e}",
        num(first),
        end.min_density,
        end.max_density,
        end.energy - b.energy
    );
    Ok(())
}
pub(super) fn modes() -> Check {
    println!(
        "polarisation,n,ticks,longitudinal_ratio,gravity,k_grid,omega_squared,first_zero,\
              amplitude_at_4,max_error,min_density,max_density,energy_residual"
    );
    for ratio in [0., 1., 2., 6.] {
        for axis in 0..2 {
            wave(16, 40, ratio, 0., axis)?;
        }
    }
    for g in [0.4, 2.4, 4.] {
        for axis in 0..2 {
            wave(16, 40, 1., g, axis)?;
        }
    }
    for (n, r) in [(16, 80), (32, 80)] {
        for g in [0., 4.] {
            wave(n, r, 1., g, 0)?;
        }
    }
    Ok(())
}

pub(super) fn gravity() -> Check {
    println!(
        "case,n,source_mean,solvable,removed_mean,initial_gravity,end_gravity,\
              min_density,max_density,cores,gap_start,gap_end,flow,heat,residual"
    );
    for (name, n, loaded, model) in [
        (
            "literal",
            32,
            false,
            Model {
                gravity: Gravity::Literal(0.05),
                ..Model::default()
            },
        ),
        (
            "uniform",
            32,
            false,
            Model {
                gravity: Gravity::Contrast(0.05),
                ..Model::default()
            },
        ),
        ("off", 32, true, Model::default()),
        (
            "support_only",
            32,
            true,
            Model {
                gravity: Gravity::Contrast(0.05),
                loading: 0.,
                ..Model::default()
            },
        ),
        (
            "contrast",
            32,
            true,
            Model {
                gravity: Gravity::Contrast(0.05),
                ..Model::default()
            },
        ),
        (
            "incompressible",
            32,
            true,
            Model {
                gravity: Gravity::Contrast(0.05),
                constraint: Constraint::Solenoidal,
                ..Model::default()
            },
        ),
        ("off", 64, true, Model::default()),
        (
            "contrast",
            64,
            true,
            Model {
                gravity: Gravity::Contrast(0.05),
                ..Model::default()
            },
        ),
    ] {
        let sea = if loaded {
            prepare::pair([n; 2], 32. / n as f64, law(), [12., 0.], [0.; 2], 0., true)?
        } else {
            empty(n, 32.)?
        };
        let mean = sea.law().density()
            * (1.
                + model.loading * sea.samples().iter().map(|c| c.hollow()).sum::<f64>()
                    / (n * n) as f64);
        let mut w = match World::new(sea, model, |_| ([0.; 2], [0.; 2])) {
            Ok(w) => w,
            Err("periodic gravity cannot carry a nonzero mean density") if name == "literal" => {
                println!("{name},{n},{mean:.10e},false,,,,,,,,,,,");
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        let gap = |w: &World| match w.sea().patches().as_slice() {
            [a, b] => Some(prepare::wrap(a.centre[0] - b.centre[0], 32.).abs()),
            _ => None,
        };
        let a = gap(&w);
        let start = w.budget()?;
        let book = w.advance(4 * n, 1. / n as f64)?;
        let end = w.budget()?;
        println!(
            "{name},{n},{mean:.10e},true,{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},\
              {},{},{},{:.10e},{:.10e},{:.10e}",
            start.removed_density,
            start.gravity,
            end.gravity,
            end.min_density,
            end.max_density,
            w.sea().patches().len(),
            num(a),
            num(gap(&w)),
            end.flow.rms,
            book.heat,
            book.residual(start.energy, end.energy)
        );
    }
    Ok(())
}

pub(super) fn pressure() -> Check {
    println!(
        "case,n,constraint,div_rms,curl_rms,mean_x,speed_rms,core_slip,far_speed,\
             distant_peak,removed_fraction,field_change_after_second_projection"
    );
    for n in [16, 32, 64] {
        let m = Mesh::new(n, 32. / n as f64)?;
        for (case, point) in [("impulse", true), ("moving_disk", false)] {
            let mut trial = Vec::new();
            for i in 0..m.cells() {
                let r = magnitude(m.point(i));
                let weight = if point {
                    if r < 0.1 {
                        1.
                    } else {
                        0.
                    }
                } else {
                    ((6. - r) / 2.).clamp(0., 1.)
                };
                trial.push([weight, 0.]);
            }
            let energy = trial.iter().map(|v| magnitude(*v).powi(2)).sum::<f64>();
            for c in [
                Constraint::Free,
                Constraint::Solenoidal,
                Constraint::Potential,
                Constraint::Both,
            ] {
                let mut other = trial.clone();
                let removed = m.project(&mut other, c)?;
                let b = m.measure(&other)?;
                let (mut near, mut far, mut rn, mut rf, mut peak) = (0., 0., 0., 0., 0f64);
                for (i, &v) in other.iter().enumerate() {
                    let r = magnitude(m.point(i));
                    if r <= if point { 0.1 } else { 4. } {
                        near += magnitude([v[0] - 1., v[1]]).powi(2);
                        rn += 1.;
                    }
                    if r >= 12. {
                        far += magnitude(v).powi(2);
                        rf += 1.;
                        peak = peak.max(magnitude(v));
                    }
                }
                let diff = m.project(&mut other, c)?.sqrt();
                println!(
                    "{case},{n},{c:?},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},\
                    {:.10e},{peak:.10e},{:.10e},{diff:.10e}",
                    b.divergence,
                    b.curl,
                    b.mean[0],
                    b.rms,
                    (near / rn).sqrt(),
                    (far / rf).sqrt(),
                    removed / energy
                );
            }
        }
    }
    Ok(())
}

pub(super) fn wind() -> Check {
    println!(
        "case,n,ramp,constraint,drag,cores,x,speed,core_flow_x,slip,far_rms,\
              divergence,curl,heat,rejected,residual"
    );
    for (tag, n, k, c, drag) in [
        ("free", 32, 0.25, Constraint::Free, 0.),
        ("rest", 32, 0., Constraint::Free, 0.12),
        ("moving", 32, 0.25, Constraint::Free, 0.12),
        ("reverse", 32, -0.25, Constraint::Free, 0.12),
        ("solenoidal", 32, 0.25, Constraint::Solenoidal, 0.12),
        ("potential", 32, 0.25, Constraint::Potential, 0.12),
        ("both", 32, 0.25, Constraint::Both, 0.12),
        ("strong", 32, 0.25, Constraint::Free, 0.8),
        ("moving", 64, 0.25, Constraint::Free, 0.12),
        ("both", 64, 0.25, Constraint::Both, 0.12),
    ] {
        let sea = prepare::pair([n; 2], 24. / n as f64, law(), [0.; 2], [k, 0.], 0., false)?;
        let model = Model {
            constraint: c,
            drag,
            ..Model::default()
        };
        let mut w = World::new(sea, model, |_| ([0.; 2], [0.; 2]))?;
        let start = w.budget()?;
        let t = n;
        let book = w.advance(4 * t, 1. / t as f64)?;
        let state = w.budget()?;
        let centers = w.sea().patches();
        let x = match centers.as_slice() {
            [one] => Some(one.centre[0]),
            _ => None,
        };
        let mut far = 0.;
        let mut total = 0.;
        let (mut rate, mut mass) = (0., 0.);
        for (i, u) in w.site_velocity()?.into_iter().enumerate() {
            let s = w.sea().samples()[i].hollow();
            let [a, b] = w.mesh().point(i);
            if a.hypot(b) > 9. {
                far += magnitude(u).powi(2);
                total += 1.;
            }
            rate += u[0] * s * s;
            mass += s * s;
        }
        let v = rate / mass;
        let speed = x.map(|a| a / 4.);
        println!(
            "{tag},{n},{k},{c:?},{drag},{},{},{},{v:.10e},{},{:.10e},{:.10e},\
             {:.10e},{:.10e},{:.10e},{:.10e}",
            centers.len(),
            num(x),
            num(speed),
            num(speed.map(|s| s - v)),
            (far / total).sqrt(),
            state.flow.divergence,
            state.flow.curl,
            book.heat,
            book.rejected,
            book.residual(start.energy, state.energy)
        );
    }
    Ok(())
}

pub(super) fn contact() -> Check {
    println!(
        "case,backing,n,ticks,wind,induction,drag,material_x,material_y,support_x,\
        support_y,missing_x,missing_y,initial_total_x,end_total_x,heat,contact_heat,work,\
        residual_without_work,residual,light,tilt"
    );
    for r in [Reaction::Mutual, Reaction::Clamped] {
        for (tag, n, ticks, u, ind, drag) in [
            ("dark", 32, 32, 0.16, 0., 0.),
            ("induction", 32, 32, 0.16, 0.6, 0.),
            ("drag", 32, 32, 0.16, 0., 0.05),
            ("both", 32, 32, 0.16, 0.6, 0.05),
            ("both", 32, 64, 0.16, 0.6, 0.05),
            ("both", 64, 64, 0.16, 0.6, 0.05),
            ("reverse", 32, 32, -0.16, 0.6, 0.05),
        ] {
            let mut k = law();
            k.coupling = 0.;
            let sea = prepare::pair([n; 2], 24. / n as f64, k, [0.; 2], [0.25, 0.], 0.08, false)?;
            let model = Model {
                reaction: r,
                induction: ind,
                drag,
                ..material()
            };
            let mut w = World::new(sea, model, |_| ([0.; 2], [u, 0.]))?;
            let a = w.budget()?;
            let b = w.advance(2 * ticks, 1. / ticks as f64)?;
            let e = w.budget()?;
            let tilt = match w.sea().patches().as_slice() {
                [one] => Some(one.reading.tilt),
                _ => None,
            };
            let (p, q) = (b.material, b.support);
            println!(
                "{tag},{r:?},{n},{ticks},{u},{ind},{drag},{:.10e},{:.10e},{:.10e},\
              {:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},\
              {:.10e},{:.10e},{}",
                p[0],
                p[1],
                q[0],
                q[1],
                p[0] + q[0],
                p[1] + q[1],
                a.momentum[0],
                e.momentum[0],
                b.heat,
                b.contact_heat,
                b.work,
                e.energy - a.energy + b.heat + b.rejected,
                b.residual(a.energy, e.energy),
                w.sea().budget().wave,
                num(tilt)
            );
        }
    }
    Ok(())
}

// An exterior problem checks which part of the disk result depends on
// imposing the constraints even inside the body. Unit radius, unit speed.
// Sample polar components of four trial fields. Differentiate numerically
// away from the surface, with the same sensor for all four.
pub(super) fn exterior() -> Check {
    println!("case,radial_steps,normal_slip,tangent_slip,far_rms,divergence_rms,curl_rms");
    for n in [16, 32, 64, 128] {
        let dr = 4. / n as f64;
        let da = TAU / (2 * n) as f64;
        for case in ["uniform", "dipole", "potential", "stream"] {
            let v = |r: f64, a: f64| {
                let (s, c) = a.sin_cos();
                let z = r - 1.;
                let f = (1. + z) * (-z).exp();
                let df = -z * (-z).exp();
                match case {
                    "uniform" => [c, -s],
                    "dipole" => [c / (r * r), s / (r * r)],
                    "potential" => [(f + r * df) * c, -f * s],
                    _ => [f * c, -(f + r * df) * s],
                }
            };
            let (mut normal, mut tangent, mut far, mut div, mut curl, mut weight) =
                (0., 0., 0., 0., 0., 0.);
            for j in 0..(2 * n) {
                let a = da * j as f64;
                let wall = v(1., a);
                normal += (wall[0] - a.cos()).powi(2);
                tangent += (wall[1] + a.sin()).powi(2);
                far += magnitude(v(16., a)).powi(2);
                for i in 1..n {
                    let r = 1. + i as f64 * dr;
                    let radial = |k: usize| {
                        ((r + dr) * v(r + dr, a)[k] - (r - dr) * v(r - dr, a)[k]) / (2. * dr)
                    };
                    let angular = |k: usize| (v(r, a + da)[k] - v(r, a - da)[k]) / (2. * da);
                    div += (radial(0) + angular(1)).powi(2) / r;
                    curl += (radial(1) - angular(0)).powi(2) / r;
                    weight += r;
                }
            }
            let rms = |x: f64| (x / (2 * n) as f64).sqrt();
            println!(
                "{case},{n},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
                rms(normal),
                rms(tangent),
                rms(far),
                (div / weight).sqrt(),
                (curl / weight).sqrt()
            );
        }
    }
    Ok(())
}
