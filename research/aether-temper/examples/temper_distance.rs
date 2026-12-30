#![forbid(unsafe_code)]
//! Change only the length of the empty arm. Then revisit the four
//! long observations whose future intervals still crossed a band edge.
mod common;
use aether_temper::{
    balance,
    bench::{optical, poised, Log},
    Chamber, B,
};
use common::{at, Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let speed = optical()?;
    let mut csv=out.file("horizon.csv","id,q,prior,shared,unequal_b,unequal_c,unequal_a,unequal_work,first,loss,back,p_first,p_loss,p_back,y,p,skin,body,work,short_limit,long_limit")?;
    let mut id = 0;
    for q in aether_lamella::MESHES {
        for prior in [-1, 0, 1] {
            id += 1;
            if out.sample && q > 4 {
                continue;
            }
            let mut s = poised(speed * f64::from(prior), -8.);
            s.lengths = [192, 192];
            let mut short = Chamber::new(s, q)?;
            s.lengths[1] = 576;
            let mut long = Chamber::new(s, q)?;
            let mut lo = Log::new(&short);
            let mut ll = Log::new(&long);
            let mut first = [None; 4];
            let shared = 6 * 64 * q;
            for _ in 1..=shared {
                let a = short.advance()?;
                let b = long.advance()?;
                lo.observe(&short, &a);
                ll.observe(&long, &b);
                assert_eq!(short.heads()[B], long.heads()[B]);
                assert_eq!(a.incoming[1..3], b.incoming[1..3]);
                let x = a.paid[B];
                let y = b.paid[B];
                assert_eq!(
                    [x.work, x.flow_heat, x.dry_heat, x.drag_heat, x.loss],
                    [y.work, y.flow_heat, y.dry_heat, y.drag_heat, y.loss]
                );
            }
            let b = lo.sites[B];
            let y = b.hand;
            let p = b.offset;
            for t in shared + 1..=16 * 64 * q {
                let u = short.advance()?;
                let v = long.advance()?;
                lo.observe(&short, &u);
                ll.observe(&long, &v);
                let flags = [
                    short.heads()[B] != long.heads()[B],
                    u.incoming[2] != v.incoming[2],
                    u.incoming[1] != v.incoming[1],
                    u.paid[B].work != v.paid[B].work,
                ];
                for (flag, slot) in flags.into_iter().zip(&mut first) {
                    if flag {
                        slot.get_or_insert(t);
                    }
                }
            }
            lo.check(&short)?;
            ll.check(&long)?;
            let [head, c, a, paid] = first.map(at);
            write!(csv, "{id},{q},{prior},{shared},{head},{c},{a},{paid},")?;
            for mark in [y, p] {
                write!(
                    csv,
                    "{},{},{},",
                    at(mark.first),
                    at(mark.lost),
                    at(mark.back)
                )?
            }
            writeln!(
                csv,
                "{},{},{},{},{},{},{}",
                b.last.y,
                b.last.offset(),
                b.last.skin,
                b.last.body,
                b.work,
                short.limit().unwrap()[B],
                long.limit().unwrap()[B]
            )?;
        }
    }
    csv.flush()?;
    let mut beyond=out.file("beyond.csv","id,q,a,c,prior,time,y,p,entries,p_entries,energy,floor,radius,p_radius,loss,heat,d_mech,d_heat,d_line,d_strain")?;
    let mut id = 0;
    let q = 16;
    for a in [-1, 1] {
        let c = -a;
        for prior in [-1, 1] {
            let mut w = Chamber::new(balance::prepare(a, c, prior, speed, "far")?, q)?;
            let mut log = Log::new(&w);
            for time in [128, 4096, 8192, 16384, 32768, 65536] {
                id += 1;
                if out.sample && time > 128 {
                    continue;
                }
                while log.step < time * 64 * q {
                    let step = w.advance()?;
                    log.observe(&w, &step);
                }
                log.check(&w)?;
                let budget = w.budget().unwrap();
                let t = w.total();
                let b = log.sites[B];
                let loss = log.sites.iter().map(|m| m.loss).sum::<f64>();
                let [em, eh, el, ei] = log.residual(&w);
                writeln!(beyond,"{id},{q},{a},{c},{prior},{time},{},{},{},{},{},{},{},{},{},{},{em:e},{eh:e},{el:e},{ei:e}",b.last.y,b.last.offset(),b.hand.entries,b.offset.entries,t.mechanical,budget.floor,budget.y_radius[B],budget.offset_radius[B],loss,t.heat)?;
            }
        }
    }
    beyond.flush()?;
    Ok(())
}
