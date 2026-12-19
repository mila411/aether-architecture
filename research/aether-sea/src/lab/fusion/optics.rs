//! A supervised optical question. Only fit the nine prepared histories.
//! Even the sampling time and the number of eyes are withheld at readout.
//! Never choose an arbitrary winner in a tie.
use super::{anatomy::TIMES, *};
use crate::lab::bands;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Exposure {
    code: &'static str,
    t: f64,
    port: &'static str,
    light: Light,
}

impl Exposure {
    fn content(self) -> &'static str {
        match self.code {
            "-+" => "+-",
            "0-" => "-0",
            "0+" => "+0",
            other => other,
        }
    }
    fn history(self, far: bool) -> &'static str {
        match (self.port, far) {
            ("a", false) | ("b", true) => &self.code[..1],
            ("b", false) | ("a", true) => &self.code[1..],
            _ => "na",
        }
    }
    fn answers(self) -> [&'static str; 4] {
        [
            self.code,
            self.content(),
            self.history(false),
            self.history(true),
        ]
    }
}

fn collect(cfg: Setup, offset: f64) -> Result<Vec<Exposure>> {
    let mut samples = Vec::new();
    for code in ALL {
        let mut run = cfg.start(code)?;
        for t in TIMES {
            run.to(t + offset)?;
            let lights = run.eyes()?;
            let expected = if [FUSED, 16.].contains(&t) { 1 } else { 2 };
            if lights.len() != expected {
                return Err("missing aperture, do not drop this trial");
            }
            for (i, light) in lights.into_iter().enumerate() {
                let port = match (expected, i) {
                    (1, _) => "single",
                    (_, 0) => "a",
                    _ => "b",
                };
                samples.push(Exposure {
                    code,
                    t,
                    port,
                    light,
                });
            }
        }
    }
    Ok(samples)
}

pub(super) fn measure(code: &str, moment: &str) -> Result {
    let (t, index, n) = match moment {
        "old-a" => (TIMES[0], 0, 2),
        "old-b" => (TIMES[0], 1, 2),
        "fused" => (FUSED, 0, 1),
        "new-a" => (11.5, 0, 2),
        "new-b" => (11.5, 1, 2),
        "return-a" => (12., 0, 2),
        "return-b" => (12., 1, 2),
        "again" => (16., 0, 1),
        "late-a" => (18., 0, 2),
        "late-b" => (18., 1, 2),
        _ => return Err("expected old-a/b, fused, new-a/b, return-a/b, again or late-a/b"),
    };
    let mut run = Setup::default().start(code)?;
    run.to(t)?;
    let lights = run.eyes()?;
    if lights.len() != n {
        return Err("missing optical signal");
    }
    bands::emit(lights[index]);
    Ok(())
}

#[derive(Clone, Copy)]
struct Reader {
    digits: u32,
    fold: bool,
}

const UNKNOWN: &str = "unknown";
struct Reading {
    answers: [&'static str; 4],
    ties: usize,
    error: u64,
}

impl Reader {
    fn bins(self, light: Light) -> Result<[i64; 3]> {
        let mut b = [light.early, light.crest, light.late];
        if self.fold && b[0] > b[2] {
            b.swap(0, 2);
        }
        // This bound also keeps the integer squared distance in range.
        if b.iter().any(|v| !(0. ..=100.).contains(v)) || self.digits > 7 {
            return Err("expected 0..7 decimal places and light in [0,100]");
        }
        Ok(b.map(|x| (x * 10_f64.powi(self.digits as i32)).round() as i64))
    }

    fn infer(self, templates: &[Exposure], light: Light) -> Result<Reading> {
        let obs = self.bins(light)?;
        let mut best = Reading {
            answers: [UNKNOWN; 4],
            ties: 0,
            error: u64::MAX,
        };
        for x in templates {
            let b = self.bins(x.light)?;
            let error = (0..3).map(|i| (b[i] - obs[i]).pow(2) as u64).sum();
            if error < best.error {
                best = Reading {
                    answers: x.answers(),
                    ties: 1,
                    error,
                };
            } else if error == best.error {
                best.ties += 1;
                for (a, other) in best.answers.iter_mut().zip(x.answers()) {
                    if *a != other {
                        *a = UNKNOWN;
                    }
                }
            }
        }
        Ok(best)
    }
}

pub(super) fn read(args: &[&str]) -> Check {
    let (digits, fold) = match args {
        [] => (5, false),
        [d] => (d.parse()?, false),
        [d, "fold"] => (d.parse()?, true),
        _ => return Err("expected read [DIGITS [fold]]".into()),
    };
    let [light]: [Light; 1] = bands::exposures()?
        .try_into()
        .map_err(|_| "expected exactly one exposure")?;
    let reader = Reader { digits, fold };
    reader.bins(light)?;
    let library = collect(Setup::default(), 0.)?;
    let Reading {
        answers: [order, content, same, other],
        ties,
        error,
    } = reader.infer(&library, light)?;
    println!("order,content,same_side,other_side,ties,squared_bins\n{order},{content},{same},{other},{ties},{error}");
    Ok(())
}

pub(super) fn traces() -> Result {
    println!("code,t,port,early,crest,late,contrast,same_side,other_side");
    for x in collect(Setup::default(), 0.)? {
        let Light { early, crest, late } = x.light;
        println!(
            "{},{},{},{early:.14},{crest:.14},{late:.14},{:.14},{},{}",
            x.code,
            x.t,
            x.port,
            x.light.contrast()?,
            x.history(false),
            x.history(true)
        );
    }
    Ok(())
}

// Change a single history while holding the opposite history fixed.
// A mixed second difference vanishes for additive optical effects.
pub(super) fn effects() -> Result {
    let data = collect(Setup::default(), 0.)?;
    println!("t,port,band,delta_a_given_plus,delta_a_given_minus,delta_b_given_plus,delta_b_given_minus,interaction,swap");
    for x in data.iter().filter(|x| x.code == "++") {
        for (i, band) in ["early", "crest", "late"].iter().enumerate() {
            let val = |code| {
                let l = data
                    .iter()
                    .find(|e| e.code == code && e.t == x.t && e.port == x.port)
                    .unwrap()
                    .light;
                [l.early, l.crest, l.late][i]
            };
            let [u, v, w, z] = ["++", "+-", "-+", "--"].map(val);
            println!(
                "{},{},{band},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                x.t,
                x.port,
                u - w,
                v - z,
                u - v,
                w - z,
                u - v - w + z,
                v - w
            );
        }
    }
    Ok(())
}

#[derive(Default)]
struct Count {
    n: usize,
    correct: usize,
    missing: usize,
}
type Group = (&'static str, usize, u32, bool, &'static str);

pub(super) mod control;
pub(super) mod trigger;
fn preparations(base: Setup) -> Vec<(&'static str, i32, Setup, f64)> {
    let mut setups = vec![
        ("calibration", 0, base, 0.),
        ("refined", 0, base.fine(), 0.),
    ];
    for i in [-2_i32, -1, 1, 2] {
        let d = f64::from(i);
        let cfg = Setup {
            phase: 1.1 * d,
            law: Law {
                spin: -0.7 * d,
                ..base.law
            },
            ..base
        };
        setups.extend([
            (
                "gain",
                i,
                Setup {
                    pulse: base.pulse * (1. + 0.05 * d),
                    ..cfg
                },
                0.,
            ),
            (
                "onset",
                i,
                Setup {
                    seed: base.seed * (1. + 0.0025 * d),
                    ..cfg
                },
                0.,
            ),
            (
                "damping",
                i,
                Setup {
                    response: Relaxation {
                        damping: 0.05 + 0.00025 * d,
                        ..cfg.response
                    },
                    ..cfg
                },
                0.,
            ),
            ("timing", i, cfg, 0.01 * d),
        ]);
    }
    setups
}

pub(super) fn trials(scores: bool) -> Result {
    let base = Setup::default();
    let templates = collect(base, 0.)?;
    let mut tallies: BTreeMap<Group, Count> = BTreeMap::new();
    let setups = preparations(base);
    if !scores {
        println!("case,variant,code,t,offset,port,early,crest,late");
    }
    for (case, id, cfg, offset) in setups {
        for x in collect(cfg, offset)? {
            if !scores {
                println!(
                    "{case},{id},{},{},{offset},{},{:.16},{:.16},{:.16}",
                    x.code, x.t, x.port, x.light.early, x.light.crest, x.light.late
                );
                continue;
            }
            for digits in [3, 5, 7] {
                for fold in [false, true] {
                    let y = Reader { digits, fold }.infer(&templates, x.light)?;
                    let j = TIMES.iter().position(|&t| t == x.t).unwrap();
                    for (k, kind) in ["ordered", "content", "same", "other"]
                        .into_iter()
                        .enumerate()
                    {
                        let truth = x.answers()[k];
                        if truth == "na" {
                            continue;
                        }
                        let group = tallies.entry((case, j, digits, fold, kind)).or_default();
                        group.n += 1;
                        group.correct += usize::from(y.answers[k] == truth);
                        group.missing += usize::from(matches!(y.answers[k], UNKNOWN | "na"));
                    }
                }
            }
        }
    }
    if scores {
        println!("case,t,digits,fold,question,n,correct,unknown,wrong");
        for ((case, j, d, fold, kind), v) in tallies {
            println!(
                "{case},{},{d},{},{kind},{},{},{},{}",
                TIMES[j],
                u8::from(fold),
                v.n,
                v.correct,
                v.missing,
                v.n - v.correct - v.missing
            );
        }
    }
    Ok(())
}
