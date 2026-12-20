//! Laboratory only. No target, score, calibration or elapsed count is
//! accessible to a material step.
use crate::source::{self, Example, Setup, EXAMPLES, GAP, LEVEL, SAMPLES};
use aether_refrain::{Eye, Light, Material, Medium};
mod budget;
mod checks;
mod intervals;
mod phase;
mod transfer;

const SHORT: [&str; 8] = ["0", "1", "11", "101", "1111", "1101", "10101", "100001"];

/// Desired records for scoring, always including the final falling edge.
fn target(example: Example, word: &str, k: usize) -> bool {
    let bit = |i: usize| i >= GAP && word.as_bytes().get(i - GAP) == Some(&b'1');
    let a = bit(k);
    let b = k > 0 && bit(k - 1);
    match example {
        Example::Single => a,
        Example::Opposed => a != b,
        Example::Aligned => a || b,
        Example::Faint => a && b,
    }
}

fn probe(m: &mut Medium, word: &str, level: f64) -> [f64; SAMPLES] {
    std::array::from_fn(|k| {
        m.step(source::sample(word, k, level))
            .unwrap()
            .light
            .y
            .powi(2)
    })
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    dark: f64,
    bright: f64,
}
impl Bounds {
    fn new() -> Self {
        Self {
            dark: 0.,
            bright: f64::INFINITY,
        }
    }
    fn gap(self) -> f64 {
        self.bright - self.dark
    }
    fn threshold(self) -> f64 {
        (self.dark + self.bright) / 2.
    }
    fn observe(&mut self, want: bool, power: f64) {
        if want {
            self.bright = self.bright.min(power)
        } else {
            self.dark = self.dark.max(power)
        }
    }
}

fn calibrate(setup: Setup) -> Bounds {
    let mut b = Bounds::new();
    for example in EXAMPLES {
        let m = source::prepare(setup, example);
        for word in SHORT {
            for (k, power) in probe(&mut m.clone(), word, LEVEL).into_iter().enumerate() {
                b.observe(target(example, word, k), power);
            }
        }
    }
    b
}

fn scan() {
    println!("id,loss,response,exchange,ratio,x_share,dark,bright,gap,threshold");
    let mut id = 0;
    let mut best = (0, f64::NEG_INFINITY);
    for loss in [0.08, 0.10, 0.14] {
        for response in [0.5, 1., 2., 3., 6., 12.] {
            for exchange in [0.5, 0.75, 1.] {
                let material = Material {
                    loss,
                    response,
                    exchange,
                    ..Material::default()
                };
                for ratio in [1., 1.15, 1.30] {
                    for x_share in [0.85, 0.90, 0.94, 0.97] {
                        let b = calibrate(Setup {
                            material,
                            ratio,
                            x_share,
                        });
                        id += 1;
                        if b.gap() > best.1 {
                            best = (id, b.gap());
                        }
                        println!("{id},{loss},{response},{exchange},{ratio},{x_share},{:.14e},{:.14e},{:.14e},{:.14e}",b.dark,b.bright,b.gap(),b.threshold());
                    }
                }
            }
        }
    }
    eprintln!(
        "Pilot {:?}. Best row {}, margin {:.8e}.",
        calibrate(Setup::pilot()),
        best.0,
        best.1
    );
}

fn cascade_target(word: &str, k: usize) -> bool {
    let bit = |offset| k >= offset && word.as_bytes().get(k - offset) == Some(&b'1');
    let first = 2 * GAP + 1;
    bit(first) != bit(first + 2)
}
fn compose(first: Example, second: Example) -> aether_refrain::Tandem {
    let setup = Setup::selected();
    aether_refrain::Tandem::new(
        source::prepare(setup, first),
        source::prepare(setup, second),
    )
}
fn pass(m: &mut aether_refrain::Tandem, word: &str) -> [f64; SAMPLES] {
    std::array::from_fn(|k| {
        m.step(source::sample(word, k, LEVEL))
            .unwrap()
            .second
            .y
            .powi(2)
    })
}
fn cascade_calibration() -> Bounds {
    let m = compose(Example::Aligned, Example::Opposed);
    let mut b = Bounds::new();
    for word in SHORT {
        for (k, power) in pass(&mut m.clone(), word).into_iter().enumerate() {
            b.observe(cascade_target(word, k), power);
        }
    }
    b
}
fn report_calibration() {
    let c = cascade_calibration();
    eprintln!(
        "Selected energy threshold {:.14e}. Cascade {:?}. Threshold {:.14e}.",
        source::EYE,
        c,
        c.threshold()
    );
}

struct Trial {
    wanted: u64,
    seen: u64,
    bounds: Bounds,
    total: f64,
}

impl Trial {
    fn score(tape: [f64; SAMPLES], eye: Eye, expected: impl Fn(usize) -> bool) -> Self {
        let mut trial = Self {
            wanted: 0,
            seen: 0,
            bounds: Bounds::new(),
            total: 0.,
        };
        for (k, power) in tape.into_iter().enumerate() {
            let lit = eye.sees(power).unwrap();
            let wanted = expected(k);
            trial.bounds.observe(wanted, power);
            trial.wanted |= u64::from(wanted) << k;
            trial.seen |= u64::from(lit) << k;
            trial.total += power;
        }
        trial
    }
    fn lost(&self) -> u32 {
        (self.wanted & !self.seen).count_ones()
    }
    fn extra(&self) -> u32 {
        (self.seen & !self.wanted).count_ones()
    }
    fn row(&self, label: &str, name: &str, word: &str) {
        let bright = if self.bounds.bright.is_finite() {
            format!("{:.14e}", self.bounds.bright)
        } else {
            String::new()
        };
        println!(
            "{label},{name},{word},{:016x},{:016x},{},{},{},{:.14e},{bright},{:.14e}",
            self.wanted,
            self.seen,
            self.lost(),
            self.extra(),
            self.wanted == self.seen,
            self.bounds.dark,
            self.total
        );
    }
}
fn words() {
    println!("bench,example,word,wanted,seen,missed,extra,exact,dark,bright,energy");
    for (label, setup, threshold) in [
        ("pilot", Setup::pilot(), source::FIRST_GUESS),
        ("selected", Setup::selected(), source::EYE),
    ] {
        let eye = Eye::new(threshold).unwrap();
        for example in EXAMPLES {
            let m = source::prepare(setup, example);
            for i in 0..256 {
                let word = format!("{i:08b}");
                let tape = probe(&mut m.clone(), &word, LEVEL);
                Trial::score(tape, eye, |k| target(example, &word, k)).row(
                    label,
                    example.name(),
                    &word,
                );
            }
        }
    }
    for (name, a, b) in [
        ("sum_first", Example::Aligned, Example::Opposed),
        ("difference_first", Example::Opposed, Example::Aligned),
    ] {
        let m = compose(a, b);
        let eye = Eye::new(source::SECOND_EYE).unwrap();
        for i in 0..256 {
            let word = format!("{i:08b}");
            let tape = pass(&mut m.clone(), &word);
            Trial::score(tape, eye, |k| cascade_target(&word, k)).row("tandem", name, &word);
        }
    }
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    match args {
        [a] if a == "scan" => {
            scan();
            report_calibration()
        }
        [a] if a == "words" => words(),
        [a] if a == "controls" => checks::controls(),
        [a] if a == "echoes" => checks::echoes(),
        [a] if a == "wear" => checks::wear(),
        [a] if a == "transfer" => transfer::run(),
        [a] if a == "splits" => transfer::splits(),
        [a] if a == "lineage" => transfer::lineage(),
        [a] if a == "phase" => phase::run(false),
        [a] if a == "arrivals" => phase::run(true),
        [a] if a == "ledger" => checks::ledger(),
        [a] if a == "intervals" => intervals::run(),
        [a] if a == "budget" => budget::run(),
        _ => return Err("unknown experiment".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_two_unit_examples_share_the_frozen_eyes() {
        for e in EXAMPLES {
            let exposure = source::exposure(e.pulses(Setup::selected()), GAP, source::WAIT);
            assert!((exposure.map(|u| u.energy()).sum::<f64>() - 2.).abs() < 1e-14);
        }
        let pilot = calibrate(Setup::pilot());
        let selected = calibrate(Setup::selected());
        assert!(pilot.gap() < 0. && selected.gap() > 0.);
        for (b, threshold) in [
            (pilot, source::FIRST_GUESS),
            (selected, source::EYE),
            (cascade_calibration(), source::SECOND_EYE),
        ] {
            assert!((b.threshold() - threshold).abs() < 1e-15);
        }
    }

    #[test]
    fn user_light_changes_an_answer_before_its_dark_twin() {
        let mut used = source::prepare(Setup::selected(), Example::Opposed);
        let mut dark = used.clone();
        let run = |m: &mut Medium| {
            Trial::score(
                probe(m, "00111010", LEVEL),
                Eye::new(source::EYE).unwrap(),
                |k| matches!(k, 8 | 11 | 12 | 13),
            )
        };
        for n in 1..=8 {
            let trial = run(&mut used);
            let control = run(&mut dark.clone());
            assert_eq!(control.seen, control.wanted);
            assert_eq!(trial.seen == trial.wanted, n < 8);
            for _ in 0..SAMPLES {
                dark.step(Light::DARK).unwrap();
            }
        }
    }
}
