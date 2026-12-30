#![forbid(unsafe_code)]
//! Charge the response to a mechanical slide. The same material is
//! used on the initial release, the long wait and the later read.
mod common;
use aether_skein::{
    joint::{prepare, read},
    probe::Keep,
    B,
};
use common::{Error, Output};
use std::io::Write;
fn at(n: Option<usize>) -> i64 {
    n.map_or(-1, |n| n as i64)
}
fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let mut f=out.file("joint.csv","id,q,law,a,c,limit,keep,speed,pre_bound,pre_mech,pre_max,pre_slip,pre_skin,pre_body,pre_path,before,exported,cost,after_kick,hand,offset,offset_first,offset_exit,peak,slip,dry,read_mech,force_bound,min_cap,radius,read_bound,error")?;
    let mut id = 0;
    for q in [2, 4, 8, 16] {
        for law in ["warm", "swell", "flex"] {
            if q > 8 && law != "warm" {
                continue;
            }
            for limit in [16., 5.5] {
                for (a, c) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                    if q >= 8 && a > 0 {
                        continue;
                    }
                    let skip = out.sample && !(q == 2 && a == -1 && law == "warm");
                    let (w, book) = prepare(a, c, q, law, limit, if skip { 0 } else { 64 })?;
                    let pre = w.total();
                    let b = w.heads()[B];
                    let m = w.materials()[B];
                    for keep in [
                        Keep::Whole,
                        Keep::Motion,
                        Keep::Both,
                        Keep::PathHeat,
                        Keep::NoPathHeat,
                        Keep::Local,
                        Keep::Together,
                        Keep::None,
                    ] {
                        for scale in [85, 86, 87, 89, 90] {
                            if (limit > 10. && scale > 87) || (limit < 10. && scale < 89) {
                                continue;
                            }
                            if q >= 8 && ![87, 89].contains(&scale) {
                                continue;
                            }
                            id += 1;
                            if skip {
                                continue;
                            }
                            let speed = scale as f64 / 16.;
                            let v = read(&w, keep, speed, 8)?;
                            let p = v.book.offset[B];
                            let e = v.after.total().mechanical;
                            let bound = (2. * m.shear * (e + 1e-10 * (1. + e))).sqrt();
                            let min_cap = m.limit / (1. + m.weaker);
                            let r = v.after.radius().into_iter().fold(0., f64::max);
                            write!(f,"{id},{q},{law},{a},{c},{limit},{keep:?},{speed:.5},{},{:.10},{:.10},{},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                            at(book.first_bound),pre.mechanical,book.offset[B].peak,at(book.first_slide[B]),b.skin,b.body,pre.path_heat.iter().sum::<f64>(),v.cost.before,v.cost.exported,v.cost.impulse,v.cost.after)?;
                            writeln!(f,",{:.11},{:.11},{},{},{:.11},{},{:.11},{e:.11},{bound:.11},{min_cap:.11},{r:.11},{},{:.3e}",
                                v.book.hand[B].peak,p.peak,at(p.first),at(p.last_exit),v.peak,at(v.slide),v.slide_work,at(v.book.first_bound),book.max_error.max(v.book.max_error))?;
                        }
                    }
                }
            }
        }
    }
    f.flush()?;
    Ok(())
}
