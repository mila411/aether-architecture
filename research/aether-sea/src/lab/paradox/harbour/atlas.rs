//! Five candidate winds. The classifier sees arrays of local marks
//! in the same order as a labelled calibration bank, never the trial
//! configurations, mesh times, input strength or final state.
use super::{drift, Check, Dials, Schedule, Trial, COUNT, PER_TURN};
use aether_sea::{instruments::Sensor, Axes};
use std::collections::BTreeSet;

const WINDS: [f64; 5] = [-0.5, -0.25, 0., 0.25, 0.5];
fn bank(t: Trial, s: Schedule) -> Check<Vec<Dials>> {
    WINDS
        .into_iter()
        .map(|wind| {
            let mut world = Trial { wind, ..t }.world()?;
            Ok(drift(&mut world, t.ticks * 16, 1. / t.ticks as f64, s, None)?.0)
        })
        .collect()
}

type Marks = Vec<[i64; 2]>;

fn read(log: &Dials, view: &str, q: f64) -> Check<Marks> {
    let sensor = if view == "orbit" {
        Sensor::Orbit
    } else {
        Sensor::Optical
    };
    let mut e = log.observe(sensor, q, PER_TURN, COUNT)?;
    Ok(match view {
        "emitter" => e.a,
        "remote" => e.b,
        _ => {
            e.a.extend(e.b);
            e.a
        }
    })
}

// Exact integer distance for this fixed resolution and record size.
// Assign every tie, even at zero distance, to an unresolved set.
pub(super) fn nearest(bank: &[Marks], query: &Marks) -> Vec<usize> {
    let distance = |record: &Marks| {
        record
            .iter()
            .flatten()
            .zip(query.iter().flatten())
            .map(|(&a, &b)| u128::from(a.abs_diff(b)).pow(2))
            .sum::<u128>()
    };
    let d = bank.iter().map(distance).collect::<Vec<_>>();
    let min = d.iter().min().unwrap();
    d.iter()
        .enumerate()
        .filter_map(|(i, a)| (a == min).then_some(i))
        .collect()
}

fn score(case: &str, reference: &[Dials], query: &[Dials]) -> Check {
    for q in [1e-4, 1e-6, 1e-8] {
        for view in ["emitter", "remote", "both", "orbit"] {
            let templates = reference
                .iter()
                .map(|r| read(r, view, q))
                .collect::<Check<Vec<_>>>()?;
            let signatures = templates.iter().collect::<BTreeSet<_>>().len();
            let (mut exact, mut tied, mut wrong, mut magnitude, mut rest_test) = (0, 0, 0, 0, 0);
            for (i, x) in query.iter().enumerate() {
                let result = nearest(&templates, &read(x, view, q)?);
                if result.len() > 1 {
                    tied += 1;
                } else if result[0] == i {
                    exact += 1;
                } else {
                    wrong += 1;
                }
                if result.iter().all(|&j| WINDS[i].abs() == WINDS[j].abs()) {
                    magnitude += 1;
                }
                if result.iter().all(|&j| (WINDS[i] == 0.) == (WINDS[j] == 0.)) {
                    rest_test += 1;
                }
            }
            println!(
                "{case},{q},{view},{},{signatures},{exact},{tied},{wrong},{magnitude},{rest_test}",
                query.len()
            );
        }
    }
    Ok(())
}

pub(super) fn experiment() -> Check {
    println!("case,quantum,sensor,queries,templates,correct,ties,wrong,correct_magnitude,correct_rest_or_moving");
    let tilted = Trial {
        offset: 6.,
        ..Trial::default()
    };
    let mut split = tilted;
    split.k.shear.as_mut().unwrap().axes = Axes::Split;
    // Resubstitution measures distinguishability only. The remaining
    // trials freeze the bank and perturb only the unknown observations.
    for (tag, t) in [
        ("cross", Trial::default()),
        (
            "dark",
            Trial {
                amplitude: 0.,
                ..tilted
            },
        ),
        ("split", split),
    ] {
        let b = bank(t, Schedule::Even)?;
        score(tag, &b, &b)?;
    }
    let fixed = bank(tilted, Schedule::Even)?;
    score("angled", &fixed, &fixed)?;
    for (tag, t, steps) in [
        (
            "reflected",
            Trial {
                offset: -6.,
                ..tilted
            },
            Schedule::Even,
        ),
        (
            "half_step",
            Trial {
                ticks: 32,
                ..tilted
            },
            Schedule::Even,
        ),
        ("events", tilted, Schedule::Audit(211)),
        (
            "bright",
            Trial {
                amplitude: tilted.amplitude * 1.01,
                ..tilted
            },
            Schedule::Even,
        ),
        (
            "moving",
            Trial {
                ramp: 0.03,
                ..tilted
            },
            Schedule::Even,
        ),
    ] {
        let query = bank(t, steps)?;
        score(tag, &fixed, &query)?;
    }
    Ok(())
}
