use super::{keel::fourth, table, Check, Path};
use aether_bellows::{
    anvil::{Anvil, Circuit, Snapshot},
    trio::{collide, fixture, serial},
    Load,
};

fn collision(dir: &Path) -> Check {
    let mut out=table(dir,"trio","rear,lead,n,peak,joint_peak,joint_time,touch,release,first_work,contacts,deliveries,s,h,d,work,de,dp")?;
    for k in [32., 64., 128., 256., 512., 1024.] {
        for g in [
            -0.125, -0.03125, -1e-4, -1e-6, 0., 1e-6, 1e-4, 0.03125, 0.125,
        ] {
            for n in [2048, 8192] {
                let mut a = fixture();
                a.rear = k;
                let r = collide(a, g, 1. / n as f64)?;
                let [s, h, d] = r.end.bodies.map(|x| x.v);
                let p = r.report;
                let w = r.end.ledger;
                row!(
                    out,
                    k,
                    g,
                    n,
                    p.peak,
                    p.joint_peak,
                    p.joint_duration,
                    p.first_touch,
                    p.first_release,
                    p.first_work,
                    p.contacts,
                    p.deliveries,
                    s,
                    h,
                    d,
                    w.work,
                    w.max_de,
                    w.max_dp
                );
            }
        }
    }
    let mut seq = table(dir, "serial", "loaded,path,s,h,d,work,de,dp")?;
    for loaded in [false, true] {
        for first in [false, true] {
            let x = serial(first, loaded, 1. / 8192.)?;
            row!(seq, loaded, x.path, x.v[0], x.v[1], x.v[2], x.work, x.de, x.dp);
        }
    }
    Ok(())
}

fn contact(dir: &Path) -> Check {
    let mut start=table(dir,"sections","span,reseat,contact,mirror,ray_direction,energy,projected_gap,x,v_pair,v_die,available,barrier,first_possible")?;
    let mut out=table(dir,"seated","span,rear,depth,drag,n,available,barrier,peak,joint_peak,joint_time,release,first_work,work,loss,contacts,deliveries,de,dp")?;
    for span in [111, 112] {
        let r = fourth(span)?;
        let a = Anvil::default();
        let e = a.available(r.three);
        let v = r
            .three
            .iter()
            .zip(a.mass)
            .map(|(x, m)| x.v * m)
            .sum::<f64>()
            / a.mass.iter().sum::<f64>();
        let bound = r.gap / (r.c - v + (2. * e / a.mass[1]).sqrt());
        row!(
            start,
            span,
            r.seat_time,
            r.contact_time,
            r.mirror_time,
            if r.mirror_time < r.contact_time {
                "right"
            } else {
                "left"
            },
            r.ray_energy,
            r.gap,
            r.three[1].x,
            r.three[1].v,
            r.three[2].v,
            e,
            a.barrier(),
            bound
        );
        for rear in [256., 1024., 4096., 16384.] {
            for depth in [0., 8. / 2048., 9. / 2048., 10. / 2048., 11. / 2048.] {
                for drag in [0., 4096.] {
                    for n in [4096, 8192, 16384] {
                        let m = Anvil {
                            rear,
                            load: Load { depth, drag },
                            ..a
                        };
                        let x = m.press(r.three, 0.5, 1. / n as f64, |_| {})?;
                        let w = x.end.ledger;
                        let p = x.report;
                        row!(
                            out,
                            span,
                            rear,
                            depth,
                            drag,
                            n,
                            e,
                            m.barrier(),
                            p.peak,
                            p.joint_peak,
                            p.joint_duration,
                            p.first_release,
                            p.first_work,
                            w.work,
                            w.loss,
                            p.contacts,
                            p.deliveries,
                            w.max_de,
                            w.max_dp
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

#[derive(Default)]
struct Intervals {
    last: Option<Snapshot>,
    starts: Vec<(f64, f64)>,
    stops: Vec<(f64, f64)>,
}

impl Intervals {
    fn read(&mut self, x: Snapshot, depth: f64) {
        if let Some(p) = self.last {
            let at = |a: f64, b: f64| p.t + (x.t - p.t) * (-a / (b - a));
            let begin = x.began_after(p, depth);
            if let Some(t) = begin {
                self.starts.push((t, p.ledger.work));
            }
            if (p.power > 0. || begin.is_some()) && x.power <= 0. {
                self.stops.push((at(p.closing, x.closing), x.ledger.work));
            }
        }
        self.last = Some(x);
    }
}

fn circuit(dir: &Path) -> Check {
    let mut out=table(dir,"circuit","start,span,port,force,n,cut,initial,contacts,deliveries,touch,release,first_work,peak,joint_time,turns,returns,exits,entry,exit,ray,work,loss,remaining,de,dp")?;
    let mut path = table(
        dir,
        "stroke",
        "start,span,t,compression,closing,rear,power,work,ray_x,ray_speed,thrust",
    )?;
    let mut events = table(
        dir,
        "intervals",
        "start,span,port,force,n,part,begin,end,work",
    )?;
    let mut light = table(
        dir,
        "flight",
        "start,span,force,part,entry,exit,incident,returned,before,after",
    )?;
    for span in [111, 112] {
        let r = fourth(span)?;
        for force in [0.125, 0.5, 1., 2., 4.] {
            let c = Circuit {
                solid: Anvil::default(),
                c: 4.,
                end_mass: 1.,
                force,
            };
            let (fresh, price) = c.launch(span as f64 / 64., 0.72)?;
            for (start, state, cut) in [("third", r.start, 4.5), ("launch", fresh, 10.)] {
                for closed in [false, true] {
                    let port = if closed { "closed" } else { "open" };
                    for n in [8192, 16384] {
                        let mut log = Intervals::default();
                        let mut samples = Vec::new();
                        let trace = closed
                            && n == 16384
                            && ((start == "third" && force == 1.)
                                || (start == "launch" && force == 2.));
                        let mut next = if start == "launch" {
                            0.
                        } else {
                            r.contact_time - 0.05
                        };
                        let stop = if start == "launch" {
                            cut
                        } else {
                            r.contact_time + 0.3
                        };
                        let mut initial = None;
                        let j = c.travel(state, closed, cut, 1. / n as f64, |x| {
                            initial.get_or_insert(x.contact.energy);
                            log.read(x.contact, c.solid.load.depth);
                            if trace && x.contact.t >= next && x.contact.t <= stop {
                                samples.push(x);
                                next += if start == "launch" {
                                    1. / 64.
                                } else {
                                    1. / 1024.
                                };
                            }
                        })?;
                        let initial = initial.ok_or("missing launch")?;
                        if start == "launch" {
                            assert!((price - initial).abs() < 1e-13);
                        }
                        let w = j.end.contact.ledger;
                        let p = j.report;
                        row!(
                            out,
                            start,
                            span,
                            port,
                            force,
                            n,
                            cut,
                            initial,
                            p.contacts,
                            p.deliveries,
                            p.first_touch,
                            p.first_release,
                            p.first_work,
                            p.peak,
                            p.joint_duration,
                            j.turns.len(),
                            j.returns.len(),
                            j.releases.len(),
                            j.returns.first().map(|x| x.contact.t),
                            j.releases.first().map(|x| x.contact.t),
                            j.end.energy,
                            w.work,
                            w.loss,
                            j.end.contact.energy,
                            w.max_de,
                            w.max_dp
                        );
                        assert_eq!(log.starts.len(), p.deliveries);
                        assert_eq!(log.starts.len(), log.stops.len());
                        for (i, ((a, u), (b, v))) in
                            log.starts.into_iter().zip(log.stops).enumerate()
                        {
                            row!(events, start, span, port, force, n, i + 1, a, b, v - u);
                        }
                        if closed && n == 16384 {
                            for (i, x) in j.returns.iter().enumerate() {
                                let after = j.releases.get(i);
                                row!(
                                    light,
                                    start,
                                    span,
                                    force,
                                    i + 1,
                                    x.contact.t,
                                    after.map(|f| f.contact.t),
                                    x.energy,
                                    after.map(|f| f.energy),
                                    x.contact.ledger.work,
                                    after.map(|f| f.contact.ledger.work)
                                );
                            }
                        }
                        for x in samples {
                            let a = x.contact;
                            row!(
                                path,
                                start,
                                span,
                                a.t,
                                a.compression,
                                a.closing,
                                a.rear,
                                a.power,
                                a.ledger.work,
                                x.state.light[0].x,
                                x.speed,
                                x.thrust
                            );
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// First compression of the symmetric approach with unequal stiffnesses.
/// Solve the unloaded two-mode problem before the recess can take power.
fn maximum(k: f64) -> (f64, f64) {
    let trace = 1.5 * (k + 128.);
    let gap = (trace * trace - 8. * k * 128.).sqrt();
    let lo = (trace - gap) / 2.;
    let hi = (trace + gap) / 2.;
    let a = (hi - 192. + k * 0.5) / gap;
    let (u, v) = (lo.sqrt(), hi.sqrt());
    let (mut l, mut r) = (0., 0.2);
    for _ in 0..52 {
        let t = (l + r) / 2.;
        if a * (u * t).cos() + (1. - a) * (v * t).cos() > 0. {
            l = t;
        } else {
            r = t;
        }
    }
    let t = (l + r) / 2.;
    (t, a * (u * t).sin() / u + (1. - a) * (v * t).sin() / v)
}

fn threshold(dir: &Path) -> Check {
    let mut out = table(dir, "onset", "rear,t,unloaded,depth,n,peak,work,de,dp")?;
    let target = fixture().load.depth;
    let (mut l, mut r) = (171., 172.);
    for _ in 0..36 {
        let m = (l + r) / 2.;
        if maximum(m).1 < target {
            l = m;
        } else {
            r = m;
        }
    }
    let center = (l + r) / 2.;
    for k in [
        128.,
        160.,
        171.,
        center - 0.05,
        center - 0.01,
        center + 0.01,
        center + 0.05,
        172.,
        180.,
        192.,
    ] {
        let (t, y) = maximum(k);
        for n in [8192, 16384, 32768] {
            let mut a = fixture();
            a.rear = k;
            let record = collide(a, 0., 1. / n as f64)?;
            let w = record.end.ledger;
            row!(
                out,
                k,
                t,
                y,
                target,
                n,
                record.report.peak,
                w.work,
                w.max_de,
                w.max_dp
            );
        }
    }
    Ok(())
}

/// Count actual engagement with the recessed load separately from intervals
/// of positive transfer and physical contact with the die.
fn engagements(dir: &Path) -> Check {
    let mut out=table(dir,"engage","depth_units,depth,n,contacts,touch,release,engagements,on_1,off_1,on_2,off_2,deliveries,begin_1,end_1,begin_2,end_2,work_1,work_2,total,de,dp")?;
    let state = fourth(112)?.start;
    for i in 36..=41 {
        for n in [4096, 8192, 16384, 32768] {
            let depth = i as f64 / 8192.;
            let mut solid = Anvil::default();
            solid.load.depth = depth;
            let c = Circuit {
                solid,
                end_mass: 1.,
                c: 4.,
                force: 1.,
            };
            let mut log = Intervals::default();
            let (mut on, mut off) = (Vec::new(), Vec::new());
            let j = c.travel(state, false, 1.3, 1. / n as f64, |x| {
                let now = x.contact;
                if let Some(last) = log.last {
                    if (last.compression > depth) != (now.compression > depth) {
                        let t = last.t
                            + (now.t - last.t) * (depth - last.compression)
                                / (now.compression - last.compression);
                        if now.compression > depth {
                            on.push(t);
                        } else {
                            off.push(t);
                        }
                    }
                }
                log.read(now, depth);
            })?;
            assert!(on.len() <= 2 && on.len() == off.len());
            let p = j.report;
            let w = j.end.contact.ledger;
            assert_eq!(p.deliveries, log.stops.len());
            let work: Vec<_> = log
                .starts
                .iter()
                .zip(&log.stops)
                .map(|(a, b)| b.1 - a.1)
                .collect();
            row!(
                out,
                i,
                depth,
                n,
                p.contacts,
                p.first_touch,
                p.first_release,
                on.len(),
                on.first().copied(),
                off.first().copied(),
                on.get(1).copied(),
                off.get(1).copied(),
                p.deliveries,
                log.starts.first().map(|x| x.0),
                log.stops.first().map(|x| x.0),
                log.starts.get(1).map(|x| x.0),
                log.stops.get(1).map(|x| x.0),
                work.first().copied(),
                work.get(1).copied(),
                w.work,
                w.max_de,
                w.max_dp
            );
        }
    }
    Ok(())
}

/// A later contact can overturn a finite observation. Re-run from the
/// original section and keep the sufficient condition separate from the cut.
fn horizon(dir: &Path) -> Check {
    let mut out=table(dir,"horizon","start,span,force,n,cut,contacts,deliveries,second_start,second_work,work,remaining,ray,momentum,die,speed,required,gap,extension,excluded,de,dp")?;
    for span in [111, 112] {
        let r = fourth(span)?;
        for force in [0.125, 0.5, 1., 2., 4.] {
            let c = Circuit {
                solid: Anvil::default(),
                c: 4.,
                end_mass: 1.,
                force,
            };
            for (start, state) in [
                ("third", r.start),
                ("launch", c.launch(span as f64 / 64., 0.72)?.0),
            ] {
                for cut in [24., 48.] {
                    let n = 32768;
                    let mut log = Intervals::default();
                    let j = c.travel(state, true, cut, 1. / n as f64, |x| {
                        log.read(x.contact, c.solid.load.depth)
                    })?;
                    let bound = c.reach(j.end)?;
                    let p = j.report;
                    let a = j.end.contact;
                    assert_eq!(p.deliveries, log.stops.len());
                    let second = log
                        .starts
                        .get(1)
                        .zip(log.stops.get(1))
                        .map(|(x, y)| y.1 - x.1);
                    row!(
                        out,
                        start,
                        span,
                        force,
                        n,
                        cut,
                        p.contacts,
                        p.deliveries,
                        log.starts.get(1).map(|x| x.0),
                        second,
                        a.ledger.work,
                        a.energy,
                        j.end.energy,
                        a.momentum,
                        a.bodies[2].v,
                        bound.speed,
                        bound.required,
                        bound.gap,
                        bound.extension,
                        bound.excluded,
                        a.ledger.max_de,
                        a.ledger.max_dp
                    );
                }
            }
        }
    }
    Ok(())
}

pub fn run(dir: &Path) -> Check {
    horizon(dir)?;
    engagements(dir)?;
    collision(dir)?;
    threshold(dir)?;
    contact(dir)?;
    circuit(dir)
}
