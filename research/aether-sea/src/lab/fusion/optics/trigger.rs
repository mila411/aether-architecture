//! Select a reading by its own rising light level. The laboratory checks
//! the bracket and records its time. Only a triple with an exact level
//! goes to the reader. No match across a gap or a change in topology.
use super::*;

fn eyes(x: &Run) -> Result<[Option<Light>; 3]> {
    Ok(match x.eyes()?.as_slice() {
        [a] => [Some(*a), None, None],
        [a, b] => [None, Some(*a), Some(*b)],
        _ => [None; 3],
    })
}

// Refine the last integration step of the bracket. Restore all state
// including velocity on every attempt, never interpolate peak labels.
fn crossing(start: &Run, side: usize, level: f64) -> Result<(f64, Light)> {
    let mut base = start.clone();
    let dt = 1. / base.cfg.rate as f64;
    for _ in 0..base.cfg.rate / 50 {
        let mut end = base.clone();
        end.system.step(dt)?;
        let at = |x: &Run| eyes(x)?[side].ok_or("lost peak at trigger");
        if at(&end)?.crest >= level {
            let (mut lo, mut hi) = (0., dt);
            let mut read = at(&end)?;
            for _ in 0..32 {
                let mut probe = base.clone();
                let h = 0.5 * (lo + hi);
                probe.system.step(h)?;
                read = at(&probe)?;
                if read.crest < level {
                    lo = h;
                } else {
                    hi = h;
                }
            }
            if (read.crest - level).abs() > 1e-8 {
                return Err("inaccurate optical trigger");
            }
            return Ok((
                base.time() + 0.5 * (lo + hi),
                Light {
                    crest: level,
                    ..read
                },
            ));
        }
        base = end;
        base.tick += 1;
    }
    Err("no crossing in resolved bracket")
}

fn capture(cfg: Setup, code: &'static str) -> Result<Vec<Exposure>> {
    let mut run = cfg.start(code)?;
    run.to(LAST)?;
    let mut before = eyes(&run)?;
    let mut events = [None; 3];
    for j in 426..=700 {
        let start = run.clone();
        run.to(j as f64 / 50.)?;
        let after = eyes(&run)?;
        for (i, (port, level)) in [("single", 4.75), ("a", 3.5), ("b", 3.5)]
            .into_iter()
            .enumerate()
        {
            let (Some(a), Some(b)) = (before[i], after[i]) else {
                continue;
            };
            if events[i].is_none() && a.crest < level && b.crest >= level {
                let (t, light) = crossing(&start, i, level)?;
                events[i] = Some(Exposure {
                    code,
                    t,
                    port,
                    light,
                });
            }
        }
        if events.iter().all(Option::is_some) {
            break;
        }
        before = after;
    }
    events
        .into_iter()
        .map(|x| x.ok_or("missing crossing, do not drop this trial"))
        .collect()
}

pub(in crate::lab::fusion) fn run() -> Result {
    let cfg = Setup::default();
    let mut library = Vec::new();
    for code in ALL {
        library.extend(capture(cfg, code)?);
    }
    println!("case,variant,code,port,t,early,crest,late,digits,order,content,same,other,ties,squared_bins");
    for (case, id, prep, offset) in preparations(cfg) {
        // This instrument has no externally timed exposure to displace.
        if offset != 0. {
            continue;
        }
        for code in ALL {
            for x in capture(prep, code)? {
                for digits in [3, 5, 7] {
                    let r = Reader {
                        digits,
                        fold: false,
                    }
                    .infer(&library, x.light)?;
                    let [order, content, same, other] = r.answers;
                    println!("{case},{id},{code},{},{:.12},{:.14},{},{:.14},{digits},{order},{content},{same},{other},{},{}",x.port,x.t,x.light.early,x.light.crest,x.light.late,r.ties,r.error);
                }
            }
        }
    }
    Ok(())
}
