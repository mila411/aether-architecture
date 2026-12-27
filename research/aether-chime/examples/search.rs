//! Exploratory selection at 128 strips. Retain every group, even
//! those in which no delay produced either half of the truth table.
use super::{f, save, Result};
use aether_chime::{bench::Bench, duet, end::End, series::Trial, CATCH, MARGIN};
use std::{fmt::Write as _, path::Path};

fn eligible(x: &Trial, gap: f64) -> bool {
    x.crossings
        .first()
        .is_some_and(|&t| t < 1. + gap && t < x.first_return.unwrap_or(0.))
}
fn distance(x: &Trial, wanted: usize) -> Option<f64> {
    let w = x.cut.load.removed();
    (x.cut.count(MARGIN) == Some(wanted))
        .then(|| (w - wanted as f64 * CATCH).min((wanted + 1) as f64 * CATCH - w - x.cut.live()))
}
fn reversal(material: End, flight: f64, gap: f64) -> Result<Option<f64>> {
    let mut distance_min = 1_f64;
    for (signs, back) in [("++", true), ("++", false), ("+-", true), ("+-", false)] {
        let b = Bench {
            material,
            flight,
            connected: back,
        };
        let p = duet::pair(signs, gap, 1.)?;
        let x = b.run(128, 12., &p, |_, _, _| {})?;
        let wanted = if (signs == "++") == back { 2 } else { 1 };
        let Some(score) = distance(&x, wanted) else {
            return Ok(None);
        };
        if !eligible(&x, gap) {
            return Ok(None);
        }
        distance_min = distance_min.min(score);
    }
    Ok(Some(distance_min))
}
#[derive(Default, Clone, Copy)]
struct Best {
    num: usize,
    flight: Option<f64>,
    score: Option<f64>,
}
fn delays(material: End, gap: f64) -> Result<[Best; 2]> {
    let mut best = [Best::default(); 2];
    for j in 6..=19 {
        let flight = j as f64 / 16.;
        let b = Bench {
            material,
            flight,
            connected: true,
        };
        let run = |signs| b.run(128, 12., &duet::pair(signs, gap, 1.)?, |_, _, _| {});
        let a = run("++")?;
        if !eligible(&a, gap) {
            continue;
        }
        let c = run("+-")?;
        let (side, high, low) = match (a.cut.count(MARGIN), c.cut.count(MARGIN)) {
            (Some(2), Some(1)) => (0, a, c),
            (Some(1), Some(2)) => (1, c, a),
            _ => continue,
        };
        let score = distance(&high, 2).unwrap().min(distance(&low, 1).unwrap());
        let v = &mut best[side];
        v.num += 1;
        if score > v.score.unwrap_or(0.) {
            v.score = Some(score);
            v.flight = Some(flight);
        }
    }
    Ok(best)
}
pub fn run(dir: &Path) -> Result<()> {
    let mut flip = "m,k,d,flight,gap,score\n".to_string();
    let mut dual =
        "m,k,d,gap,same,different,same_flight,different_flight,same_score,different_score,score\n"
            .to_string();
    for m in [0.03125, 0.0625, 0.125, 0.25] {
        for k in [0.25, 0.5, 1., 2., 4.] {
            for d in [0.375, 0.5, 0.75, 1., 1.5, 2.] {
                let material = End::new(m, k, d);
                if m < 0.25 && k < 4. {
                    for flight in [0.5, 0.625, 0.75] {
                        for gap in [2., 2.125, 2.25, 2.375, 2.5, 2.625, 2.75, 3.] {
                            writeln!(
                                flip,
                                "{m},{k},{d},{flight},{gap},{}",
                                f(reversal(material, flight, gap)?)
                            )?;
                        }
                    }
                }
                for gap in [2., 2.125, 2.25, 2.5, 2.75] {
                    let [u, v] = delays(material, gap)?;
                    let pair = u.score.zip(v.score).map(|(s, t)| s.min(t));
                    writeln!(
                        dual,
                        "{m},{k},{d},{gap},{},{},{},{},{},{},{}",
                        u.num,
                        v.num,
                        f(u.flight),
                        f(v.flight),
                        f(u.score),
                        f(v.score),
                        f(pair)
                    )?;
                }
            }
        }
    }
    save(dir, "reversal", flip)?;
    save(dir, "selection", dual)
}
