#![forbid(unsafe_code)]
//! Hold mass and dose fixed. A material whose temperature response
//! is weak should let the changing line account for more of the work.
mod common;
use aether_skein::{joint::read, optical, press::Press, probe::Keep, B};
use common::{Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let mut t = o.file(
        "stock.csv",
        "id,q,law,c,faster,weaker,keep,pre_peak,pre_radius,energy,force,offset,heat,mech,error",
    )?;
    let mut id = 0;
    let speed = optical()? / 8.0_f64.sqrt();
    for q in [2, 4, 8] {
        for law in ["warm", "swell", "lag"] {
            for (faster, weaker) in [(0., 0.), (0.25, 0.25), (1., 0.25), (3., 1.), (15., 3.)] {
                for c in [-1, 1] {
                    let instrument = Press {
                        mass: 8.,
                        limit: 16.,
                        faster,
                        weaker,
                    };
                    let skip = o.sample && q != 2;
                    let (w, l) = instrument.write(q, law, [-1, c], if skip { 0 } else { 64 })?;
                    for keep in [
                        Keep::Whole,
                        Keep::NoPathHeat,
                        Keep::PathHeat,
                        Keep::Local,
                        Keep::Motion,
                    ] {
                        id += 1;
                        if skip {
                            continue;
                        }
                        let r = read(&w, keep, speed, 6)?;
                        assert!(l.first_slide[B].is_none() && r.slide.is_none());
                        let radius = w.radius().into_iter().fold(0., f64::max);
                        writeln!(t,"{id},{q},{law},{c},{faster},{weaker},{keep:?},{:.10},{radius:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.4e}",
                            l.load[B]*16.,r.cost.impulse,r.peak*16.,r.book.offset[B].peak,w.total().path_heat.iter().sum::<f64>(),r.after.total().mechanical,l.max_error.max(r.book.max_error))?;
                    }
                }
            }
        }
    }
    t.flush()?;
    Ok(())
}
