use super::passage::DEEP;
use super::*;

pub fn standing() {
    println!("eta,h,dt,t,peak,error_q,error_p,drift,islands,exact_peak,exact_islands");
    for eta in [0.6_f64, 0.8] {
        let omega = (1. - eta * eta).sqrt();
        for h in [0.2, 0.1, 0.05, 0.025] {
            let l = Law::new(h);
            let mut a = Line::new(l, (40. / h).round() as usize);
            let exact = |x: f64, t: f64| {
                let r = eta / (eta * x).cosh();
                let z = r * (omega * t).sin() / omega;
                Rotor {
                    q: 4. * z.atan(),
                    p: 4. * r * (omega * t).cos() / (1. + z * z),
                }
            };
            a.prepare(|x| exact(x, 0.));
            let e = a.energy();
            for j in 1..=80 {
                for _ in 0..ticks(l, 0.25) {
                    a.step();
                }
                let t = j as f64 / 4.;
                let (mut eq, mut ep) = (0_f64, 0_f64);
                for (i, v) in a.sites.iter().enumerate() {
                    let z = exact(a.x(i), t);
                    eq = eq.max((z.q - v.q).abs());
                    ep = ep.max((z.p - v.p).abs());
                }
                let r = ridge(&a);
                let peak = exact(0., t).q;
                println!(
                    "{eta},{h},{},{t},{},{eq},{ep},{},{},{peak},{}",
                    l.dt,
                    r.peak,
                    a.energy() - e,
                    r.islands,
                    flag(peak.abs() > PI)
                );
            }
        }
    }
}

pub fn turns() {
    println!("mode,sub,step,cut_x,old,after,removed,local_error,final,drift,peak,episodes,first_t,first_x,first_q,end_x,undo_error");
    let law = Law::new(0.1);
    let mut a = guide(law, 96., DEEP);
    let initial = a.clone();
    let cut = 1158; // quietest sample in blank 3
    for _ in 0..cut {
        a.step();
    }
    let old = a.energy();
    let centre = 8.25;
    assert!(ridge(&a).peak.abs() < 0.8);
    for mode in [
        "intact", "reverse", "near", "far", "stagger", "quench", "core", "rim",
    ] {
        for sub in if mode == "stagger" {
            vec![1, 2, 4, 8, 16, 32]
        } else {
            vec![1]
        } {
            let law = Law {
                dt: law.dt / sub as f64,
                ..law
            };
            let mut d = Line::new(law, a.origin());
            d.sites.clone_from(&a.sites);
            let (mut removed, mut err) = (0., 0_f64);
            for i in 1..a.sites.len() - 1 {
                let local = (d.x(i) - centre).abs() < 3.;
                let factor = match mode {
                    "reverse" => -1.,
                    "near" if local => -1.,
                    "far" if !local => -1.,
                    "stagger" if i % 2 == 0 => -1.,
                    "quench" => 0.,
                    "core" if local => 0.,
                    "rim" if !local => 0.,
                    _ => 1.,
                };
                removed += d.set_rate(i, factor * a.sites[i].p);
                err = err.max((d.energy_at(i) - a.energy_at(i)).abs())
            }
            let after = d.energy();
            let mut events = vec![];
            let mut peak = 0_f64;
            let mut drift = 0_f64;
            for t in 0..=cut * sub {
                let r = ridge(&d);
                peak = peak.max(r.peak.abs());
                drift = drift.max((after - d.energy()).abs());
                record(&mut events, t, r);
                if t < cut * sub {
                    d.step();
                }
            }
            let undo = d
                .sites
                .iter()
                .zip(&initial.sites)
                .map(|(x, y)| (x.q - y.q).abs() + (x.p + y.p).abs())
                .fold(0., f64::max);
            let (t, x, q) = events.first().map_or((-1., 0., 0.), |e| {
                (e.crown as f64 * law.dt, e.r.place, e.r.peak)
            });
            let y = events.last().map_or(0., |e| e.r.place);
            println!("{mode},{sub},{cut},{centre},{old},{after},{removed},{err},{},{drift},{peak},{},{t},{x},{q},{y},{undo}",d.energy(),events.len());
        }
    }
}
