#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    cross::{trace, AFTER},
    lab::{date, SPEED},
    probe::check,
    recoil::{first, follow},
};
use common::Run;
use std::fmt::Write;
// Every shared, disjoint, one-unit destination in the survey.
const COMMON: [u64; 46] = [
    14, 63, 72, 91, 119, 189, 201, 238, 243, 307, 322, 332, 336, 400, 482, 519, 539, 552, 565, 571,
    577, 581, 610, 631, 649, 651, 734, 740, 806, 898, 939, 992, 1079, 1198, 1266, 1481, 1482, 1514,
    1526, 1542, 1555, 1570, 1624, 1765, 1867, 1948,
];

fn main() {
    let run = Run::start();
    let mut a=String::from("seed,rate,old,site,side,partner,quiet,first,second,meet,ties,dest,a,b,bound,prior,after,absent,distinct,receiver,error\n");
    let mut b = String::from(
        "seed,rate,old,site,side,arm,loose,collapse,last_b,fold,flat,work,at_loss,error\n",
    );
    let mut c = String::from("seed,arm,step,z,v,a,b,disc,side,reserve,places,work,energy\n");
    for seed in COMMON.into_iter().chain([1846, 674, 1589, 976]) {
        if run.small && !matches!(seed, 14 | 91 | 1624 | 1846) {
            continue;
        }
        for rate in [32, 64, 128, 256] {
            let Some(s) = first(seed, SPEED, rate) else {
                writeln!(
                    a,
                    "{seed},{rate},-1,-1,0,false,-1,-1,-1,-1,0,-1,0,0,0,0,0,false,0,0,0"
                )
                .unwrap();
                continue;
            };
            let f = s.first;
            assert_eq!(f.ties, 1);
            if COMMON.contains(&seed) {
                let r = trace(s, SPEED, rate, AFTER);
                let q = r.pair.unwrap_or_default();
                let t = q.meet[1];
                let v = check(s, q, SPEED, rate).unwrap_or_default();
                writeln!(a,"{seed},{rate},{},{},{},{},{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{},{:.12},{:.12},{:.6e}",f.t,f.i,f.side,r.pair.is_some(),date(q.quiet),date(q.own.map(|k|k.t)),date(q.other.map(|k|k.t)),date(t.map(|k|k.t)),t.map_or(0,|k|k.ties),date(t.filter(|k|k.ties==1).map(|k|k.i)),t.map_or(0,|k|k.a),t.map_or(0,|k|k.b),v.bound,v.previous,v.after,v.absent,v.distinct,v.receiver,r.energy_error).unwrap();
            }
            for (arm, relief, limit) in [
                ("free", 0., 0),
                ("half", 0.5, 8),
                ("off", 1., 8),
                ("brief", 1., 1),
            ] {
                let mut last_b = 0.;
                let mut fold = 0;
                let life = follow(s, SPEED, rate, relief, limit * rate, 8, |u| {
                    let h = u.w.bend(f.i);
                    if u.life.collapse.is_none() {
                        last_b = h.b;
                    }
                    if u.life.collapse == Some(u.at) {
                        fold = h.b.signum() as i8;
                    }
                    if rate == 64 && matches!(seed, 1846 | 674 | 1589 | 1624) {
                        writeln!(c,"{seed},{arm},{},{:.12},{:.12},{:.12},{:.12},{:.12},{},{:.12},{},{:.12},{:.12}",u.at,h.z,h.v,h.a,h.b,h.discriminant(),u.side,u.reserve,u.w.places(),u.life.bill,u.w.energy()).unwrap();
                    }
                });
                writeln!(b,"{seed},{rate},{},{},{},{arm},{},{},{last_b:.12},{fold},{},{:.12},{:.12},{:.6e}",f.t,f.i,f.side,date(life.loose),date(life.collapse),date(life.flat),life.bill,life.at_loss,life.err).unwrap();
            }
        }
    }
    run.write("refine", &a);
    run.write("collapse", &b);
    run.write("pressure", &c);
}
