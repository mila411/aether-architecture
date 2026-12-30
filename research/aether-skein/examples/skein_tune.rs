#![forbid(unsafe_code)]
//! A receiver chosen at mesh 2 can also slide for the wrong past at
//! mesh 16. Change inertia at fixed impulse energy. Measure the cold
//! cap each trajectory would require, before choosing another cap.
mod common;
use aether_skein::{
    joint::{loaded, read},
    optical,
    probe::Keep,
    B,
};
use common::{Error, Output};
use std::io::Write;
fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let mut t=o.file("tune.csv","id,q,law,mass,c,keep,scale,speed,energy,pre_force,pre_radius,peak,hand,offset,peak_radius,mech,error")?;
    let mut id = 0;
    let v = optical()?;
    for q in [2, 4, 8] {
        for law in ["warm", "swell", "lag"] {
            for mass in [1., 2., 4., 8., 16.] {
                for c in [-1, 1] {
                    let skip = o.sample && !(q == 2 && law == "warm");
                    let (w, book) = loaded(-1, c, q, law, 16., mass, if skip { 0 } else { 64 })?;
                    for keep in [
                        Keep::Whole,
                        Keep::PathHeat,
                        Keep::NoPathHeat,
                        Keep::Local,
                        Keep::None,
                    ] {
                        for scale in [5.5625, v] {
                            id += 1;
                            if skip {
                                continue;
                            }
                            let speed = scale / mass.sqrt();
                            let r = read(&w, keep, speed, 8)?;
                            let radius = w.radius().into_iter().fold(0., f64::max);
                            assert!(book.first_slide[B].is_none() && r.slide.is_none());
                            let peak = r.after.radius().into_iter().fold(0., f64::max);
                            writeln!(t,"{id},{q},{law},{mass},{c},{keep:?},{scale:.12},{speed:.12},{:.10},{:.10},{radius:.10},{:.10},{:.10},{:.10},{peak:.10},{:.10},{:.3e}",
                                r.cost.impulse,16.*book.load[B],16.*r.peak,r.book.hand[B].peak,r.book.offset[B].peak,r.after.total().mechanical,
                                r.book.max_error.max(book.max_error))?;
                        }
                    }
                }
            }
        }
    }
    t.flush()?;
    Ok(())
}
