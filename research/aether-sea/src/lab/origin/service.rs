//! Matched counterfactuals, not a consensus protocol.
//! The observer receives only Exposure. Shutdown and fault boundaries
//! belong to this laboratory. Primary writes cannot drive the detector.
use super::optical::{HEARTBEAT as FLOOR, PATIENCE};
use super::*;
use aether_sea::origin::{Exposure, Watch};
use std::collections::VecDeque;

const START: usize = 24;
const RESUME: usize = 48;
const END: usize = 80;
const EXTRA: usize = 8192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    Live,
    Pause,
    Crash,
    Shutter,
    Delay,
    Gone,
    Frozen,
}

use Fault::*;
const CASES: [(&str, Fault); 7] = [
    ("live", Live),
    ("pause", Pause),
    ("crash", Crash),
    ("shutter", Shutter),
    ("delay", Delay),
    ("gone", Gone),
    ("frozen", Frozen),
];

struct Frame {
    light: Exposure,
    // From the laboratory only. Neither write count nor causality
    // information is accessible to Watch::see.
    primary: usize,
    concurrent: usize,
    attempts: usize,
    held: usize,
    off: bool,
}

// The primary commits on its own local crests. Track the last write in
// each contact's causal past. A write on the same event is included.
#[derive(Default)]
struct Writes {
    total: usize,
    previous: usize,
    seen: [usize; N],
}

impl Writes {
    fn meeting(&mut self, [i, j]: [usize; 2], commit: bool) {
        if commit {
            self.total += 1;
        }
        let latest = if commit {
            self.total
        } else {
            self.seen[i].max(self.seen[j])
        };
        self.seen[i] = latest;
        self.seen[j] = latest;
    }

    fn observe(&mut self, watcher: usize) -> (usize, usize) {
        let count = self.total - self.previous;
        let unrelated = self.total - self.previous.max(self.seen[watcher]);
        self.previous = self.total;
        (count, unrelated)
    }
}

// Choose the primary's first retained companion other than the watcher.
// The split is an intervention on the scheduler, never a distance input.
fn partition(base: &Trial, a: usize, b: usize) -> Result<[bool; N]> {
    let mut group = [false; N];
    group[b] = true;
    let mut t = base.clone();
    t.seed ^= 0x55ab_0418; // Independent draw from already retained contacts.
    for _ in 0..(N * 512) {
        let (pair, hit) = t.next(|_| Device::Dark)?;
        if hit.is_some() && pair.contains(&b) && !pair.contains(&a) {
            for i in pair {
                group[i] = true;
            }
            return Ok(group);
        }
    }
    Err("no companion for a live partition")
}

fn trial(base: &Trial, a: usize, b: usize, fault: Fault) -> Result<(Vec<Frame>, usize)> {
    let mut t = base.clone();
    let mut frames = Vec::new();
    let mut writes = Writes::default();
    let mut backlog = VecDeque::new();
    let group = if fault == Delay {
        partition(base, a, b)?
    } else {
        [false; N]
    };
    let mut extra = 0;
    for attempts in 1..=N * 8192 {
        let k = frames.len();
        if fault == Frozen && k == START {
            if extra == EXTRA {
                break;
            }
            extra += 1;
        }
        let during = (START..RESUME).contains(&k);
        let off = (fault == Pause && during) || (matches!(fault, Crash | Gone) && k >= START);
        let pair = if let Some(pair) = (k >= RESUME).then(|| backlog.pop_front()).flatten() {
            pair
        } else {
            t.cloud.offer(&mut t.seed, t.recall)?
        };
        let [i, j] = pair;
        if fault == Frozen && k >= START && pair.contains(&a) {
            // The instrument itself can no longer close an exposure.
            continue;
        }
        if fault == Gone && off && pair.contains(&b) {
            continue;
        }
        if fault == Delay && during && group[i] != group[j] {
            backlog.push_back(pair);
            continue;
        }
        let visible = !(off || fault == Shutter && during);
        let devices = pair.map(|id| {
            if id == a {
                Device::Dial
            } else if id == b && visible {
                Device::Beacon
            } else {
                Device::Dark
            }
        });
        if let Some(hit) = t.cloud.meet(pair, devices)? {
            let commit = !off
                && pair
                    .into_iter()
                    .zip(hit.crests)
                    .any(|(p, crest)| p == b && crest);
            writes.meeting(pair, commit);
            for ((p, e), crest) in pair.into_iter().zip(hit.flashes).zip(hit.crests) {
                if p == a && crest {
                    let (primary, concurrent) = writes.observe(a);
                    frames.push(Frame {
                        light: e.ok_or("dial ran out of fuel")?,
                        primary,
                        concurrent,
                        attempts,
                        held: backlog.len(),
                        off,
                    });
                }
            }
        }
        if frames.len() == END {
            break;
        }
    }
    let expected = if fault == Frozen { START } else { END };
    if frames.len() != expected {
        return Err("service cut incomplete");
    }
    Ok((frames, writes.total - writes.previous))
}

pub(super) fn run(detail: bool) -> Result {
    if detail {
        println!("case,seed,k,attempts,held,off,pilot,probe,red,above,armed,write_a,writes_b,unrelated,prefix");
    } else {
        println!("case,seed,watcher,primary,floor,patience,marks,armed_at_cut,writing_at_cut,matching_crash,first_write,last_light,writes_a,writes_b,both,unrelated,after_resume,held_end,outside_b");
    }
    for seed in 1..=if detail { 2 } else { 8 } {
        let (base, order) = specimen(seed)?;
        let &[a, b, ..] = order.as_slice() else {
            return Err("two sources required");
        };
        let (crash, _) = trial(&base, a, b, Crash)?;
        for (name, fault) in CASES {
            let (samples, outside) = trial(&base, a, b, fault)?;
            let shared = samples
                .iter()
                .zip(&crash)
                .take_while(|(x, y)| x.light == y.light)
                .count();
            if matches!(fault, Shutter | Pause) && shared < RESUME {
                return Err("distinguishable fault prefixes");
            }
            for (floor, patience) in [(FLOOR, PATIENCE), (FLOOR, 8), (0.00001, 3), (0.01, 3)] {
                if detail && (floor != FLOOR || patience != PATIENCE) {
                    continue;
                }
                let mut watch = Watch::new(floor, patience)?;
                let mut armed = false;
                let mut writing = false;
                let (mut first, mut last) = (None, None);
                let (mut standby, mut primary, mut both, mut unrelated, mut late) = (0, 0, 0, 0, 0);
                for (k, f) in (1..).zip(&samples) {
                    let write = watch.see(f.light)?;
                    let [x, y, z] = f.light.received;
                    let above = z >= floor;
                    let conflicts = if write { f.concurrent } else { 0 };
                    if k == START {
                        armed = watch.armed();
                        writing = write;
                    }
                    if k > START {
                        primary += f.primary;
                        if above {
                            last = Some(k);
                        }
                        if write {
                            first.get_or_insert(k);
                            standby += 1;
                            both += usize::from(f.primary > 0);
                            unrelated += conflicts;
                            if k > RESUME {
                                late += usize::from(f.primary > 0);
                            }
                        }
                    }
                    if detail {
                        println!("{name},{seed},{k},{},{},{},{x:.12e},{y:.12e},{z:.12e},{above},{},{write},{},{conflicts},{}",
                            f.attempts,f.held,f.off,watch.armed(),f.primary,k<=shared);
                    }
                }
                if !detail {
                    println!("{name},{seed},{a},{b},{floor},{patience},{},{armed},{writing},{shared},{},{},{standby},{primary},{both},{unrelated},{late},{},{outside}",
                        samples.len(),num(first),num(last),samples.last().unwrap().held);
                }
            }
        }
    }
    Ok(())
}

pub(super) fn beacon(case: &str, seed: Option<&str>) -> Check {
    let seed = seed.map(str::parse).transpose()?.unwrap_or(SEED);
    let (_, fault) = CASES
        .iter()
        .find(|x| x.0 == case)
        .ok_or("unknown beacon case")?;
    let (base, order) = specimen(seed)?;
    let &[a, b, ..] = order.as_slice() else {
        return Err("two sources required".into());
    };
    let (frames, _) = trial(&base, a, b, *fault)?;
    optical::emit(frames.into_iter().map(|f| f.light));
    Ok(())
}
