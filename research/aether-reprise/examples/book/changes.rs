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
