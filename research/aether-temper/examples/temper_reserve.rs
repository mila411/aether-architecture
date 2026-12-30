#![forbid(unsafe_code)]
//! The long run has no release event. Checkpoints only inspect it.
mod common;
use aether_temper::{
    bench::{optical, poised, Log},
    Chamber, A,
};
use common::{at, Error, Output};
use std::io::Write;
fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let mut csv=out.file("reserve.csv","id,q,load,la,lc,held,time,head,first,loss,back,opposite,entries,last_exit,now,last_sign,dwell,p_first,p_loss,p_back,p_opposite,p_entries,p_last_exit,p_now,p_last_sign,y,v,e,p,force_ratio,slide,flow,dry,drag,skin,body,loss_num,work,heat,lines,mechanical,invariant,proof,floor,y_centre,y_radius,p_centre,p_radius,limit_y,d_mech,d_heat,d_line,d_strain")?;
    let mut id = 0;
    for (load, la, lc, last, finest) in [
        (8., 192, 192, 4096, 128),
        (8., 256, 256, 2048, 128),
        (8., 320, 320, 2048, 128),
        (8., 384, 384, 2048, 128),
        (4.5, 512, 512, 4096, 32),
        (8., 319, 319, 4096, 16),
        (8., 321, 321, 4096, 16),
        (8., 256, 384, 2048, 16),
        (8., 384, 256, 2048, 16),
        (8., 192, 320, 2048, 16),
        (8., 320, 192, 2048, 16),
    ] {
        for q in aether_lamella::MESHES {
            if q > finest {
                continue;
            }
            for held in [0, 1] {
                let mut s = poised(kick, -load);
                if held == 1 {
                    s.materials[A].rate = 0.
                }
                s.lengths = [la, lc];
                let mut w = Chamber::new(s, q)?;
                let mut l = Log::new(&w);
                for time in [32, 128, 256, 512, 1024, 2048, 4096] {
                    if time > last {
                        continue;
                    }
                    if out.sample && (time > 128 || q != 2) {
                        id += 3;
                        continue;
                    }
                    while l.step < time * q * 64 {
                        let p = w.advance()?;
                        l.observe(&w, &p)
                    }
                    l.check(&w)?;
                    let t = w.total();
                    let (proof, z) = if let Some(b) = w.held_a() {
                        ("held", b)
                    } else {
                        ("line", w.budget().unwrap())
                    };
                    let target = w.limit();
                    let [em, eh, el, ei] = l.residual(&w);
                    for (i, a) in l.sites.into_iter().enumerate() {
                        id += 1;
                        write!(csv, "{id},{q},{load},{la},{lc},{held},{time},{i},")?;
                        for (kind, m) in [a.hand, a.offset].into_iter().enumerate() {
                            write!(
                                csv,
                                "{},{},{},{},{},{},{},{},",
                                at(m.first),
                                at(m.lost),
                                at(m.back),
                                at(m.opposite),
                                m.entries,
                                at(m.last_exit),
                                m.now,
                                m.last_sign
                            )?;
                            if kind == 0 {
                                write!(csv, "{},", m.dwell)?
                            }
                        }
                        let x = a.last;
                        write!(
                            csv,
                            "{},{},{},{},{},{},{},{},{},{},{},{},{},",
                            x.y,
                            x.v,
                            x.e,
                            x.offset(),
                            a.peak_load,
                            at(a.first_slide),
                            a.flow,
                            a.dry,
                            a.drag,
                            x.skin,
                            x.body,
                            a.loss,
                            a.work
                        )?;
                        writeln!(
                            csv,
                            "{},{},{},{},{proof},{},{},{},{},{},{},{em:e},{eh:e},{el:e},{ei:e}",
                            t.heat,
                            t.lines,
                            t.mechanical,
                            t.invariant,
                            z.floor,
                            z.centre[i],
                            z.y_radius[i],
                            z.offset_centre[i],
                            z.offset_radius[i],
                            target.map(|y| y[i].to_string()).unwrap_or_default()
                        )?;
                    }
                }
            }
        }
    }
    csv.flush()?;
    Ok(())
}
