#![forbid(unsafe_code)]
//! Can a finite impulse read the location of heat without either
//! original direction stored as a signed displacement?
mod common;
use aether_skein::{
    lab::{fibre, pair, Score},
    probe::Keep,
    Chamber, B,
};
use common::{Error, Output};
use std::io::Write;
fn at(n: Option<usize>) -> i64 {
    n.map_or(-1, |x| x as i64)
}

fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let mut file=out.file("reach.csv","id,mesh,law,a,c,prior_time,keep,speed,start,exported,work,ready,heat,near,mech0,radius0,peak_hand,peak_offset,first_hand,first_offset,last_offset,negative,peak_force,dry_heat,work_b,mech1,heat1,extension,blank_bound,radius1,error")?;
    let mut trace = out.file(
        "reach_trace.csv",
        "id,n,hand,offset,spring,force,skin,drive,power,heat,work",
    )?;
    let mut id = 0;
    for q in [2, 4, 8, 16, 32] {
        for law in ["warm", "swell", "flex"] {
            if q > 8 && law != "warm" {
                continue;
            }
            let m = fibre(law)?;
            for (a, c) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                if a > 0 && q >= 8 {
                    continue;
                }
                let skip = out.sample && !(q == 2 && a == -1);
                let unit = q * 64;
                let mut base = Chamber::new(pair(a, c, 0, 0., "near")?, q, [m; 2])?;
                let mut book = Score::new(&base);
                let mut previous = 0;
                for time in [32, 64, 128] {
                    if time != 64 && (law != "warm" || q > 4 || a > 0) {
                        continue;
                    }
                    if !skip {
                        for n in 1 + previous..=unit * time {
                            let s = base.advance()?;
                            book.observe(n, &base, &s);
                        }
                        previous = time * unit;
                        book.checkpoint(previous, &base)?;
                    }
                    for keep in [
                        Keep::Whole,
                        Keep::PathHeat,
                        Keep::NoPathHeat,
                        Keep::Pads,
                        Keep::None,
                        Keep::Mixed,
                        Keep::Reversed,
                        Keep::Level,
                        Keep::Flat,
                        Keep::FixedRate,
                        Keep::FixedLength,
                        Keep::Inert,
                    ] {
                        if q > 8
                            && !matches!(
                                keep,
                                Keep::Whole
                                    | Keep::PathHeat
                                    | Keep::Level
                                    | Keep::Mixed
                                    | Keep::Flat
                            )
                        {
                            continue;
                        }
                        if matches!(keep, Keep::Level | Keep::Flat) && law == "flex" {
                            continue;
                        }
                        for scale in [88, 89, 90, 91, -89] {
                            if (q > 8 || time != 64 || law != "warm") && ![89, 90].contains(&scale)
                            {
                                continue;
                            }
                            id += 1;
                            if skip {
                                continue;
                            }
                            let speed = scale as f64 / 16.;
                            let (mut w, cost) = base.probe(keep, speed)?;
                            let mut log = Score::new(&w);
                            let t = w.total();
                            let heat = t.path_heat.iter().sum::<f64>();
                            let near = w
                                .sections()
                                .iter()
                                .map(|r| r.last().unwrap().heat)
                                .sum::<f64>()
                                * 0.5;
                            let start_radius = base.radius().into_iter().fold(0., f64::max);
                            let detail = law == "warm"
                                && a < 0
                                && time == 64
                                && scale == 89
                                && ((q == 2 && keep == Keep::PathHeat)
                                    || (q == 4
                                        && matches!(
                                            keep,
                                            Keep::PathHeat
                                                | Keep::Mixed
                                                | Keep::Whole
                                                | Keep::Level
                                        )));
                            let mut peak = 0.0_f64;
                            let mut dry = 0.;
                            for n in 1..=unit * 8 {
                                let u = w.advance()?;
                                log.observe(n, &w, &u);
                                let p = u.ports.paid[B];
                                peak = peak.max(p.force.abs() / p.limit);
                                dry += p.dry_heat;
                                if detail && n % (unit / 128) == 0 {
                                    let y = w.heads()[B];
                                    let drive = 4. * (u.ports.incoming[1] - u.ports.incoming[2]);
                                    writeln!(trace,"{id},{n},{:.10},{:.10},{:.10},{:.10},{:.10},{drive:.10},{:.10},{:.10},{:.10}",
                                    y.y,y.offset(),y.e,p.force,y.skin,p.work/w.h(),u.roads.iter().map(|p|p.heat).sum::<f64>(),log.audit.work[B])?;
                                }
                                if n % unit == 0 {
                                    log.checkpoint(n, &w)?;
                                }
                            }
                            let (hand, offset) = (log.hand[B], log.offset[B]);
                            let end = w.total();
                            let radius = w.radius().into_iter().fold(0., f64::max);
                            write!(file,"{id},{q},{law},{a},{c},{time},{keep:?},{speed:.5},{:.11},{:.11},{:.11},{:.11},{heat:.11},{near:.11},{:.11},{start_radius:.11}",
                                cost.before,cost.exported,cost.impulse,cost.after,base.total().mechanical)?;
                            writeln!(file,",{:.11},{:.11},{},{},{},{},{peak:.11},{dry:.11},{:.11},{:.11},{:.11},{:.11},{},{radius:.11},{:.3e}",
                                hand.peak,offset.peak,at(hand.first),at(offset.first),at(offset.last_exit),i32::from(offset.sign<0),log.audit.work[B],
                                end.mechanical,end.path_heat.iter().sum::<f64>(),log.max_change.iter().copied().fold(0.,f64::max),at(log.first_bound),log.max_error.max(book.max_error))?;
                        }
                    }
                }
            }
        }
    }
    file.flush()?;
    trace.flush()?;
    Ok(())
}
