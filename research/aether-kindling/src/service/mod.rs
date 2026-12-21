//! The laboratory chooses interventions. It never tells another worker a
//! peer's name, status, clock or eligibility.
mod native;
pub mod returned;
mod worker;
use aether_kindling::{optics::*, *};
pub use native::serve;
use native::Pipe;
use std::collections::{BTreeMap, VecDeque};
use std::io;
use worker::*;

const DURATION: usize = 1024;

#[derive(Clone, Copy)]
enum Fault {
    None,
    Kill(usize),
    Shutter(usize, usize),
    Both(usize),
    Delay(usize, usize),
    Pause(usize, usize),
}
#[derive(Clone, Copy)]
struct Trial {
    name: &'static str,
    initial: Sky,
    route: Route,
    first: bool,
    fault: Fault,
    repeat: bool,
}

fn trials() -> Vec<Trial> {
    use Fault::*;
    let base = Trial {
        name: "relay",
        initial: flash(),
        route: Route::Forward,
        first: false,
        fault: None,
        repeat: false,
    };
    let paired = Trial {
        name: "balanced",
        initial: twins(),
        route: Route::Comb,
        ..base
    };
    let mut shifted = flash();
    shifted.rotate_right(1);
    let mut all = NIGHT;
    for a in &mut all {
        a[0] = 1.;
    }
    vec![
        base,
        Trial {
            name: "first",
            first: true,
            ..base
        },
        Trial {
            name: "rotated",
            initial: shifted,
            ..base
        },
        Trial {
            name: "reverse",
            route: Route::Back,
            ..base
        },
        Trial {
            name: "unlit",
            initial: NIGHT,
            ..base
        },
        Trial {
            name: "tied",
            initial: all,
            ..base
        },
        Trial {
            name: "early",
            fault: Kill(128),
            ..base
        },
        Trial {
            name: "death",
            fault: Kill(256),
            ..base
        },
        Trial {
            name: "late",
            fault: Kill(320),
            ..base
        },
        Trial {
            name: "spent",
            fault: Kill(416),
            ..base
        },
        Trial {
            name: "shutter",
            fault: Shutter(256, DURATION),
            ..base
        },
        Trial {
            name: "brief",
            fault: Shutter(256, 320),
            ..base
        },
        Trial {
            name: "delay",
            fault: Delay(256, 64),
            ..base
        },
        Trial {
            name: "pause",
            fault: Pause(224, 352),
            ..base
        },
        Trial {
            name: "retry",
            repeat: true,
            ..base
        },
        paired,
        Trial {
            name: "broken",
            fault: Kill(256),
            ..paired
        },
        Trial {
            name: "hidden",
            fault: Shutter(256, DURATION),
            ..paired
        },
        Trial {
            name: "restored",
            fault: Shutter(256, 268),
            ..paired
        },
        Trial {
            name: "muted",
            fault: Both(256),
            ..paired
        },
        Trial {
            name: "stagger",
            fault: Delay(256, 64),
            ..paired
        },
        Trial {
            name: "missed",
            fault: Kill(320),
            ..paired
        },
        Trial {
            name: "diffuse",
            route: Route::Diffuse,
            fault: Kill(256),
            ..paired
        },
    ]
}

enum Site {
    Process(Pipe),
    Model(Box<Worker>),
    Gone,
}
impl Site {
    fn new(live: bool, first: bool) -> io::Result<Self> {
        Ok(if live {
            Self::Process(Pipe::spawn(first)?)
        } else {
            Self::Model(Box::new(Worker::new(if first {
                Law::default()
            } else {
                relay()
            })))
        })
    }
    fn expose(&mut self, input: &Field) -> io::Result<View> {
        match self {
            Self::Process(p) => p.expose(input),
            Self::Model(m) => Ok(m.expose(input)),
            Self::Gone => Ok(View::default()),
        }
    }
    fn offer(&mut self, key: u32) -> io::Result<Reply> {
        match self {
            Self::Process(p) => p.offer(key),
            Self::Model(m) => Ok(m.offer(key)),
            Self::Gone => Ok(Reply::default()),
        }
    }
    fn stop(&mut self, kill: bool) -> io::Result<()> {
        if let Self::Process(child) = self {
            child.finish(kill)?;
        }
        *self = Self::Gone;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Evidence {
    input: [u64; N],
    received: [u64; N + 6],
    offered: Option<u32>,
    reply: Reply,
}

#[derive(Debug, PartialEq)]
struct Row {
    key: u32,
    charges: [f64; 3],
    results: [Reply; 3],
    fresh: usize,
    cached: usize,
    /// Effects past the first use of a key, even across different offers.
    duplicate: usize,
    /// An ordinal occupied by a different key on a different ledger.
    conflict: usize,
    paid: f64,
    removed: f64,
    error: f64,
}

#[derive(Debug, PartialEq, Default)]
struct Run {
    history: [Vec<Evidence>; 3],
    row: Vec<Row>,
}

#[derive(Default)]
struct Audit {
    keys: BTreeMap<u32, usize>,
    slots: BTreeMap<u32, u32>,
    spent: f64,
}
impl Audit {
    fn tally(&mut self, key: u32, results: &[Reply; 3]) -> (usize, usize, usize, usize) {
        let (mut fresh, mut cached, mut duplicate, mut conflict) = (0, 0, 0, 0);
        for r in results {
            if matches!(r.state, Status::Absent | Status::Empty) {
                continue;
            }
            assert_eq!(r.result, (key as u64) * (key as u64 + 1) / 2);
            if r.state == Status::Cached {
                cached += 1;
                continue;
            }
            fresh += 1;
            self.spent += PRICE;
            let copies = self.keys.entry(key).or_insert(0);
            duplicate += usize::from(*copies != 0);
            *copies += 1;
            let first = self.slots.entry(r.ordinal).or_insert(key);
            conflict += usize::from(*first != key);
        }
        (fresh, cached, duplicate, conflict)
    }
}

fn retry(site: &mut Site, key: u32) -> io::Result<Reply> {
    let r = site.offer(key)?;
    let again = site.offer(key)?;
    let expected = if r.state == Status::Insert {
        Status::Cached
    } else {
        r.state
    };
    assert_eq!(
        again,
        Reply {
            state: expected,
            ..r
        }
    );
    Ok(r)
}

fn run(trial: Trial, native: bool) -> io::Result<Run> {
    let mut sites: Vec<_> = (0..3)
        .map(|_| Site::new(native, trial.first))
        .collect::<io::Result<_>>()?;
    let mut guides = Guides::new(trial.route, FLIGHT, trial.initial);
    let mut extra = VecDeque::new();
    let mut trace = Run::default();
    let mut audit = Audit::default();
    let mut views = [View::default(); 3];
    let mut old = 0.;
    let mut removed = 0.;
    let mut dumped = 0.;
    let initial = AMBIENT * (3 * N) as f64 + sum(&trial.initial);
    for t in 0..DURATION {
        if matches!(trial.fault,Fault::Kill(k) if k==t) {
            removed += views[0].total();
            old += views[0].heat_lost;
            sites[0].stop(true)?;
        }
        let incident = guides.incident();
        for i in 0..3 {
            if matches!(sites[i], Site::Gone) {
                dumped += energy(&incident[i]);
            }
            views[i] = sites[i].expose(&incident[i])?;
            trace.history[i].push(Evidence {
                input: incident[i].map(f64::to_bits),
                received: views[i].words(),
                offered: None,
                reply: Reply::default(),
            });
        }
        let mut rays = views.map(|x| x.field);
        for (i, ray) in rays.iter_mut().enumerate() {
            let shutter = match trial.fault {
                Fault::Shutter(a, b) => i == 0 && (a..b).contains(&t),
                Fault::Both(a) => i < 2 && t >= a,
                _ => false,
            };
            if shutter {
                dumped += (1. - TAP) * energy(ray);
                *ray = DARK;
            }
        }
        if let Fault::Delay(start, delay) = trial.fault {
            if t >= start {
                // Each withheld emission arrives once, in order, with
                // an additional delay. This increases path length permanently.
                extra.push_back(rays[0]);
                rays[0] = if extra.len() > delay {
                    extra.pop_front().unwrap()
                } else {
                    DARK
                };
            }
        }
        guides.advance(&rays);
        if (t + 1) % WIDTH != 0 {
            continue;
        }
        let key = if trial.repeat {
            1
        } else {
            ((t + 1) / WIDTH) as u32
        };
        let charges = views.map(|v| v.charge);
        let mut results = [Reply::default(); 3];
        for i in 0..3 {
            if matches!(sites[i], Site::Gone)
                || (i == 0 && matches!(trial.fault,Fault::Pause(a,b) if (a..b).contains(&t)))
            {
                continue;
            }
            let r = retry(&mut sites[i], key)?;
            trace.history[i][t].offered = Some(key);
            trace.history[i][t].reply = r;
            if r.state == Status::Insert {
                views[i].charge -= PRICE;
            }
            results[i] = r;
        }
        let (fresh, cached, duplicate, conflict) = audit.tally(key, &results);
        let inside = guides.contents()
            + (1. - TAP) * extra.iter().map(energy).sum::<f64>()
            + views.iter().map(|v| v.total() + v.heat_lost).sum::<f64>();
        let error = (inside + old + removed + dumped + audit.spent - initial).abs();
        assert!(error < 1e-10, "{} at {t}: {error}", trial.name);
        trace.row.push(Row {
            key,
            charges,
            results,
            fresh,
            cached,
            duplicate,
            conflict,
            paid: audit.spent,
            removed,
            error,
        });
    }
    for site in &mut sites {
        site.stop(false)?;
    }
    Ok(trace)
}

fn match_counts(a: &Run, b: &Run) -> [usize; 3] {
    std::array::from_fn(|i| {
        a.history[i]
            .iter()
            .zip(&b.history[i])
            .take_while(|(x, y)| x == y)
            .count()
    })
}
fn mark(s: Status) -> char {
    match s {
        Status::Absent => '-',
        Status::Empty => '0',
        Status::Insert => '1',
        Status::Cached => 'c',
    }
}
pub fn audit(native: bool) -> io::Result<()> {
    let mut records = BTreeMap::new();
    for trial in trials() {
        let control = run(trial, false)?;
        if native {
            let observed = run(trial, true)?;
            if observed != control {
                return Err(io::Error::other(format!(
                    "worker and replay disagree in {}",
                    trial.name
                )));
            }
        }
        records.insert(trial.name, control);
    }
    println!("case,at,key,state,charge0,charge1,charge2,ordinal0,ordinal1,ordinal2,result0,result1,result2,fresh,cached,duplicate,conflict,paid,removed,error,prefix0,prefix1,prefix2,compared");
    for trial in trials() {
        let name = trial.name;
        let trace = &records[name];
        let other = match name {
            "shutter" => "death",
            "hidden" => "broken",
            "pause" => "relay",
            "restored" | "balanced" | "muted" | "stagger" | "missed" => "broken",
            "death" => "shutter",
            "broken" => "hidden",
            _ => "relay",
        };
        let m = match_counts(trace, &records[other]);
        if matches!(name, "shutter" | "hidden" | "pause") {
            assert_eq!(m[1..], [DURATION; 2]);
        }
        for (k, r) in trace.row.iter().enumerate() {
            let at = (k + 1) * WIDTH;
            let state: String = r.results.iter().map(|x| mark(x.state)).collect();
            print!("{name},{at},{},{state}", r.key);
            for c in r.charges {
                print!(",{c:.12e}");
            }
            for x in r.results {
                print!(",{}", x.ordinal);
            }
            for x in r.results {
                print!(",{}", x.result);
            }
            println!(
                ",{},{},{},{},{:.12e},{:.12e},{:.5e},{},{},{},{other}",
                r.fresh,
                r.cached,
                r.duplicate,
                r.conflict,
                r.paid,
                r.removed,
                r.error,
                m[0].min(at),
                m[1].min(at),
                m[2].min(at)
            );
        }
    }
    Ok(())
}
