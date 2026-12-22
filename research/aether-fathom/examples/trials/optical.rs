use super::*;
use aether_spindrift::{Beam, Law as Old, Motion, H};

/// A fresh row of independent, connected light contacts, one per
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

// A fixed taper distributes work to local inertias. Its squared gains
// sum to one and never depend on the incoming mechanical state.
fn inject(a: &mut Line, x: f64, n: usize, sign: f64) -> f64 {
    if n == 0 {
        return 0.;
    }
    let h = a.law().h;
    let drive = Kick {
        radius: 4.,
        rate: 1.,
        tilt: 0.,
    };
    let gain = |y: f64| drive.at(y - x).p.powi(2);
    let weights: f64 = (0..a.sites.len()).map(|i| gain(a.x(i))).sum();
    let (_, work, _) = budget(n, sign);
    let mut inc = 0.;
    for i in 1..a.sites.len() - 1 {
        let w = work * gain(a.x(i)) / weights;
        if w > 0. {
            inc -= a.set_rate(i, sign * (a.sites[i].p.powi(2) + 2. * w / h).sqrt());
        }
    }
    assert!((inc - work).abs() < 1e-10);
    inc
}
pub fn taper() {
    println!("h,left,right,offset,delay,face,light,drive,other,early,count,closed,most,advance,first_x,last_x,first_q,last_q,final,drift");
    for h in [0.2, 0.1, 0.05] {
        let l = Law::new(h);
        let mut trials = vec![];
        if h == 0.2 {
            for left in [40, 48, 56, 60] {
                for right in [40, 48, 56, 60, 62, 64] {
                    for t in [1., 1.5, 2.] {
                        trials.push((left, right, 2., t, 1.));
                    }
                }
            }
        } else {
            for (left, right) in [(48, 62), (56, 56), (60, 60)] {
                for (n, m, x, t, s) in [
                    (left, right, 2., 1.5, 1.),
                    (left, right, 2., 1.5, -1.),
                    (left, 0, 2., 1.5, 1.),
                    (0, right, 2., 1.5, 1.),
                    (left, right, 0., 1.5, 1.),
                    (left, right, -2., 1.5, 1.),
                ] {
                    trials.push((n, m, x, t, s));
                }
            }
        }
        for (n, m, x, t, s) in trials {
            let mut a = Line::new(l, (52. / h).round() as usize);
            let mut drive = inject(&mut a, 0., n, 1.);
            let mut early = 0.;
            for _ in 0..ticks(l, t) {
                a.step();
                early = f64::max(early, ridge(&a).peak.abs());
            }
            drive += inject(&mut a, x, m, s);
            let steps = ticks(l, 44. - t);
            let (mut ev, _) = sequence(&mut a, steps);
            let e = a.energy();
            let count = ev.len();
            ev.retain(|e| e.end <= steps);
            let most = ev.iter().map(|e| e.most).max().unwrap_or(0);
            let inc = ev
                .windows(2)
                .filter(|p| p[1].r.place > p[0].r.place)
                .count();
            let (u, p) = ev.first().map_or((0., 0.), |e| (e.r.place, e.r.peak));
            let (v, q) = ev.last().map_or((0., 0.), |e| (e.r.place, e.r.peak));
            let light = (n + m) as f64 * 4.;
            println!("{h},{n},{m},{x},{t},{s},{light},{drive},{},{early},{count},{},{most},{inc},{u},{v},{p},{q},{e},{}",light-drive,ev.len(),e-drive);
        }
    }
}
