#![forbid(unsafe_code)]
//! Test two temperature responses on the same prepared state.
//! Also keep the diagonal cases which need no material exchange.
mod common;
use aether_skein::{joint::read, optical, press::RESPONSES, probe::Keep, B};
use common::{Error, Output};
use std::io::Write;
fn at(n: Option<usize>) -> i64 {
    n.map_or(-1, |x| x as i64)
}
fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let mut f=o.file("press.csv","id,q,law,a,c,writer,reader,keep,dose,pre_bound,pre_radius,pre_peak,pre_slip,pre_mech,pre_hot,pre_local,previous,exported,work,ready,hand,offset,peak,slip,dry,output,heat,pad,lost,force_bound,min_cap,after_bound,error")?;
    let speed = optical()? / 8.0_f64.sqrt();
    let mut id = 0;
    for q in [2, 4, 8, 16] {
        for law in ["warm", "swell", "lag"] {
            if q == 16 && law != "lag" {
                continue;
            }
            for [a, c] in [[-1, -1], [-1, 1], [1, -1], [1, 1]] {
                if q > 4 && a > 0 {
                    continue;
                }
                for writer in RESPONSES {
                    let skip = o.sample && !(q == 2 && a < 0);
                    let (w, l) = writer
                        .press()
                        .write(q, law, [a, c], if skip { 0 } else { 64 })?;
                    let pre = w.total();
                    let prior = w.heads()[B];
                    let radius = w.radius().into_iter().fold(0., f64::max);
                    for reader in RESPONSES {
                        let candidate = reader.on(&w)?;
                        assert_eq!(candidate.heads(), w.heads());
                        assert_eq!(candidate.sections(), w.sections());
                        assert_eq!(candidate.total().energy(), pre.energy());
                        for keep in [
                            Keep::Whole,
                            Keep::PathHeat,
                            Keep::NoPathHeat,
                            Keep::Local,
                            Keep::Motion,
                            Keep::Both,
                            Keep::None,
                        ] {
                            if q == 16 && keep != Keep::Whole {
                                continue;
                            }
                            if q == 8
                                && !matches!(keep, Keep::Whole | Keep::PathHeat | Keep::NoPathHeat)
                            {
                                continue;
                            }
                            for dose in ["same", "paid", "reverse"] {
                                if dose != "same" && (keep != Keep::Whole || q >= 8 || a > 0) {
                                    continue;
                                }
                                id += 1;
                                if skip {
                                    continue;
                                }
                                let v = match dose {
                                    "paid" => (speed * speed + prior.v * prior.v).sqrt() - prior.v,
                                    "reverse" => -speed,
                                    _ => speed,
                                };
                                let r = read(&candidate, keep, v, 32)?;
                                let x = r.after.total();
                                let m = r.after.materials()[B];
                                let bound =
                                    (2. * m.shear * (x.mechanical + 1e-10 * (1. + x.mechanical)))
                                        .sqrt();
                                let cap = m.limit / (1. + m.weaker);
                                write!(f,"{id},{q},{law},{a},{c},{writer:?},{reader:?},{keep:?},{dose},{},{radius:.11},{:.11},{},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11}",at(l.first_bound),l.load[B],at(l.first_slide[B]),pre.mechanical,pre.path_heat.iter().sum::<f64>(),prior.heat(),r.cost.before,r.cost.exported,r.cost.impulse,r.cost.after)?;
                                writeln!(f,",{:.11},{:.11},{:.11},{},{:.11},{:.11},{:.11},{:.11},{:.11},{bound:.11},{cap:.11},{},{:.4e}",
                                  r.book.hand[B].peak,r.book.offset[B].peak,r.peak,at(r.slide),r.slide_work,x.mechanical,x.path_heat.iter().sum::<f64>(),
                                  x.contact_heat,r.book.audit.lost,at(r.book.first_bound),r.book.max_error.max(l.max_error))?;
                            }
                        }
                    }
                }
            }
        }
    }
    f.flush()?;
    Ok(())
}
