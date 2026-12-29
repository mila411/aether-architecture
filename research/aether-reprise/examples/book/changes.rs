use super::{
    input::{Road, HIST},
    run::{run, Score, Trial},
};
use std::fmt::Write;
// Only one material constant varies at a time. Time and impact energy
// are observations, never arguments of the receiving force.
pub fn sweep(t: &Road, small: bool) -> String {
    assert!(t.base());
    let mut out=String::from("parameter,value,past,incoming,seat,first_pass,return,work,misses,signs,held,y,strain,quiet,until,visible,last,pair,four,error\n");
    let mut trial = |parameter: &str, value: f64| {
        let mut d = Trial::new("test");
        match parameter {
            "mass" => d.m.mass = value,
            "linear" => d.m.linear = value,
            "cubic" => d.m.cubic = value,
            "loss" => d.m.restitution = value,
            "drag" => d.m.friction = value,
            _ => unreachable!(),
        }
        let cases = std::array::from_fn::<_, 4, _>(|i| run(t, d, i, None));
        let pair = Score::of(&cases[1..3]);
        let all = Score::of(&cases);
        for (i, l) in cases.iter().enumerate() {
            writeln!(out,"{parameter},{value:.16e},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{},{:.16e},{:.16e},{},{},{},{},{},{},{:.16e}",HIST[i],l.paid,l.seat,l.first_pass,l.back,l.returned,l.missed,l.letters(),l.held,l.y,l.strain,l.quiet.start,l.quiet.last,l.visible.start,l.visible.last,pair.valid as u8,all.valid as u8,l.err).unwrap()
        }
    };
    if small {
        for b in [0., 2460., 2461., 3200., 3961., 3962., 4000.] {
            trial("cubic", b)
        }
        for f in [0., 0.0001, 0.0003, 0.01, 0.02] {
            trial("drag", f)
        }
        for m in [0.5, 1., 2.] {
            trial("mass", m)
        }
    } else {
        for i in 0..=256 {
            trial("cubic", f64::from(i) * 25.)
        }
        for b in [2460., 2461., 3961., 3962.] {
            trial("cubic", b)
        }
        for i in 150..=300 {
            trial("linear", f64::from(i) / 500.)
        }
        for i in 40..=160 {
            trial("mass", f64::from(i) / 80.)
        }
        for i in 0..=100 {
            trial("loss", f64::from(i) / 100.)
        }
        for i in 0..=100 {
            trial("drag", f64::from(i) / 200000.)
        }
        for i in 6..=200 {
            trial("drag", f64::from(i) / 10000.)
        }
    }
    out
}

// Follow-up. Can a return leave a distinguishable static mark on the
// same mass? Apply both a mathematical and a finite-resolution test.
pub fn residue(list: &[Road], small: bool) -> String {
    let mut out=String::from("n,mass,drag,steps,edge,past,speed,received,back,work,signs,misses,held,y,strain,margin,quiet,until,read,last,recall,retained,resolved,error\n");
    let mut add = |t: &Road, mass: f64, units: u32, sub: usize, end: bool| {
        let mut d = Trial::new("test");
        d.m.mass = mass;
        d.m.friction = f64::from(units) / 1_000_000.;
        d.end = end;
        d.sub = sub;
        let cases = std::array::from_fn::<_, 4, _>(|i| run(t, d, i, None));
        let score = Score::of(&cases);
        let retained = score.valid
            && cases.iter().all(|l| {
                l.signs.len() == 1
                    && l.missed == 0
                    && l.held > 0
                    && l.held as f64 > l.back
                    && l.strain > 0.
            });
        let resolved = retained && cases.iter().all(|l| l.y.abs() >= super::run::DELTA);
        for (i, l) in cases.iter().enumerate() {
            let margin = d.m.friction - d.m.slope(l.y).abs();
            writeln!(out,"{},{mass},{},{sub},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{},{:.16e},{:.16e},{margin:.16e},{},{},{},{},{},{},{},{:.16e}",
             t.n,d.m.friction,if end{"end"}else{"start"},HIST[i],l.speed,l.paid,l.back,l.returned,l.letters(),l.missed,l.held,l.y,l.strain,
             score.q.start,score.q.last,score.v.start,score.v.last,score.valid as u8,retained as u8,resolved as u8,l.err).unwrap()
        }
    };
    for t in list
        .iter()
        .filter(|t| t.name == "base" && matches!(t.n, 32 | 56 | 64 | 72 | 96 | 128 | 256))
    {
        if t.base() && !small {
            for mass in [0.998, 0.999, 0.9995, 1., 1.0005, 1.001, 1.002] {
                for units in (0..=10).chain([20]) {
                    add(t, mass, units, 1, false)
                }
            }
        }
        for mass in [0.999, 1.001] {
            for sub in [1, 2, 8] {
                for end in [false, true] {
                    if !small && t.base() && sub == 1 && !end {
                        continue;
                    }
                    add(t, mass, 5, sub, end)
                }
            }
        }
    }
    out
}
