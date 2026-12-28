use super::{table, Check, Path};
use aether_bellows::{
    optics::{opposed, From, Front},
    press::{deliver, listen, point, press, E},
};
use std::f64::consts::PI;

fn spacing(dir: &Path) -> Check {
    let mut out=table(dir,"press","gap,zeta,depth,n,entry,release,overlap,at_entry,peak,release_work,work,left,right,loss,vibration,barrier,de,dp")?;
    let mut single = table(
        dir,
        "single",
        "zeta,depth,incident,peak,work,loss,barrier,vibration,de,dp",
    )?;
    let mut trace = table(
        dir,
        "breath",
        "gap,depth,t,skin_l,skin_r,speed_l,speed_r,thrust_l,thrust_r,q,v,power,work,loss",
    )?;
    for z in [0., 0.05, 0.2] {
        for depth in [0.95e-6, 1.25e-6] {
            let m = press(z, depth)?;
            let t = m.period(E);
            let barrier = 0.125 * m.mass * (PI * depth / t).powi(2);
            for e in [E, 2. * E] {
                let side = Front {
                    from: From::Right,
                    energy: e,
                    gap: 0.,
                };
                let x = m.follow([side], t / 256., Some(8. * t), |_| {})?;
                let w = x.end.ledger;
                row!(
                    single,
                    z,
                    depth,
                    e,
                    x.peak,
                    w.work,
                    w.loss,
                    barrier,
                    x.vibration,
                    w.max_de,
                    w.max_dp
                );
            }
            for i in 0..=64 {
                let g = i as f64 / 16.;
                let pair = opposed(E, g * t * m.c);
                let save = z == 0. && (depth == 0.95e-6 && i % 8 == 0 && i <= 32 || i == 24);
                let mut next = 0.;
                let mut path = Vec::new();
                let x = m.follow(pair, t / 256., Some(8. * t), |s| {
                    if save && s.t >= next {
                        path.push(s);
                        next += t / 64.;
                    }
                })?;
                let w = x.end.ledger;
                row!(
                    out,
                    g,
                    z,
                    depth,
                    256,
                    x.last_entry.t,
                    x.release.t,
                    (x.passage[1].exit - x.last_entry.t).max(0.),
                    x.last_entry.compression,
                    x.peak,
                    x.release.ledger.work,
                    w.work,
                    x.outgoing[0],
                    x.outgoing[1],
                    w.loss,
                    x.vibration,
                    barrier,
                    w.max_de,
                    w.max_dp
                );
                for s in path {
                    row!(
                        trace,
                        g,
                        depth,
                        s.t,
                        s.depth[0],
                        s.depth[1],
                        s.speed[0],
                        s.speed[1],
                        s.thrust[0],
                        s.thrust[1],
                        s.compression,
                        s.closing,
                        s.power,
                        s.ledger.work,
                        s.ledger.loss
                    );
                }
            }
        }
    }
    Ok(())
}

fn after(dir: &Path) -> Check {
    let mut out=table(dir,"after","depth,n,release,tap_l,tap_r,peak_before,q,v,amplitude,predicted,first_work,work_at_release,work_at_cut,left,right,de,dp")?;
    let t = point().period(E);
    let omega = PI / t;
    for depth in [0.95e-6, 1.25e-6] {
        for n in [128, 256, 512, 1024] {
            let m = press(0., depth)?;
            let mut peak: f64 = 0.;
            let mut start = None;
            let mut last = (0., 0.);
            let mut released = false;

            let x = m.follow(opposed(E, 1.5 * t * m.c), t / n as f64, Some(4. * t), |s| {
                if !released {
                    peak = peak.max(s.compression);
                    released = (0..2).all(|j| s.inward[j] < 0. && s.depth[j] <= 0.);
                }
                if s.power > 0. && start.is_none() {
                    start =
                        Some(last.0 + (s.t - last.0) * (depth - last.1) / (s.compression - last.1));
                }
                last = (s.t, s.compression);
            })?;
            // Use only the section where the last ray has left. Free
            // flight to an outward tap can extend either way in time.
            let r = x.release;
            let tap = |j: usize| {
                let d = if j == 0 { 1. } else { -1. };
                let face = r.center + d * r.compression * 0.5;
                let distance = -r.depth[j] - d * face;
                r.t + (0.5 * m.c * t - distance) / m.c
            };

            let v = r.closing / omega;
            let amplitude = r.compression.hypot(v);
            let predicted = (amplitude > depth)
                .then(|| r.t + ((depth / amplitude).asin() - r.compression.atan2(v)) / omega);
            row!(
                out,
                depth,
                n,
                r.t,
                tap(0),
                tap(1),
                peak,
                r.compression,
                r.closing,
                amplitude,
                predicted,
                start,
                r.ledger.work,
                x.end.ledger.work,
                x.outgoing[0],
                x.outgoing[1],
                x.end.ledger.max_de,
                x.end.ledger.max_dp
            );
        }
    }
    Ok(())
}

fn copies(dir: &Path) -> Check {
    use aether_bellows::press::future_bound;
    let mut paths = table(
        dir,
        "path",
        "gap,zeta,depth,path,n,tag,before,quiet,extra,cost,loss,de,dp,quiet_bound,extra_bound",
    )?;
    for (z, g) in [(0., 1.5), (0.05, 1.5), (0.2, 0.)] {
        for d in [0.95e-6, 1.25e-6] {
            for n in [128, 256, 512] {
                let input = deliver(g, z, d, n)?;
                let tag = listen(input.first.outgoing)?;
                let quiet = input.finish("original")?;
                for i in 1..=16 {
                    let path = i as f64 / 4.;
                    let b = input.finish_at("copy", path)?;
                    row!(
                        paths,
                        g,
                        z,
                        d,
                        path,
                        n,
                        tag,
                        input.first.end.ledger.work,
                        quiet.ledger.work,
                        b.ledger.work,
                        b.cost,
                        b.ledger.loss,
                        b.ledger.max_de,
                        b.ledger.max_dp,
                        future_bound(quiet.bodies, d),
                        future_bound(b.bodies, d)
                    );
                }
            }
        }
    }
    Ok(())
}

pub fn run(dir: &Path) -> Check {
    spacing(dir)?;
    after(dir)?;
    copies(dir)
}
