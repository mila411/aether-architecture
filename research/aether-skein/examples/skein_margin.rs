#![forbid(unsafe_code)]
//! The first slip is decided entirely by a trajectory with no slip.
//! Compute the critical cold cap before inspecting the selected one.
mod common;
use aether_skein::{
    joint::read,
    optical,
    press::{Press, RESPONSES},
    probe::Keep,
    B,
};
use common::{Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let mut f = o.file(
        "margin.csv",
        "id,q,c,reader,permille,probe,pre_peak,speed,threshold,time,tail,after,error",
    )?;
    let mut id = 0;
    let dose = optical()?.powi(2) * 0.5;
    for q in [2, 4, 8, 16] {
        for c in [-1, 1] {
            for reader in RESPONSES {
                let setup = Press {
                    limit: 64.,
                    ..reader.press()
                };
                let (w, book) =
                    setup.write(q, "lag", [-1, c], if o.sample && q > 2 { 0 } else { 64 })?;
                assert!(book.first_slide[B].is_none());
                for scale in [
                    900, 925, 950, 960, 970, 975, 980, 985, 990, 995, 1000, 1005, 1010, 1015, 1020,
                    1025, 1030, 1040, 1050, 1075, 1100,
                ] {
                    if q == 16 && !(980..=1020).contains(&scale) {
                        continue;
                    }
                    id += 1;
                    if o.sample && !(q == 2 && [950, 995, 1000, 1005, 1050].contains(&scale)) {
                        continue;
                    }
                    let target = dose * (f64::from(scale) / 1000.);
                    let v = Press::speed_for(&w, target)?;
                    let mut t = 16;
                    let mut r = read(&w, Keep::Whole, v, t)?;
                    let bound = |e: f64| (8. * (e + 1e-10 * (1. + e))).sqrt() * (1. + setup.weaker);
                    if bound(r.after.total().mechanical) >= r.peak * setup.limit {
                        t = 32;
                        r = read(&w, Keep::Whole, v, t)?;
                    }
                    assert!(r.slide.is_none());
                    let e = r.after.total().mechanical;
                    assert!((r.cost.impulse - target).abs() < 1e-10);
                    let threshold = r.peak * setup.limit;
                    assert!(bound(e) < threshold);
                    writeln!(f,"{id},{q},{c},{reader:?},{scale},{:.13},{:.13},{v:.13},{threshold:.13},{t},{:.13},{e:.13},{:.6e}",r.cost.impulse,book.load[B]*setup.limit,bound(e),r.book.max_error.max(book.max_error))?;
                }
            }
        }
    }
    f.flush()?;
    Ok(())
}
