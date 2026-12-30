#![forbid(unsafe_code)]
//! Two-end preparations and a post hoc sensitivity check on the single kick.
mod common;
use aether_temper::{
    balance::{prepare, DESIGNS},
    bench::{optical, Log, Mark},
    cases::get,
    pulse::compare,
    Chamber, B,
};
use common::{at, Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let mut csv=out.file("balance.csv","id,design,q,a,c,prior,time,head,first,sign,loss,back,opposite,entries,p_first,p_sign,p_loss,p_back,p_opposite,p_entries,peak,peak_p,y,p,e,v,slide,ratio,flow,dry,drag,heat,work,numerical,lines,energy,invariant,floor,limit,radius,p_radius,d_mech,d_heat,d_line,d_strain")?;
    let mut id = 0;
    for design in DESIGNS {
        for q in [2, 4, 16] {
            for a in -1..=1 {
                for c in -1..=1 {
                    for prior in -1..=1 {
                        let s = prepare(a, c, prior, kick, design)?;
                        let mut w = Chamber::new(s, q)?;
                        let mut log = Log::new(&w);
                        for time in [128, 1024, 4096] {
                            if out.sample && (q != 2 || time != 128 || prior != 0) {
                                id += 3;
                                continue;
                            }
                            while log.step < time * 64 * q {
                                let step = w.advance()?;
                                log.observe(&w, &step);
                            }
                            log.check(&w)?;
                            let z = w.total();
                            let bound = w.budget().ok_or("missing budget")?;
                            let limit = w.limit();
                            let [dm, dh, dl, di] = log.residual(&w);
                            for (i, x) in log.sites.into_iter().enumerate() {
                                id += 1;
                                write!(csv, "{id},{design},{q},{a},{c},{prior},{time},{i},")?;
                                for m in [x.hand, x.offset] {
                                    write!(
                                        csv,
                                        "{},{},{},{},{},{},",
                                        at(m.first),
                                        m.sign,
                                        at(m.lost),
                                        at(m.back),
                                        at(m.opposite),
                                        m.entries
                                    )?;
                                }
                                let y = x.last;
                                write!(
                                    csv,
                                    "{},{},{},{},{},{},{},{},{},{},{},{},{},{},",
                                    x.hand.peak,
                                    x.offset.peak,
                                    y.y,
                                    y.offset(),
                                    y.e,
                                    y.v,
                                    at(x.first_slide),
                                    x.peak_load,
                                    x.flow,
                                    x.dry,
                                    x.drag,
                                    y.heat(),
                                    x.work,
                                    x.loss
                                )?;
                                writeln!(
                                    csv,
                                    "{},{},{},{},{},{},{},{dm:e},{dh:e},{dl:e},{di:e}",
                                    z.lines,
                                    z.mechanical,
                                    z.invariant,
                                    bound.floor,
                                    limit.map(|t| t[i].to_string()).unwrap_or_default(),
                                    bound.y_radius[i],
                                    bound.offset_radius[i]
                                )?;
                            }
                        }
                    }
                }
            }
        }
    }
    csv.flush()?;
    scale(&out, kick)
}

// Change only what an observer of the record calls one mark. The same
// state history is shared by every threshold and never sees the marks.
fn scale(out: &Output, kick: f64) -> Result<(), Error> {
    let mut csv=out.file("scale.csv","id,q,level,cut,a_cut,a_first,a_loss,h_loss,b_first,b_loss,b_back,b_opposite,p_first,p_loss,p_back,p_opposite,h_entries,h_p_entries,y_sent,p_sent,late_input,late_y,late_p,match_case")?;
    let case = get("unwind", kick)?;
    let mut id = 0;
    for q in aether_lamella::MESHES {
        if out.sample && q != 4 {
            id += 81;
            continue;
        }
        let mut free = Chamber::new(case.setup, q)?;
        let mut held = free.clone();
        let until = 28 * 64 * q;
        let cut = case.cut * q;
        let delay = free.delay()[0];
        let mut stream = Vec::with_capacity(until + 1);
        for t in 0..=until {
            if t > 0 {
                if t == cut + 1 {
                    held = free.arrest_a()
                }
                free.advance()?;
                held.advance()?;
            }
            let [a, b, _] = free.heads();
            let [x, y, _] = held.heads();
            stream.push([a.offset(), x.offset(), b.y, b.offset(), y.y, y.offset()]);
        }
        for scale in 160..=240 {
            id += 1;
            let level = f64::from(scale) / 200.;
            let mut marks = [Mark::default(); 6];
            for (t, frame) in stream.iter().enumerate() {
                for (m, v) in marks.iter_mut().zip(frame) {
                    m.see(t, v / level)
                }
            }
            let [a, h, b, p, y, z] = marks;
            let mut late = [-1; 3];
            if scale == 200 {
                let alt = compare(case.setup, q, a.lost.ok_or("missing loss")?, until)?;
                let u = alt.held.sites[B];
                late = [at(alt.first_change), at(u.hand.back), at(u.offset.back)];
            }
            let sent = |m: Mark| m.back.and_then(|n| n.checked_sub(delay));
            let matched = a.sign == 1
                && a.first.is_some_and(|t| t < cut)
                && a.lost.is_some_and(|t| t > cut)
                && h.lost.is_none()
                && y.entries == 1
                && z.entries == 1
                && [b, p].into_iter().all(|m| {
                    m.sign == -1
                        && m.lost.is_some_and(|t| t < cut)
                        && m.opposite.is_none()
                        && sent(m).is_some_and(|t| t > cut && Some(t) < a.lost)
                });
            write!(
                csv,
                "{id},{q},{level},{cut},{},{},{},{},",
                stream[cut][0],
                at(a.first),
                at(a.lost),
                at(h.lost)
            )?;
            for m in [b, p] {
                write!(
                    csv,
                    "{},{},{},{},",
                    at(m.first),
                    at(m.lost),
                    at(m.back),
                    at(m.opposite)
                )?
            }
            writeln!(
                csv,
                "{},{},{},{},{},{},{},{}",
                y.entries,
                z.entries,
                at(sent(b)),
                at(sent(p)),
                late[0],
                late[1],
                late[2],
                u8::from(matched)
            )?;
        }
    }
    csv.flush()?;
    Ok(())
}
