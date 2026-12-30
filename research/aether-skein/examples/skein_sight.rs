#![forbid(unsafe_code)]
//! Moving B. The extra wave is a finite initial field. The numerical
//! test below only calls the same free step on the four comparisons.
mod common;
use aether_skein::{
    lab::Audit,
    sight::{matched, prepared, reconstruct, PROBE},
    B,
};
use common::{Error, Output};
use std::io::Write;
fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let mut f=o.file("sight.csv","id,q,swell,speed,prefix,extra,start,dy,dv,de,heat_gap,drive_gap,skin_effect,travel_effect,clean_gap,after,first_split,rate_error,force_error,offset_skin,offset_road,error")?;
    let mut trace = o.file(
        "hands.csv",
        "id,n,y0,y1,v0,v1,e0,e1,h0,h1,drive0,drive1,stretch,clean,fixed,plain",
    )?;
    let mut packets = o.file("packet.csv", "id,section,out,inside")?;
    let mut id = 0;
    for q in [2, 4, 8, 16] {
        for swell in [-0.375, 0., 0.375] {
            for speed in [PROBE, -PROBE, 0.5] {
                for duration in [1, 2, 3] {
                    id += 1;
                    if o.sample && !(q == 2 && speed == PROBE) {
                        continue;
                    }
                    let unit = 64 * q;
                    let prefix = duration * unit;
                    let pair = matched(q, prefix, swell, speed)?.equal_cost()?;
                    let detail =
                        matches!(q, 2 | 4) && speed == PROBE && duration == 2 && swell == 0.375;
                    if detail {
                        for (j, s) in pair.length.sections()[0].iter().enumerate() {
                            writeln!(packets, "{id},{j},{:.16e},{:.16e}", s.out[0], s.inside[0])?;
                        }
                    }
                    let extra = pair.prepared_energy;
                    let fixed = pair.fixed_travel();
                    let mut worlds = [
                        pair.skin,
                        pair.length,
                        prepared(q, false, swell, speed)?,
                        fixed,
                        prepared(q, false, 0., speed)?,
                    ];
                    let mut audits = worlds.each_ref().map(Audit::new);
                    assert!((audits[0].start - audits[1].start).abs() < 1e-9);
                    let mut high = [0.0_f64; 8];
                    let mut later = 0.0_f64;
                    let mut first = -1_i64;
                    let mut rate = 0.0_f64;
                    let mut force = 0.0_f64;
                    let mut offsets = [0.0_f64; 2];
                    for n in 1..=prefix + unit {
                        let mut drives = [0.; 5];
                        let mut extension = 0.;
                        for (i, (w, l)) in worlds.iter_mut().zip(audits.iter_mut()).enumerate() {
                            let before = w.heads()[B];
                            let u = w.advance()?;
                            l.see(&u);
                            let p = u.ports.paid[B];
                            drives[i] = 4. * (u.ports.incoming[1] - u.ports.incoming[2]);
                            if i == 1 {
                                extension = u.roads[1].extension;
                            }
                            if n <= prefix && i < 2 {
                                assert_eq!(p.slide, 0.);
                                let r = reconstruct(w, before, false);
                                let b = w.heads()[B];
                                force = force.max((r.drive - drives[i]).abs());
                                if b.e.abs() > 1e-3 {
                                    rate = rate.max((r.rate.unwrap() - p.rate).abs());
                                }
                                offsets[i] = offsets[i].max(b.offset().abs());
                            }
                        }
                        let [a, b, c, d, e] = worlds.each_ref().map(|w| w.heads()[B]);
                        if n <= prefix {
                            for (x, v) in high.iter_mut().zip([
                                a.y - b.y,
                                a.v - b.v,
                                a.e - b.e,
                                a.heat() - b.heat(),
                                drives[0] - drives[1],
                                a.y - e.y,
                                b.y - d.y,
                                a.y - c.y,
                            ]) {
                                *x = x.max(v.abs());
                            }
                        } else {
                            let delta = (a.y - b.y).abs();
                            if first < 0 && delta > 1e-9 {
                                first = n as i64;
                            }
                            later = later.max(delta);
                        }
                        if detail {
                            writeln!(trace,"{id},{n},{:.16e},{:.16e},{:.16e},{:.16e},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{extension:.12},{:.12},{:.12},{:.12}",a.y,b.y,a.v,b.v,a.e,b.e,a.heat(),b.heat(),drives[0],drives[1],c.y,d.y,e.y)?;
                        }
                    }
                    let mut err = 0.0_f64;
                    for (l, w) in audits.iter().zip(&worlds) {
                        for e in l.check(w)? {
                            err = err.max(e.abs())
                        }
                    }
                    assert!(high[0] < 1e-10 && high[1] < 1e-10);
                    write!(
                        f,
                        "{id},{q},{swell},{speed},{prefix},{extra:.13},{:.13}",
                        audits[0].start
                    )?;
                    for x in high {
                        write!(f, ",{x:.11e}")?;
                    }
                    writeln!(
                        f,
                        ",{later:.11e},{first},{rate:.6e},{force:.6e},{:.12},{:.12},{err:.6e}",
                        offsets[0], offsets[1]
                    )?;
                }
            }
        }
    }
    f.flush()?;
    trace.flush()?;
    packets.flush()?;
    Ok(())
}
