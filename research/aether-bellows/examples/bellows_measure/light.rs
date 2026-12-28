use super::{table, Check, Path};
use aether_bellows::{
    optics::{brighter, opposed, From, Front, Reader},
    press::{point, E},
    Load,
};
use aether_keel::{
    fixtures::{scale, WEAK},
    relay::Delay,
};
use std::f64::consts::PI;

const MATERIALS: [(&str, f64, f64); 6] = [
    ("point", 0., 0.),
    ("free", 0., 0.),
    ("slow", 0.5, 0.),
    ("resonant", 1., 0.),
    ("fast", 2., 0.),
    ("damped", 1., 0.2),
];
fn reader(name: &str, a: f64, z: f64) -> Check<Reader> {
    let r = point();
    Ok(if name == "point" {
        r
    } else {
        r.bind(a * PI / r.period(E), z, Load::default())?
    })
}
fn cartesian(dir: &Path) -> Check {
    let mut out = table(
        dir,
        "cartesian",
        "kind,alpha_pi,zeta,gap,n,left,right,entry,exit_l,exit_r,loss,de,dp",
    )?;
    for (name, a, z) in [MATERIALS[0], MATERIALS[3], MATERIALS[4], MATERIALS[5]] {
        let r = reader(name, a, z)?;
        let tau = r.period(E);
        for g in [0., 0.125, 0.5, 0.875, 1.5, 3.] {
            for n in [64, 128, 256, 512] {
                let x = r.expose(opposed(E, r.c * tau * g), tau / n as f64, |_| {})?;
                let [l, h] = x.outgoing;
                let w = x.end.ledger;
                row!(
                    out,
                    if name == "point" { "point" } else { "faces" },
                    a,
                    z,
                    g,
                    n,
                    l,
                    h,
                    x.last_entry.t,
                    x.passage[0].exit,
                    x.passage[1].exit,
                    w.loss,
                    w.max_de,
                    w.max_dp
                );
            }
        }
    }
    Ok(())
}

fn order(dir: &Path) -> Check {
    let mut out=table(dir,"order","kind,alpha_pi,zeta,gap,interval,first_depth,first_rate,compression,closing,overlap,left,right,delta,bin24,bin32,drift,vibration,loss,de,dp")?;
    for (name, a, z) in MATERIALS {
        let r = reader(name, a, z)?;
        let tau = r.period(E);
        for k in -48..=48 {
            let g = k as f64 / 16.;
            let x = r.expose(opposed(E, r.c * tau * g), tau / 512., |_| {})?;
            let [l, h] = x.outgoing;
            let w = x.end.ledger;
            let late = x.last_entry;
            let first = usize::from(k >= 0);
            let overlap = (x.passage[first].exit - late.t).max(0.);
            row!(
                out,
                name,
                a,
                z,
                g,
                late.t,
                late.depth[first],
                late.rate[first],
                late.compression,
                late.closing,
                overlap,
                l,
                h,
                l - h,
                brighter([l, h], 2_f64.powi(-24))?,
                brighter([l, h], 2_f64.powi(-32))?,
                x.end.drift,
                x.vibration,
                w.loss,
                w.max_de,
                w.max_dp
            );
        }
    }
    Ok(())
}

fn relay(dir: &Path) -> Check {
    let mut out=table(dir,"relay","place,shift,x,lead,old_state,old_interval,old_delta,kind,interval,left,right,delta,bin24,bin32,de,dp")?;
    let mut places: Vec<_> = [0.5, 1., 1.5]
        .into_iter()
        .flat_map(|p| [-1. / 2048., 0., 1. / 2048.].map(|z| (p, z)))
        .collect();
    for k in 2..=32 {
        let a = 2_f64.powi(-k);
        places.extend([(1. - a, 0.), (1. + a, 0.)]);
    }
    for (p, z) in places {
        let s = scale("away", "away", p)?;
        let b = s.compare()?.reader;
        assert_eq!(b.v, 0.);
        let old = Delay::centred(2., z, WEAK).launch(s);
        let (status, interval, diff) = match old {
            Ok(y) => {
                assert_eq!(y.incident, [E, E]);
                (
                    "ordered",
                    Some((y.arrivals[0] - y.arrivals[1]).abs()),
                    Some(y.output[0].energy - y.output[1].energy),
                )
            }
            Err("coincident reflections") => ("unresolved", None, None),
            Err(e) => return Err(e.into()),
        };
        let lead = 2. * (b.x - 2. * z);
        for (kind, a, d) in [MATERIALS[0], MATERIALS[3]] {
            let r = reader(kind, a, d)?;
            let y = r.expose(opposed(E, lead), r.period(E) / 512., |_| {})?;
            let [l, h] = y.outgoing;
            row!(
                out,
                p,
                z,
                b.x,
                lead,
                status,
                interval,
                diff,
                kind,
                y.last_entry.t,
                l,
                h,
                l - h,
                brighter(y.outgoing, 2_f64.powi(-24))?,
                brighter(y.outgoing, 2_f64.powi(-32))?,
                y.end.ledger.max_de,
                y.end.ledger.max_dp
            );
        }
    }
    Ok(())
}

fn weak(g: f64) -> f64 {
    if g >= 1. {
        1.
    } else {
        0.5 * (1. - (PI * g).cos()) + PI * 0.25 * (1. - g) * (PI * g).sin()
    }
}

fn limits(dir: &Path) -> Check {
    let mut out = table(
        dir,
        "limits",
        "series,dose,force,gap,lead,tau,left,right,delta,scaled,weak,de,dp",
    )?;
    let base = point();
    let mut grid = Vec::new();
    for k in [-4, -2, 0, 2, 4] {
        let e = E * 2_f64.powi(k);
        for g in [0., 0.125, 0.5, 0.875, 1., 1.5] {
            grid.push(("energy", e, base.force, g));
        }
    }
    for j in 0..=10 {
        let k = 2_f64.powi(j);
        grid.push(("stiffen", E, base.force * k, k / 512.));
        grid.push(("close", E, base.force, 2. / k));
    }
    for j in [0, -2, -4] {
        let scale = 2_f64.powi(j);
        for g in [1.5, 2., 2.5, 3.] {
            grid.push(("ring", E * scale, base.force * scale, g));
        }
    }
    for (series, e, force, g) in grid {
        let r = Reader { force, ..base };
        let (r, limit) = if series == "ring" {
            (
                r.bind(PI / r.period(e), 0., Load::default())?,
                1. - PI * PI * (PI * g).cos() / 16.,
            )
        } else {
            (r, weak(g))
        };
        let t = r.period(e);
        let x = r.expose(opposed(e, g * r.c * t), t / 1024., |_| {})?;
        let [l, h] = x.outgoing;
        row!(
            out,
            series,
            e,
            force,
            g,
            g * r.c * t,
            t,
            l,
            h,
            l - h,
            (l - h) * r.mass * r.c * r.c / (4. * e * e),
            limit,
            x.end.ledger.max_de,
            x.end.ledger.max_dp
        );
    }
    Ok(())
}

fn mask(dir: &Path) -> Check {
    let mut masks=table(dir,"mask","gap,zeta,n,at_minus,at_plus,bracketed,u,left,right,reverse_left,reverse_right,interval,overlap,de,dp")?;
    for g in [0.125, 0.5, 0.875, 1.5] {
        for z in [0., 0.2] {
            let m = reader("faces", 1., z)?;
            let tau = m.period(E);
            for n in [128, 256, 512] {
                let probe =
                    |u, sign: f64| m.ringing(u, opposed(E, g * sign * m.c * tau), tau / n as f64);
                let contrast = |u| -> Check<f64> {
                    let [l, r] = probe(u, 1.)?.outgoing;
                    Ok(l - r)
                };
                let (mut a, mut b) = (-0.05, 0.05);
                let (low, high) = (contrast(a)?, contrast(b)?);
                let bracketed = low * high < 0.;
                if bracketed {
                    for _ in 0..44 {
                        let mid = (a + b) / 2.;
                        if contrast(mid)? * low > 0. {
                            a = mid;
                        } else {
                            b = mid;
                        }
                    }
                }
                let u = (a + b) * 0.5;
                let x = probe(u, 1.)?;
                let y = probe(u, -1.)?;
                let [l, r] = x.outgoing;
                row!(
                    masks,
                    g,
                    z,
                    n,
                    low,
                    high,
                    bracketed,
                    u,
                    l,
                    r,
                    y.outgoing[0],
                    y.outgoing[1],
                    x.last_entry.t,
                    (x.passage[1].exit - x.last_entry.t).max(0.),
                    x.end.ledger.max_de,
                    x.end.ledger.max_dp
                );
            }
        }
    }
    let mut bias = table(
        dir,
        "bias",
        "gap,drift,half_speed,skew,left,right,delta,bin24,bin36,interval,de,dp",
    )?;
    for g in [-0.875, -0.5, -0.125, 0., 0.125, 0.5, 0.875] {
        for (drift, u, skew) in [
            (0., 0., 0.),
            (0., -0.011, 0.),
            (0., -0.009828485, 0.),
            (0., -0.009, 0.),
            (-0.005, 0., 0.),
            (0.005, 0., 0.),
            (0., 0., 1. / 512.),
            (0., 0., -1. / 512.),
        ] {
            let m = Reader {
                drift,
                ..reader("faces", 1., 0.)?
            };
            let tau = m.period(E);
            let mut fronts = opposed(E, g * m.c * tau);
            fronts[0].energy *= 1. + skew;
            fronts[1].energy *= 1. - skew;
            let x = m.ringing(u, fronts, tau / 512.)?;
            let [l, r] = x.outgoing;
            row!(
                bias,
                g,
                drift,
                u,
                skew,
                l,
                r,
                l - r,
                brighter([l, r], 2_f64.powi(-24))?,
                brighter([l, r], 2_f64.powi(-36))?,
                x.last_entry.t,
                x.end.ledger.max_de,
                x.end.ledger.max_dp
            );
        }
    }
    Ok(())
}

fn split(dir: &Path) -> Check {
    let mut out=table(dir,"split","kind,alpha_pi,zeta,drift,gap,one_v,two_v,one_out,two_out,one_internal,two_internal,one_residual,two_residual,overlap,de,dp")?;
    for (name, a, z) in MATERIALS {
        for drift in [0., -0.01, 0.01] {
            let r = Reader {
                drift,
                ..reader(name, a, z)?
            };
            let tau = r.period(E);
            let side = |energy, gap| Front {
                from: From::Left,
                energy,
                gap,
            };
            let x = r.expose([side(2. * E, 0.)], tau / 512., |_| {})?;
            let vx = x.end.drift;
            let ax = x.end.ledger;
            let qx = x.vibration + ax.loss;
            let debt = |v: f64, q: f64| {
                (r.c + v).powi(2) - (r.c + drift).powi(2) - (8. * E - 2. * q) / r.mass
            };
            for g in [0., 0.125, 0.5, 0.875, 1., 1.5, 2.] {
                let y = r.expose([side(E, 0.), side(E, g * r.c * tau)], tau / 512., |_| {})?;
                let vy = y.end.drift;
                let ay = y.end.ledger;
                let qy = y.vibration + ay.loss;
                row!(
                    out,
                    name,
                    a,
                    z,
                    drift,
                    g,
                    vx,
                    vy,
                    x.outgoing[0],
                    y.outgoing.iter().sum::<f64>(),
                    qx,
                    qy,
                    debt(vx, qx),
                    debt(vy, qy),
                    (y.passage[0].exit - y.passage[1].entry).max(0.),
                    ax.max_de.max(ay.max_de),
                    ax.max_dp.max(ay.max_dp)
                );
            }
        }
    }
    Ok(())
}

fn merged(dir: &Path) -> Check {
    let mut out=table(dir,"merged","kind,alpha_pi,zeta,drift,one_v,pair_v,matched_v,one_exit,pair_exit,matched_exit,one_out,pair_out,matched_out,de,dp")?;
    for (name, a, z) in MATERIALS {
        for drift in [0., -0.01, 0.01] {
            let r = Reader {
                drift,
                ..reader(name, a, z)?
            };
            let side = |energy| Front {
                from: From::Left,
                energy,
                gap: 0.,
            };
            let dt = r.period(E) / 512.;
            let one = r.expose([side(2. * E)], dt, |_| {})?;
            let pair = r.expose([side(E); 2], dt, |_| {})?;
            let same = Reader {
                force: 2. * r.force,
                ..r
            }
            .expose([side(2. * E)], dt, |_| {})?;
            let a1 = one.end.ledger;
            let a2 = pair.end.ledger;
            let a3 = same.end.ledger;
            row!(
                out,
                name,
                a,
                z,
                drift,
                one.end.drift,
                pair.end.drift,
                same.end.drift,
                one.release.t,
                pair.release.t,
                same.release.t,
                one.outgoing[0],
                pair.outgoing[0] + pair.outgoing[1],
                same.outgoing[0],
                a1.max_de.max(a2.max_de).max(a3.max_de),
                a1.max_dp.max(a2.max_dp).max(a3.max_dp)
            );
        }
    }
    Ok(())
}

pub fn run(dir: &Path) -> Check {
    cartesian(dir)?;
    order(dir)?;
    relay(dir)?;
    limits(dir)?;
    mask(dir)?;
    merged(dir)?;
    split(dir)
}
