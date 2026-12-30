#![forbid(unsafe_code)]
//! The old 27 preparations on relaxing paths. The last common blank
//! and the first future bound are different measurements.
mod common;
use aether_skein::{
    cases,
    lab::{fibre, pair, Score, DESIGNS, LAWS},
    optical, Chamber, Setup, B,
};
use common::{Error, Output};
use std::fs::File;
use std::io::{BufWriter, Write};
fn at(n: Option<usize>) -> i64 {
    n.map_or(-1, |n| n as i64)
}
struct Tables {
    census: BufWriter<File>,
    line: BufWriter<File>,
    tracks: BufWriter<File>,
}
fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let mut files=Tables{
        census:out.file("fall.csv","id,mesh,law,design,a,c,prior,horizon,initial_energy,charge0,ends_blank,alone,alone_sign,alone_steps,hand_first,hand_loss,hand_back,hand_entries,hand_last_exit,offset_first,offset_loss,offset_back,offset_entries,offset_last_exit,peak_hand,peak_offset,hand,offset,charge,flow_left,flow_right,geom_left,geom_right,stretch_left,stretch_right,mech,path_left,path_right,pads,lost,radius,blank_bound,error")?,
        line:out.file("profiles.csv","id,road,section,heat,out_f,out_b,inside_f,inside_b")?,
        tracks:out.file("fall_trace.csv","id,n,a,pa,b,pb,c,pc,charge,mech,pad_heat,path_heat,lost,flow,geometry,extension,rate")?,
    };
    let kick = optical()?;
    let mut id = 0;
    for q in [2, 4, 8, 16] {
        for design in DESIGNS.into_iter().chain(["cross", "unwind"]) {
            for law in LAWS {
                for a in -1..=1 {
                    for c in -1..=1 {
                        for prior in -1..=1 {
                            let simple = design == "near" && a == -1 && c == 1 && prior == 0;
                            let cold_end = prior == 0 && a == -1 && c == -1 && design == "near";
                            let singled = matches!(design, "cross" | "unwind");
                            if singled && (a, c, prior) != (0, 0, 0) {
                                continue;
                            }
                            if q >= 8
                                && !(simple
                                    || cold_end
                                    || (q == 8
                                        && (singled
                                            || (design == "edge"
                                                && a == -1
                                                && c == 1
                                                && prior == 0))))
                            {
                                continue;
                            }
                            id += 1;
                            if out.sample
                                && !(q == 2 && (simple || cold_end || (singled && law == "warm")))
                            {
                                continue;
                            }
                            let (s, time) = if singled {
                                (cases::get(design, kick)?.setup, 32)
                            } else {
                                (pair(a, c, prior, kick, design)?, 64)
                            };
                            let row = Run {
                                id,
                                q,
                                law,
                                design,
                                initial: [a, c, prior],
                                time,
                                s,
                                detail: simple || cold_end,
                            };
                            row.measure(&mut files)?;
                        }
                    }
                }
            }
        }
    }
    files.census.flush()?;
    files.line.flush()?;
    files.tracks.flush()?;
    Ok(())
}
struct Run<'a> {
    id: usize,
    q: usize,
    law: &'a str,
    design: &'a str,
    initial: [i8; 3],
    time: usize,
    s: Setup,
    detail: bool,
}
impl Run<'_> {
    fn measure(&self, t: &mut Tables) -> Result<(), Error> {
        let Self {
            id,
            q,
            law,
            design,
            initial: [a, c, kick],
            time,
            s,
            detail,
        } = *self;
        let m = fibre(law)?;
        let mut w = Chamber::new(s, q, [m; 2])?;
        let mut book = Score::new(&w);
        let unit = q * 64;
        for n in 0..=unit * time {
            let mut extension = 0.;
            if n > 0 {
                let step = w.advance()?;
                extension = step.roads[0].extension + step.roads[1].extension;
                book.observe(n, &w, &step);
            }
            if n % unit == 0 {
                book.checkpoint(n, &w)?
            }
            if detail && (q == 4 || (q == 2 && law == "warm")) && n % (unit / 8) == 0 {
                let [x, y, z] = w.heads();
                let sum = w.total();
                let h = sum.path_heat.iter().sum::<f64>();
                let l = book.audit;
                let rate = m.mobility(w.sections()[0].last().unwrap().heat);
                writeln!(t.tracks,"{id},{n},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{h:.10},{:.10},{:.10},{:.10},{extension:.10},{rate:.10}",
                x.y,x.offset(),y.y,y.offset(),z.y,z.offset(),sum.charge,sum.mechanical,sum.contact_heat,l.lost,l.flow[0]-l.flow[1],l.geometry[0]-l.geometry[1])?;
            }
        }
        if detail && (q == 4 || (q == 2 && law == "warm")) {
            for (r, road) in w.sections().iter().enumerate() {
                for (j, x) in road.iter().enumerate() {
                    writeln!(
                        t.line,
                        "{id},{r},{j},{:.12},{:.12},{:.12},{:.12},{:.12}",
                        x.heat, x.out[0], x.out[1], x.inside[0], x.inside[1]
                    )?;
                }
            }
        }
        let u = book.hand[B];
        let p = book.offset[B];
        let d = book.audit;
        let x = w.heads()[B];
        let e = w.total();
        let radius = w.radius().into_iter().fold(0., f64::max);
        write!(
            t.census,
            "{id},{q},{law},{design},{a},{c},{kick},{time},{:.10},{:.10},{},{},{},{}",
            d.start,
            d.initial,
            at(book.quiet),
            at(book.alone),
            book.alone_sign,
            book.alone_count
        )?;
        for z in [u, p] {
            write!(
                t.census,
                ",{},{},{},{},{}",
                at(z.first),
                at(z.lost),
                at(z.back),
                z.entries,
                at(z.last_exit)
            )?;
        }
        for v in [
            u.peak,
            p.peak,
            x.y,
            x.offset(),
            e.charge,
            d.flow[0],
            d.flow[1],
            d.geometry[0],
            d.geometry[1],
            book.max_change[0],
            book.max_change[1],
            e.mechanical,
            e.path_heat[0],
            e.path_heat[1],
            e.contact_heat,
            d.lost,
            radius,
        ] {
            write!(t.census, ",{v:.12}")?;
        }
        writeln!(t.census, ",{},{:.6e}", at(book.first_bound), book.max_error)?;
        Ok(())
    }
}
