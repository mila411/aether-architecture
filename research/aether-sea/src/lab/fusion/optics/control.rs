//! Does a response to both histories require a reunion? Keep the two
//! strokes and everything they have produced. Stop the rate just once
//! in one copy of the medium. Both copies are then left alone.
use super::*;
use crate::lab::phase_grid::Grid;

const FORK: f64 = TIMES[0];

struct View {
    qp: [f64; 2],
    zones: usize,
    peaks: usize,
    eyes: Vec<Light>,
}

// Count every frame including the intervention. A single raw peak and a
// resolved bright region are both required. Log unreadable checkpoints
// too, so a failed division never silently drops out of the denominator.
fn observe(
    library: &[Exposure],
    code: &str,
    solver: &str,
    size: usize,
    stop: bool,
    mut sample: impl FnMut(f64) -> Result<View>,
) -> Result {
    let reader = Reader {
        digits: 5,
        fold: false,
    };
    let branch = if stop { "stop" } else { "intact" };
    let (mut singles, mut pairs) = (0, 0);
    let start = (FORK * 20.) as usize;
    for k in start..=240 {
        let t = k as f64 / 20.;
        let View {
            qp: [q, p],
            zones,
            peaks,
            eyes,
        } = sample(t)?;
        singles += usize::from(zones == 1 && peaks == 1 && eyes.len() == 1);
        pairs += usize::from(zones == 2 && eyes.len() == 2);
        if ![FORK, FUSED, 12.].contains(&t) {
            continue;
        }
        let frames = k + 1 - start;
        let prefix = format!("{solver},{size},{code},{branch},{t},{q:.14},{p:.14},{zones},{peaks},{frames},{singles},{pairs}");
        if eyes.is_empty() {
            println!("{prefix},unresolved,,,,,,,,");
        }
        for (j, &light) in eyes.iter().enumerate() {
            let port = match (eyes.len(), j) {
                (1, _) => "single",
                (2, 0) => "a",
                (2, 1) => "b",
                _ => return Err("unexpected additional aperture"),
            };
            let Light { early, crest, late } = light;
            let Reading {
                answers: [order, content, same, other],
                error,
                ..
            } = reader.infer(library, light)?;
            println!(
                "{prefix},{port},{early:.14},{crest:.14},{late:.14},{order},{content},{same},{other},{error}"
            );
        }
    }
    Ok(())
}

// The last two cell sizes take substantially longer. Keep the normal
// sweep available on its own. The calibration and times never change.
pub(crate) fn run(refine: bool) -> Result {
    println!("solver,size,code,branch,t,q,p,zones,peaks,frames,singles,pairs,port,early,crest,late,order,content,same_side,other_side,squared_bins");
    // Fix the instrument before seeing any of the counterfactual states.
    let base = Setup::default();
    let library = collect(base, 0.)?;
    for code in ALL {
        for cfg in [base, base.fine()].into_iter().filter(|_| !refine) {
            let mut at = cfg.start(code)?;
            at.to(FORK)?;
            for stop in [false, true] {
                let mut run = at.clone();
                if stop {
                    let [q, _] = at.system.state();
                    run.replace(&at.field().moments(), [q, 0.])?;
                }
                observe(&library, code, "modes", cfg.order, stop, |t| {
                    run.to(t)?;
                    Ok(View {
                        qp: run.system.state(),
                        zones: run.arcs(GATE)?.len(),
                        peaks: run.shape().peaks,
                        eyes: run.eyes()?,
                    })
                })?;
            }
        }
        let grids: &[_] = if refine {
            &[(1024, 8000), (2048, 28000)]
        } else {
            &grid::GRIDS
        };
        for &(n, rate) in grids {
            let g = Grid::new(n, rate, base.law);
            let mut at = grid::Cells::new(&g, rate, code)?;
            at.to(FORK)?;
            for stop in [false, true] {
                let mut run = at.clone();
                if stop {
                    run.qp[1] = 0.;
                }
                observe(&library, code, "cells", n, stop, |t| {
                    run.to(t)?;
                    let (zones, peaks, mut eyes) = run.look();
                    if eyes.len() != zones {
                        eyes.clear();
                    }
                    Ok(View {
                        qp: run.qp,
                        zones,
                        peaks,
                        eyes,
                    })
                })?;
            }
        }
    }
    Ok(())
}
