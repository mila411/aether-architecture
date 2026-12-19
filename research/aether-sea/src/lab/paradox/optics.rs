//! Comparisons in the uniform limit. Analytical controls do not supply
//! transport speeds to any lattice time step or train on the test colour.
use super::{law, Check};
use aether_sea::instruments::{Cone, Passage, Standards};
use aether_sea::{
    continuum::{Model, World},
    Law, Sea, Turn,
};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

fn cone(speed: f64, ux: f64) -> Cone {
    Cone {
        speed,
        wind: [ux, 0.],
    }
}
pub(super) fn orbit() -> Check {
    println!(
        "speed,v_over_c,entrained,wind,aberration_angle,x_out,x_back,y_out,y_back,\
              quarter_turn_delay,aberration_error"
    );
    let c = law().shear.unwrap().speed();
    for ratio in [0., 1e-4, 0.2, 0.6, -0.2] {
        for f in [0., 0.25, 0.5, 0.75, 1.] {
            let wind = (f - 1.) * ratio * c;
            let [x, y, _] = cone(c, wind).dial(Standards::default())?;
            // Normal incidence in the local rest frame of the aether.
            let theta = (-wind).atan2(c);
            let expected = (ratio * c).atan2(c);
            println!(
                "{c},{ratio},{f},{wind:.10e},{theta:.10e},{:.12e},{:.12e},{:.12e},\
                  {:.12e},{:.12e},{:.10e}",
                x.out,
                x.back,
                y.out,
                y.back,
                2. * (x.total() - y.total()),
                theta - expected
            );
        }
    }
    Ok(())
}

// Real-frequency, complex-wave-number limit of the actual transport
// equations with relaxation memory stationary on the grid.
// k0=q+i*a, k(U)=k0/(1+U*k0/omega).
fn phase(omega: f64, flow: f64) -> Check<(f64, f64)> {
    let r = law().shear.unwrap().linear_response(omega)?;
    let (q, a) = (r.wavenumber, r.attenuation);
    let u = flow / omega;
    let d = (1. + u * q).powi(2) + (u * a).powi(2);
    Ok((omega * d / (q + u * (q * q + a * a)), a / d))
}
pub(super) fn colours() -> Check {
    println!(
        "omega,flow,c_inf,rest_phase,index,advected_phase,reverse_phase,attenuation,\
            measured_slope,fresnel,wind_if_fresnel,common_fit_residual"
    );
    let c = law().shear.unwrap().speed();
    for v in [0.01, 0.1] {
        let omega = [0.2, 0.5, 1., 2., 4., 8.];
        let predicted = omega.map(|f| 1. - (phase(f, 0.).unwrap().0 / c).powi(2));
        // Best constant fraction if the Fresnel rule is read as literal
        // carriage by a single velocity for all colours.
        let mean = predicted.iter().sum::<f64>() / omega.len() as f64;
        for (w, f) in omega.into_iter().zip(predicted) {
            let a = phase(w, 0.)?.0;
            let (u, t) = phase(w, v)?;
            let b = phase(w, -v)?.0;
            println!(
                "{w},{v},{c},{a:.10e},{:.10e},{u:.10e},{b:.10e},{t:.10e},\
                     {:.10e},{f:.10e},{:.10e},{:.10e}",
                c / a,
                (u - b) / (2. * v),
                f * v,
                (mean - f) * v
            );
        }
    }
    Ok(())
}

// Independent propagation in the high-frequency elastic control.
// Read a travelling sinusoid using the argument of its Fourier coefficient.
fn lattice(n: usize, m: usize, steps: usize, v: f64) -> Check {
    let c = law().shear.unwrap().speed();
    let k = TAU * m as f64 / 16.;
    let h = 16. / n as f64;
    let kh = 2. * (0.5 * h * k).sin() / h;
    let kd = (k * h).sin() / h;
    let law = Law {
        light: c,
        ..Law::default().conservative()
    };
    let amplitude = 1e-7;
    let s = Sea::new([n; 2], h, law, |i, _| {
        let (sn, cs) = (k * i as f64 * h).sin_cos();
        let mut p = Turn::default();
        p.n[3] = amplitude * cs;
        p.n[4] = (1. - p.n[3].powi(2)).sqrt();
        p.p[3] = amplitude * c * kh * sn;
        p.p[4] = -p.p[3] * p.n[3] / p.n[4];
        p
    })?;
    let mut w = World::new(s, Model::default(), |_| ([0.; 2], [v, 0.]))?;
    let angle = |w: &World| {
        let mut a = 0.;
        let mut b = 0.;
        for (i, t) in w.sea().samples()[..n].iter().enumerate() {
            let (s, c) = (k * i as f64 * h).sin_cos();
            a += t.n[3] * c;
            b += t.n[3] * s;
        }
        b.atan2(a)
    };
    let mut last = angle(&w);
    let mut sum = 0.;
    for _ in 0..2 * steps {
        w.step(1. / steps as f64)?;
        let now = angle(&w);
        sum += (now - last).sin().atan2((now - last).cos());
        last = now;
    }
    let speed = sum / (2. * k);
    let predicted = (c * kh + v * kd) / k;
    println!(
        "{n},{m},{steps},{v},{k:.9e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
        kh / k,
        kd / k,
        predicted,
        speed,
        speed - predicted
    );
    Ok(())
}

pub(super) fn transport() -> Check {
    println!("n,harmonic,ticks,wind,k,elastic_ratio,drag_ratio,predicted_phase,phase,error");
    for (n, ticks) in [(16, 32), (16, 64), (32, 64), (64, 64)] {
        for m in [1, 4] {
            for v in [-0.3, 0.3] {
                lattice(n, m, ticks, v)?;
            }
        }
    }
    Ok(())
}

fn error(a: Passage, b: Passage) -> f64 {
    (a.out - b.out).abs().max((a.back - b.back).abs())
}

pub(super) fn calibrate() -> Check {
    println!("training_wind,stage,axial,rate,synchrony,round_trip_gap,axial_round_trip_error,\
         transverse_round_trip_error,one_way_error,diagonal_error,second_colour_error,rotated_wind_error");
    let c = law().shear.unwrap().speed();
    let other = phase(0.5, 0.)?.0;
    let once = Standards::default();
    let base = cone(c, 0.).dial(once)?;
    let red = cone(other, 0.).dial(once)?;
    for u in [0., 0.4, -0.4, 0.8, -0.8] {
        let raw = cone(c, u).dial(once)?;
        let fit = Standards::fit(base[0], raw[0], raw[1])?;
        for (stage, d) in [
            ("bare", once),
            (
                "rod",
                Standards {
                    axial: fit.axial,
                    ..once
                },
            ),
            (
                "rod_clock",
                Standards {
                    synchrony: 0.,
                    ..fit
                },
            ),
            ("local", fit),
        ] {
            let a = cone(c, u).dial(d)?;
            let b = cone(other, u).dial(d)?;
            let rot = Cone {
                speed: c,
                wind: [0., u],
            }
            .dial(d)?;
            let worst = |x: [Passage; 3], y: [Passage; 3]| {
                x.into_iter()
                    .zip(y)
                    .map(|(a, b)| error(a, b))
                    .fold(0., f64::max)
            };
            println!(
                "{u},{stage},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},\
                  {:.12e},{:.12e},{:.12e},{:.12e}",
                d.axial,
                d.rate,
                d.synchrony,
                a[0].total() - a[1].total(),
                a[0].total() - base[0].total(),
                a[1].total() - base[1].total(),
                error(a[0], base[0]),
                error(a[2], base[2]),
                worst(b, red),
                worst(rot, base)
            );
        }
    }
    Ok(())
}

pub(super) fn classes() -> Check {
    println!("resolution,instrument,worlds,distinct,largest_class,rest_class");
    let c = law().shear.unwrap().speed();
    let other = phase(0.5, 0.)?.0;
    let base = cone(c, 0.).dial(Standards::default())?;
    for q in [1e-2, 1e-4, 1e-9] {
        for label in [
            "round",
            "separated",
            "calibrated",
            "second_colour",
            "aberration",
            "winding",
        ] {
            let mut records = Vec::new();
            for i in -8..=8 {
                let u = i as f64 * 0.1;
                let raw = cone(c, u).dial(Standards::default())?;
                let fit = Standards::fit(base[0], raw[0], raw[1])?;
                let trained = cone(c, u).dial(fit)?;
                let held = cone(other, u).dial(fit)?;
                let mut obs = Vec::new();
                let add = |x: &mut Vec<f64>, r: [Passage; 3]| {
                    for p in r {
                        x.extend([p.out, p.back]);
                    }
                };
                match label {
                    "round" => obs.extend(raw.map(Passage::total)),
                    "separated" => add(&mut obs, raw),
                    "calibrated" => add(&mut obs, trained),
                    "second_colour" => {
                        add(&mut obs, trained);
                        add(&mut obs, held);
                    }
                    "aberration" => {
                        add(&mut obs, trained);
                        obs.push((-u).atan2(c));
                    }
                    _ => {
                        // The two endpoints are the same clock after one
                        // winding. There is no second zero to adjust.
                        add(&mut obs, trained);
                        let looped = cone(c, u).pass(
                            [1., 0.],
                            Standards {
                                synchrony: 0.,
                                ..fit
                            },
                        )?;
                        obs.extend([looped.out, looped.back]);
                    }
                }
                records.push(
                    obs.into_iter()
                        .map(|x| (x / q).round() as i64)
                        .collect::<Vec<_>>(),
                );
            }
            let groups = records.iter().collect::<BTreeSet<_>>();
            let count = |r: &Vec<i64>| records.iter().filter(|v| *v == r).count();
            println!(
                "{q},{label},{},{},{},{}",
                records.len(),
                groups.len(),
                groups.iter().map(|r| count(r)).max().unwrap(),
                count(&records[8])
            );
        }
    }
    Ok(())
}
