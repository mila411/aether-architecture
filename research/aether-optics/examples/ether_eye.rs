//! An optical observer at the dark plane. See docs/notes/EYE.md.
#![forbid(unsafe_code)]
#[path = "ether_eye/apparatus.rs"]
mod apparatus;
#[path = "ether_eye/experiment.rs"]
mod experiment;
#[path = "ether_eye/illumination.rs"]
mod illumination;
#[path = "ether_eye/receiver.rs"]
mod receiver;
#[path = "ether_eye/record.rs"]
mod record;

use apparatus::Mesh;
use experiment::{Output, Preparation, Setup};
use illumination::{Clear, Past, Probe};
type Result<T = ()> = std::result::Result<T, &'static str>;

const HELP: &str = "Usage: ether_eye [light|lab|both|growth] [trial]
  check (small default), coarse, medium, fine, verify, time,
  controls, limits, isolate, isolate-fine, history, holdout, padded,
  twins-coarse, twins, twins-fine, twins-wide,
  axes-check, axes-coarse, axes, axes-fine, axes-time, axes-verify,
  axes-wide, axes-scale, axes-seed, axes-free,
  delay-check, delay-coarse, delay, delay-wide, delay-wide-fine
Larger trials can take minutes. Use eye_read on the light table only.";

fn main() -> Result {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "light".into());
    let output = match mode.as_str() {
        "light" => Output::Light,
        "lab" | "growth" => Output::Lab,
        "both" => Output::Both,
        "-h" | "--help" => {
            println!("{HELP}");
            return Ok(());
        }
        _ => return Err(HELP),
    };
    let trial = args.next().unwrap_or_else(|| "check".to_string());
    if args.next().is_some() {
        return Err(HELP);
    }
    let (n, ticks) = match trial.as_str() {
        "check" | "axes-check" | "delay-check" => (25, 6),
        "delay-coarse" | "delay-wide" => (49, 8),
        "delay" | "delay-wide-fine" => (73, 12),
        "axes-coarse" | "axes-scale" | "axes-wide" | "axes-free" => (49, 8),
        "twins-coarse" | "twins-wide" | "coarse" | "controls" | "limits" | "history" | "padded" => {
            (49, 8)
        }
        "medium" | "isolate" | "holdout" | "twins" | "axes" | "axes-seed" => (73, 12),
        "fine" | "isolate-fine" | "twins-fine" | "axes-fine" => (97, 16),
        "verify" | "axes-verify" => (145, 24),
        "time" | "axes-time" => (73, 24),
        _ => return Err(HELP),
    };
    let setup = Setup {
        mesh: Mesh {
            n,
            ticks,
            width: 24.,
        },
        seed: 0.01,
        coupling: 0.2,
    };
    if mode == "growth" {
        return experiment::growth(setup.mesh);
    }
    if trial.starts_with("delay") {
        let prep = if trial.starts_with("delay-wide") {
            Preparation::tiled(setup)?
        } else {
            Preparation::new(setup)?
        };
        return experiment::axes::delay::run(prep, output, trial == "delay-wide-fine");
    }
    if trial.starts_with("axes") {
        experiment::axes::header(output);
        if trial == "axes-seed" {
            for seed in [0.009, 0.011] {
                let prep = Preparation::new(Setup { seed, ..setup })?;
                experiment::axes::run(prep, output, &trial)?;
            }
            return Ok(());
        }
        let prep = match trial.as_str() {
            "axes-wide" => Preparation::tiled(setup)?,
            "axes-free" => Preparation::new(Setup {
                coupling: 0.,
                ..setup
            })?,
            _ => Preparation::new(setup)?,
        };
        return experiment::axes::run(prep, output, &trial);
    }
    if trial.starts_with("twins") {
        let prep = if trial == "twins-wide" {
            Preparation::tiled(setup)?
        } else {
            Preparation::new(setup)?
        };
        return experiment::twins::run(prep, output);
    }
    output.header();
    let pair = [Probe::ONE, Probe::TWO];
    let shifted = Past {
        amplitude: 1.,
        offset: 2.,
        delay: 8,
    };
    let empty = Past {
        amplitude: 0.,
        offset: 0.,
        ..shifted
    };
    let central = Past {
        offset: 0.,
        ..shifted
    };
    if trial == "padded" {
        return Preparation::tiled(setup)?.run(shifted, &pair, output);
    }
    if trial == "holdout" {
        // Perturb the preparation alone. Vary the row order to make the
        // decision independent of the training pair's order.
        for (seed, pasts) in [
            (0.00999, [shifted, empty, central]),
            (0.01001, [central, shifted, empty]),
            (0.009, [empty, shifted, central]),
            (0.011, [central, empty, shifted]),
        ] {
            let world = Preparation::new(Setup { seed, ..setup })?;
            for past in pasts {
                world.run(past, &pair, output)?;
            }
        }
        return Ok(());
    }
    let world = Preparation::new(setup)?;
    let cleared = |clear| Probe {
        clear,
        ..Probe::TWO
    };
    let fresh = |probe| Probe {
        fresh: true,
        ..probe
    };
    match trial.as_str() {
        "isolate" | "isolate-fine" => {
            world.run(empty, &[Probe::NONE], output)?;
            world.run(central, &[Probe::NONE], output)?;
            let probes = [
                Probe::NONE,
                cleared(Clear::Axial),
                fresh(Probe::TWO),
                fresh(cleared(Clear::Axial)),
                cleared(Clear::All),
                fresh(cleared(Clear::All)),
            ];
            world.run(shifted, &probes, output)?;
        }
        "history" => {
            for delay in [2, 4, 6, 10, 12, 16, 20] {
                let late = [Probe::TWO, Probe::NONE];
                world.run(Past { delay, ..shifted }, &late, output)?;
            }
        }
        "controls" => {
            let probes = [
                Probe::NONE,
                Probe {
                    clear: Clear::Axial,
                    ..Probe::ONE
                },
                cleared(Clear::Axial),
                fresh(Probe::ONE),
                fresh(Probe::TWO),
            ];
            world.run(shifted, &probes, output)?;
            for past in [
                Past {
                    amplitude: -1.,
                    ..shifted
                },
                Past {
                    offset: -2.,
                    ..shifted
                },
            ] {
                world.run(past, &pair, output)?;
            }
            let uncoupled = Preparation::new(Setup {
                coupling: 0.,
                ..setup
            })?;
            uncoupled.run(shifted, &pair, output)?;
        }
        "limits" => {
            for amplitude in [0.25, 0.5, 2., 4.] {
                let past = Past {
                    amplitude,
                    ..shifted
                };
                world.run(past, &pair, output)?;
            }
            let [weak, weak_split] = pair.map(|p| Probe {
                strength: 0.001,
                ..p
            });
            let [skew, skew_split] = pair.map(|p| Probe { offset: 0.001, ..p });
            let unequal = Probe {
                imbalance: 0.001,
                ..Probe::TWO
            };
            let probes = [weak, weak_split, skew, skew_split, unequal];
            for past in [empty, shifted] {
                world.run(past, &probes, output)?;
            }
        }
        _ => {
            for past in [empty, central, shifted] {
                world.run(past, &pair, output)?;
            }
        }
    }
    Ok(())
}
