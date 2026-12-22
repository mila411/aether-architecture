use super::*;
use aether_spindrift::{Beam, Law as Old, Motion, H};

/// A fresh row of disconnected, independent light contacts, one per
/// input quantum. Divert the paid output to twist instead of also flying it.
fn budget(n: usize, face: f64) -> (f64, f64, f64) {
    let law = Old::default().foam;
    let (mut input, mut work, mut rest) = (0., 0., 0.);
    for _ in 0..n {
        let beam = Beam::new(H * 2., face < 0.);
        let mut m = Motion::default();
        let e = law.encounter(&mut m, beam, true);
        assert!(e.paid());
        input += beam.ray.energy();
        work += e.work;
        rest += e.dump + e.light.power() + e.reflected.energy() + m.energy();
    }
    assert!((input - work - rest).abs() < 1e-10);
    (input, work, rest)
}

/// Higher spatial resolutions use fewer paid contacts per rotor, keeping
/// the integrated drive and its physical extent fixed.
fn side(a: &mut Line, right: bool, face: f64) -> (f64, f64, f64) {
    let h = a.law().h;
    let m = (1.5 / h).round() as usize;
    let gap = (0.1 / h).round() as usize;
    let (input, work, rest) = budget(60, face);
    let mut added = 0.;
    for x in gap + 1..=gap + m {
        let i = if right {
            a.origin() + x
        } else {
            a.origin() - x
        };
        let rate = face * (a.sites[i].p.powi(2) + 2. * work / (h * m as f64)).sqrt();
        added -= a.set_rate(i, rate);
    }
    assert!((added - work).abs() < 1e-10);
    (input, added, rest)
}

pub fn sources() {
    println!("case,h,delay,input,drive,other,max_error,peak,first_t,first_x,first_q,count,closed,last_x,last_q,max_islands,advance");
    for h in [0.1, 0.05, 0.025] {
        let l = Law::new(h);
        for (case, delay, face, left) in [
            ("left", 0., 0., true),
            ("right", 0., 1., false),
            ("same", 0., 1., true),
            ("opposed", 0., -1., true),
            ("late", 0.5, 1., true),
            ("late", 1., 1., true),
            ("late", 1.5, 1., true),
            ("late", 2., 1., true),
            ("late", 2.5, 1., true),
            ("late", 3., 1., true),
        ] {
            let mut a = Line::new(l, (48. / h).round() as usize);
            let (mut input, mut e, mut rest) = if left {
                side(&mut a, false, 1.)
            } else {
                (0., 0., 0.)
            };
            let (mut drift, mut peak) = (0_f64, 0_f64);
            let n = ticks(l, 40.);
            let mut ev = vec![];
            for t in 0..=n {
                if t == ticks(l, delay) && face != 0. {
                    let (i, w, r) = side(&mut a, true, face);
                    input += i;
                    e += w;
                    rest += r;
                }
                let r = ridge(&a);
                peak = peak.max(r.peak.abs());
                record(&mut ev, t, r);
                drift = drift.max((a.energy() - e).abs());
                if t < n {
                    a.step();
                }
            }
            let (t, x, q) = ev.first().map_or((-1., 0., 0.), |e| {
                (e.crown as f64 * l.dt, e.r.place, e.r.peak)
            });
            let count = ev.len();
            ev.retain(|e| e.end <= n);
            let (y, z) = ev.last().map_or((0., 0.), |e| (e.r.place, e.r.peak));
            let most = ev.iter().map(|e| e.most).max().unwrap_or(0);
            let adv = ev
                .windows(2)
                .filter(|p| p[1].r.place > p[0].r.place)
                .count();
            println!("{case},{h},{delay},{input},{e},{rest},{drift},{peak},{t},{x},{q},{count},{},{y},{z},{most},{adv}",ev.len());
        }
    }
}
