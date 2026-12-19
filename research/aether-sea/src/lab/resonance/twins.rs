//! Matched encounters are an experimental intervention, never a
//! scheduler in the two-body law. Both sources follow the same law.
use super::{meet, shuffle, Check, Grain, Imprint, Law, Pair, Result, N};
use crate::lab::origin::optical;
use aether_sea::origin::Exposure;

const EYES: Pair = [0, 2];
const WINDOW: usize = 8;
const WITNESS: u64 = 33;

#[derive(Clone, Copy, PartialEq)]
enum History {
    // Every positive rotor always sees the same negative state.
    Mirror,
    // Only the two test pairs have identical inputs up to launch.
    Shelter,
    // Everyone mixes before launch.
    Mixed,
}

#[derive(Clone, Copy, PartialEq)]
enum Future {
    Matched,
    Scrambled,
    CommonTape,
    FixedPairs,
}

#[derive(Clone, Copy)]
struct Study {
    law: Law,
    history: History,
    future: Future,
    erase: bool,
    swap: bool,
}

impl Study {
    fn matched() -> Self {
        Self {
            law: super::matched_law(),
            history: History::Shelter,
            future: Future::Matched,
            erase: false,
            swap: false,
        }
    }

    fn offers(self, seed: &mut u64, initial: bool, released: bool) -> [Pair; N / 2] {
        // One disjoint layer makes each of the two test grains experience
        // one event. Its number is never passed to a grain.
        let mut ids: [usize; N] = std::array::from_fn(|i| i);
        if !initial {
            if released && self.future == Future::Scrambled
                || !released && self.history == History::Mixed
            {
                shuffle(seed, &mut ids);
            } else if !released && self.history == History::Shelter {
                shuffle(seed, &mut ids[4..]);
            } else {
                // Uniform bipartite matching. In this one-unit preparation
                // the orientation of the initial offers determines the signs.
                let mut odd: [usize; N / 2] = std::array::from_fn(|i| 2 * i + 1);
                shuffle(seed, &mut odd);
                for (i, j) in odd.into_iter().enumerate() {
                    ids[2 * i + 1] = j;
                }
            }
            if released && self.swap {
                for i in &mut ids {
                    if *i == EYES[0] {
                        *i = EYES[1];
                    } else if *i == EYES[1] {
                        *i = EYES[0];
                    }
                }
            }
        }
        std::array::from_fn(|i| [ids[2 * i], ids[2 * i + 1]])
    }
}

#[derive(Clone, Copy, Default)]
struct Sample {
    lag: f64,
    x: f64,
    flash: Option<Exposure>,
}

struct Checkpoint {
    interval: usize,
    balance: [aether_sea::origin::resonance::Balance; 2],
    peak: [f64; 2],
    error: f64,
}

#[derive(Default)]
struct Record {
    // Equality is checked on every contact, even before there is light.
    same_body: bool,
    same_partners: bool,
    same_fields: bool,
    same_until_extra: bool,
    trace: [Vec<Exposure>; 2],
    decision: [f64; 2],
    samples: Vec<[Sample; 2]>,
    checks: Vec<Checkpoint>,
}

impl Record {
    fn same_input(&self, k: usize) -> bool {
        let [a, b] = &self.trace;
        a[..k] == b[..k] && a[k].received == b[k].received
    }
    fn second(&self) -> [Option<usize>; 2] {
        self.trace.each_ref().map(|trace| {
            trace
                .iter()
                .enumerate()
                .skip(1)
                .find_map(|(k, e)| (e.sent[1] > 0.).then_some(k))
        })
    }
    fn actions(&self) -> [bool; 2] {
        self.trace.each_ref().map(|trace| trace[1].sent[1] > 0.)
    }
}

fn partner(pairs: &[Pair], i: usize) -> usize {
    pairs
        .iter()
        .find_map(|&[a, b]| {
            if a == i {
                Some(b)
            } else if b == i {
                Some(a)
            } else {
                None
            }
        })
        .unwrap()
}

fn experiment(study: Study, trial: u64, window: usize, log: bool) -> Result<Record> {
    let mut pool = vec![Grain::new(1)?; N];
    let mut before = trial;
    // The continuation must not depend on the number of draws before launch.
    let mut after = if study.future == Future::CommonTape {
        0
    } else {
        trial
    } ^ 0x9e37_79b9_7f4a_7c15;
    let start = after;
    let mut rec = Record {
        same_body: true,
        same_partners: true,
        same_fields: true,
        same_until_extra: true,
        ..Record::default()
    };
    let mut released = false;
    let mut extra = false;
    let mut peak = [0.0f64; 2];
    for layer in 0..8192.max(100 + 20 * window) {
        if released && study.future == Future::FixedPairs {
            after = start;
        }
        let seed = if released { &mut after } else { &mut before };
        let pairs = study.offers(seed, layer == 0, released);
        if !extra {
            let [i, j] = EYES.map(|eye| partner(&pairs, eye));
            let equal = pool[i].same_optics(&pool[j]) && pool[EYES[0]].same_optics(&pool[EYES[1]]);
            if rec.trace.iter().all(|t| t.len() < 2) {
                rec.same_fields &= equal;
            }
            rec.same_until_extra &= equal;
            if !released {
                rec.same_partners &= pool[i] == pool[j];
            }
        }
        let mut samples = [Sample::default(); 2];
        for pair in pairs {
            let m = meet(&mut pool, pair, study.law)?;
            for (k, i) in pair.into_iter().enumerate() {
                if let Some(pos) = EYES.iter().position(|&eye| eye == i) {
                    let lag = if k == 0 {
                        m.overlap.quadrature
                    } else {
                        -m.overlap.quadrature
                    };
                    samples[pos] = Sample {
                        lag,
                        x: m.shutter[k],
                        flash: m.flashes[k],
                    };
                }
            }
        }
        for (pos, sample) in samples.iter().enumerate() {
            if let Some(e) = sample.flash {
                extra |= released && e.sent[1] > 0.;
                if rec.trace[pos].len() == 1 {
                    rec.decision[pos] = sample.x;
                }
                rec.trace[pos].push(e);
            }
        }
        if !released {
            rec.same_body &= pool[EYES[0]] == pool[EYES[1]];
            if rec.trace.iter().any(|t| !t.is_empty()) {
                if !rec.trace.iter().all(|t| t.len() == 1 && t[0].sent[1] == 1.) {
                    return Err("unmatched initial emission");
                }
                released = true;
                if study.erase {
                    pool.iter_mut().for_each(Grain::relax);
                }
            }
        }
        if window > 64 && samples[0].flash.is_some() {
            let interval = rec.trace[0].len() - 1;
            if samples[1].flash.is_none() {
                return Err("unmatched long observation");
            }
            for (x, sample) in peak.iter_mut().zip(samples) {
                *x = x.max(sample.x.abs());
            }
            if interval.is_power_of_two() {
                let total = pool.iter().map(|g| g.balance().total()).sum::<f64>();
                rec.checks.push(Checkpoint {
                    interval,
                    balance: EYES.map(|i| pool[i].balance()),
                    peak,
                    error: (total - N as f64 * 0.5).abs(),
                });
            }
        }
        if released && log {
            rec.samples.push(samples);
        }
        if rec.trace.iter().all(|t| t.len() > window) {
            for trace in &mut rec.trace {
                trace.truncate(window + 1);
            }
            return Ok(rec);
        }
    }
    Err("incomplete observation window")
}

fn num(v: Option<usize>) -> String {
    v.map(|x| x.to_string()).unwrap_or_default()
}

pub(super) fn trials() -> Result {
    println!("case,seed,same_body,same_partners,same_fields,same_input,x_a,x_b,blue_a,blue_b,second_a,second_b,red_a,red_b");
    let base = Study::matched();
    for (name, study) in [
        ("shelter", base),
        (
            "latched",
            Study {
                law: Law {
                    latch: true,
                    ..base.law
                },
                ..base
            },
        ),
        (
            "original",
            Study {
                law: Law {
                    selective: false,
                    ..Law::default()
                },
                ..base
            },
        ),
        (
            "coupled",
            Study {
                law: Law::default(),
                ..base
            },
        ),
        (
            "common",
            Study {
                future: Future::CommonTape,
                ..base
            },
        ),
        (
            "fixed",
            Study {
                future: Future::FixedPairs,
                ..base
            },
        ),
        (
            "hot_mirror",
            Study {
                history: History::Mirror,
                law: Law {
                    gain: 1.6,
                    ..base.law
                },
                ..base
            },
        ),
        ("swapped", Study { swap: true, ..base }),
        (
            "mirror",
            Study {
                history: History::Mirror,
                ..base
            },
        ),
        (
            "mixed",
            Study {
                history: History::Mixed,
                ..base
            },
        ),
        (
            "erased",
            Study {
                erase: true,
                ..base
            },
        ),
        (
            "own",
            Study {
                law: Law {
                    imprint: Imprint::Own,
                    ..base.law
                },
                ..base
            },
        ),
        (
            "no_drive",
            Study {
                law: Law {
                    drive: 0.,
                    ..base.law
                },
                ..base
            },
        ),
        (
            "damped",
            Study {
                law: Law {
                    gain: 0.8,
                    ..base.law
                },
                ..base
            },
        ),
        (
            "scramble",
            Study {
                future: Future::Scrambled,
                ..base
            },
        ),
        (
            "selective",
            Study {
                law: Law {
                    selective: true,
                    ..base.law
                },
                ..base
            },
        ),
    ] {
        for seed in 33..=96 {
            let r = experiment(study, seed, WINDOW, false)?;
            let [x, y] = r.decision;
            let [a, b] = r.actions();
            let [u, v] = r.second().map(num);
            let [p, q] = r.trace.each_ref().map(|t| t[1].received[2]);
            println!(
                "{name},{seed},{},{},{},{},{x:.12},{y:.12},{a},{b},{u},{v},{p:.12e},{q:.12e}",
                r.same_body,
                r.same_partners,
                r.same_fields,
                r.same_input(1)
            );
        }
    }
    Ok(())
}

const HORIZONS: [usize; 7] = [1, 2, 4, 8, 16, 32, 64];

// Leave both shutters primed. At these energies the pilot reservoir
// never runs dry. No optical mode feeds back into the mechanics. Hence
// the first crossing of any lower threshold is its first extra flash.
fn peaks(study: Study, seed: u64) -> Result<[[f64; 2]; HORIZONS.len()]> {
    let off = Study {
        law: Law {
            threshold: 1.,
            ..study.law
        },
        ..study
    };
    let r = experiment(off, seed, HORIZONS[6], true)?;
    let mut result = [[0.; 2]; HORIZONS.len()];
    let mut top = [0.0f64; 2];
    let mut k = 0;
    for pair in r.samples.iter().skip(1) {
        if pair[0].flash.is_some() != pair[1].flash.is_some() {
            return Err("unmatched exposure");
        }
        if pair[0].flash.is_some() {
            k += 1;
            for (x, s) in top.iter_mut().zip(pair) {
                *x = x.max(s.x.abs());
            }
            if let Some(pos) = HORIZONS.iter().position(|&t| t == k) {
                result[pos] = top;
            }
        }
    }
    if k != HORIZONS[6] || r.second() != [None, None] {
        return Err("incomplete shutter record");
    }
    Ok(result)
}

pub(super) fn gain() -> Result {
    println!("history,gain,threshold,trials,neither,only_a,only_b,both,one_2,one_4,one_8,one_16,one_32,one_64,none_64,both_64");
    for (name, history) in [("shelter", History::Shelter), ("mirror", History::Mirror)] {
        for gain in [0.8, 1.0, 1.08, 1.16, 1.2, 1.25, 1.3, 1.4, 1.6, 2.] {
            let base = Study::matched();
            let study = Study {
                history,
                law: Law { gain, ..base.law },
                ..base
            };
            let samples = (1..=32)
                .map(|s| peaks(study, s))
                .collect::<Result<Vec<_>>>()?;
            for threshold in [
                0.2, 0.3, 0.4, 0.5, 0.6, 0.65, 0.7, 0.72, 0.75, 0.8, 0.85, 0.9,
            ] {
                let mut counts = [[0; 4]; HORIZONS.len()];
                for path in &samples {
                    for (bin, &[x, y]) in counts.iter_mut().zip(path) {
                        bin[usize::from(x >= threshold) + 2 * usize::from(y >= threshold)] += 1;
                    }
                }
                let [zero, a, b, both] = counts[0];
                let [_, n2, n4, n8, n16, n32, n64] = counts.map(|[_, p, q, _]| p + q);
                println!("{name},{gain},{threshold},{},{zero},{a},{b},{both},{n2},{n4},{n8},{n16},{n32},{n64},{},{}",
                    samples.len(),counts[6][0],counts[6][3]);
            }
        }
    }
    Ok(())
}

pub(super) fn witness(seed: Option<&str>, side: Option<&str>, long: bool) -> Check {
    let seed = seed
        .map(str::parse)
        .transpose()?
        .unwrap_or(if long { 113 } else { WITNESS });
    let mut study = Study::matched();
    if long {
        study.law.gain = 1.25;
        study.law.threshold = 0.72;
    }
    let r = experiment(study, seed, if long { HORIZONS[6] } else { WINDOW }, true)?;
    if let Some(label) = side {
        let k = match label {
            "a" => 0,
            "b" => 1,
            _ => return Err("expected a or b".into()),
        };
        optical::emit(r.trace[k].iter().copied());
        return Ok(());
    }
    println!("seed,contact,eye,lag,shutter,out_pilot,out_probe,out_red,in_pilot,in_probe,in_red");
    for (k, pair) in r.samples.into_iter().enumerate() {
        // Preserve the complete path through the first two decisions,
        // then retain every crest in the extended observation.
        if long && k > 40 && pair.iter().all(|s| s.flash.is_none()) {
            continue;
        }
        for (s, eye) in pair.into_iter().zip(["a", "b"]) {
            let light = if let Some(e) = s.flash {
                let [u, v, w] = e.sent;
                let [p, q, r] = e.received;
                format!("{u},{v},{w},{p},{q},{r}")
            } else {
                ",,,,,".to_string()
            };
            println!("{seed},{k},{eye},{:.12},{:.12},{light}", s.lag, s.x);
        }
    }
    Ok(())
}

// Direct emissions, including their optical effects, on fresh continuations.
// Count an equal past only through the input of the FIRST additional shot.
pub(super) fn duration() -> Result {
    println!("case,seed,gain,threshold,horizon,same_body,same_partners,same_fields,same_input,second_a,second_b,peak_a,peak_b,last_a,last_b,cross_a,cross_b");
    let base = Study::matched();
    for (name, gain, threshold, history) in [
        ("original", 1.16, 0.72, History::Shelter),
        ("shelter", 1.08, 0.3, History::Shelter),
        ("middle", 1.25, 0.72, History::Shelter),
        ("latched", 1.25, 0.72, History::Shelter),
        ("swapped", 1.25, 0.72, History::Shelter),
        ("erased", 1.25, 0.72, History::Shelter),
        ("high", 1.6, 0.9, History::Shelter),
        ("mirror", 1.6, 0.9, History::Mirror),
    ] {
        let study = Study {
            history,
            swap: name == "swapped",
            erase: name == "erased",
            law: Law {
                latch: name == "latched",
                gain,
                threshold,
                ..base.law
            },
            ..base
        };
        for seed in 97..=160 {
            let horizon = HORIZONS[6];
            let r = experiment(study, seed, horizon, true)?;
            let first = r.second().into_iter().flatten().min().unwrap_or(horizon);
            let [a, b] = r.second().map(num);
            let mut peak = [0.0f64; 2];
            let mut last = [0.0; 2];
            for pair in &r.samples {
                for (i, s) in pair.iter().enumerate() {
                    if s.flash.is_some() {
                        peak[i] = peak[i].max(s.x.abs());
                        last[i] = s.x;
                    }
                }
            }
            let [u, v] = peak;
            let [p, q] = last;
            let [ca, cb] =
                [0, 1].map(|i| num(r.samples.iter().position(|s| s[i].x.abs() >= threshold)));
            println!("{name},{seed},{gain},{threshold},{horizon},{},{},{},{},{a},{b},{u:.12},{v:.12},{p:.12},{q:.12},{ca},{cb}",r.same_body,r.same_partners,r.same_until_extra,r.same_input(first));
        }
    }
    Ok(())
}

// A selected example, never included again in the frequency estimate.
pub(super) fn runout() -> Result {
    println!("case,seed,interval,eye,second,crest_peak,reserve,vibration,shutter_energy,fuel,heat,energy_error");
    let base = Study::matched();
    for (name, latch) in [("middle", false), ("latched", true)] {
        let study = Study {
            law: Law {
                gain: 1.25,
                threshold: 0.72,
                latch,
                ..base.law
            },
            ..base
        };
        let r = experiment(study, 113, 8192, false)?;
        let second = r.second();
        for check in r.checks {
            let k = check.interval;
            for (i, eye) in ["a", "b"].into_iter().enumerate() {
                let at = num(second[i].filter(|t| *t <= k));
                let b = check.balance[i];
                println!("{name},113,{k},{eye},{at},{:.12},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.4e}",
                    check.peak[i],b.reserve,b.vibration,b.shutter,b.fuel,b.heat,check.error);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_displacement_can_cross_between_crests_and_return() -> Result {
        let mut study = Study::matched();
        study.law.gain = 1.25;
        study.law.threshold = 0.72;
        let r = experiment(study, 113, 8, true)?;
        assert!(r.same_body && r.same_partners && r.same_until_extra && r.same_input(2));
        assert!(r.samples[35][1].x < -study.law.threshold);
        assert_eq!(r.samples[35][1].flash, None);
        assert!(r.samples[37][1].x.abs() < study.law.threshold);
        assert_eq!(r.second(), [Some(2), None]);
        let swap = experiment(
            Study {
                swap: true,
                ..study
            },
            113,
            8,
            false,
        )?;
        assert_eq!(swap.trace[0], r.trace[1]);
        assert_eq!(swap.trace[1], r.trace[0]);
        study.law.latch = true;
        let latch = experiment(study, 113, 8, true)?;
        assert_eq!(latch.second(), [Some(2), Some(2)]);
        assert_eq!(latch.samples[35][1].x, latch.samples[37][1].x);
        Ok(())
    }

    #[test]
    fn the_sweep_agrees_with_real_emission_through_first_passage() -> Result {
        let mut study = Study::matched();
        for (seed, gain) in [(1, 1.08), (6, 1.25), (10, 1.6)] {
            study.law.gain = gain;
            let path = peaks(study, seed)?;
            for threshold in [0.3, 0.72, 0.9] {
                study.law.threshold = threshold;
                let second = experiment(study, seed, 64, false)?.second();
                for (k, top) in HORIZONS.into_iter().zip(path) {
                    assert_eq!(
                        top.map(|x| x >= threshold),
                        second.map(|t| t.is_some_and(|u| u <= k))
                    );
                }
            }
        }
        Ok(())
    }
}
