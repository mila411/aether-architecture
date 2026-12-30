#![forbid(unsafe_code)]
//! Is the contact a reusable witness? Compare a second read with
//! the first read of a chamber that waited exactly as long.
mod common;
use aether_skein::{
    joint::read,
    optical,
    press::{Press, RESPONSES},
    probe::Keep,
    Chamber, B,
};
use common::{Error, Output};
use std::io::Write;

fn at(step: Option<usize>) -> i64 {
    step.map_or(-1, |n| n as i64)
}
fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let energy = optical()?.powi(2) * 0.5;
    let mut f=o.file("again.csv","id,q,a,c,reader,scene,time,stock,exported,pre,pre_radius,pre_path,pre_local,skin,speed,work,peak,slip,dry,after,mech,hot,local,lost,radius,force_bound,min_cap,bound,error")?;
    let mut id = 0;
    for q in [2, 4, 8] {
        for [a, c] in [[-1, -1], [-1, 1], [1, 1], [1, -1], [-1, 0], [0, -1], [0, 0]] {
            if q > 2 && a >= 0 || q == 8 && c == 0 {
                continue;
            }
            for reader in RESPONSES {
                let skip = o.sample && !(q == 2 && a < 0 && c != 0);
                if skip {
                    id += 7;
                    continue;
                }
                let (fresh, l) = reader.press().write(q, "lag", [a, c], 64)?;
                assert_eq!(l.first_slide[B], None);
                let wait = read(&fresh, Keep::Whole, 0., 64)?;
                assert_eq!(wait.slide, None);
                let mut row = |scene: &str, w: &Chamber, stock: f64| -> Result<Chamber, Error> {
                    id += 1;
                    let time = if scene == "first" { 64 } else { 128 };
                    let pre = w.total();
                    let radius = w.radius().into_iter().fold(0., f64::max);
                    let v = Press::speed_for(w, energy)?;
                    let r = read(w, Keep::Whole, v, 64)?;
                    assert!((r.cost.impulse - energy).abs() < 1e-10);
                    let t = r.after.total();
                    let m = r.after.materials()[B];
                    let cap = m.limit / (1. + m.weaker);
                    let bound =
                        (2. * m.shear * (t.mechanical + 1e-10 * (1. + t.mechanical))).sqrt();
                    let after = r.after.radius().into_iter().fold(0., f64::max);
                    let exported = stock - pre.energy();
                    assert!(exported >= -1e-10);
                    write!(f,"{id},{q},{a},{c},{reader:?},{scene},{time},{stock:.12},{exported:.12},{:.12},{radius:.12},{:.12},{:.12},{:.12},{v:.12},{:.12}",pre.energy(),pre.path_heat.iter().sum::<f64>(),w.heads()[B].heat(),w.heads()[B].skin,r.cost.impulse)?;
                    writeln!(f,",{:.12},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{after:.12},{bound:.12},{cap:.12},{},{:.5e}",r.peak,at(r.slide),r.slide_work,t.energy(),t.mechanical,t.path_heat.iter().sum::<f64>(),r.after.heads()[B].heat(),r.book.audit.lost,at(r.book.first_bound),r.book.max_error.max(l.max_error).max(wait.book.max_error))?;
                    Ok(r.after)
                };
                let once = row("first", &fresh, fresh.total().energy())?;
                let idle = &wait.after;
                row("wait", idle, idle.total().energy())?;
                row("twice", &once, once.total().energy())?;
                // The names give path donor first and then all three pads.
                for (name, roads, pads) in [
                    ("idle_idle", idle, idle),
                    ("idle_used", idle, &once),
                    ("used_idle", &once, idle),
                    ("used_used", &once, &once),
                ] {
                    let packed = roads.thermal_pair(pads)?;
                    let stock = roads.total().energy() + pads.total().energy();
                    row(name, &packed, stock)?;
                }
            }
        }
    }
    f.flush()?;
    Ok(())
}
