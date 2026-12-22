use super::*;
use aether_fathom::lamp::Sample;
use aether_fathom::{bench::*, ruler::*};

fn lines(setup: Setup) -> [Scan; 5] {
    let sites: Vec<_> = (FIRST..=LAST).collect();
    LANES.map(|l| scan(setup, l, &sites, None))
}
pub fn far() {
    let setup = Setup::default();
    println!("lane,site,count,step,sign,rate,difference,bin,second,second_sign,second_bin,energy,heat,drift");
    for (lane, s) in LANES.iter().zip(lines(setup)) {
        let error = s.final_energy + s.heat - s.initial;
        for (i, events) in s.events.iter().enumerate() {
            let one = |j: usize| {
                events.get(j).map_or((-1, 0, 0., 0., 0), |c| {
                    let m = c.mark(setup.gain);
                    (
                        c.step as i64,
                        if m.positive { 1 } else { -1 },
                        c.sample.rate,
                        c.sample.difference,
                        m.angle,
                    )
                })
            };
            let (t, sign, p, b, k) = one(0);
            let (u, r, _, _, z) = one(1);
            println!(
                "{},{},{},{t},{sign},{p},{b},{k},{u},{r},{z},{},{},{error}",
                lane.id,
                FIRST + i,
                events.len(),
                s.initial,
                s.heat
            );
        }
    }
}

fn row(a: usize, d: usize, reading: Reading) {
    let actual = d as f64 / 10.;
    let Reading::Distances(v) = reading else {
        println!("{a},{d},-1,0,-1,-1,-1,-1,-");
        return;
    };
    let count = v.len();
    let ok = v.iter().any(|r| r.contains(actual));
    let (lo, hi, width, err) = if let [r] = v.as_slice() {
        (r.lo, r.hi, r.width(), ((r.lo + r.hi) * 0.5 - actual).abs())
    } else {
        (-1., -1., -1., -1.)
    };
    let intervals = v
        .iter()
        .map(|r| format!("{}:{}", r.lo, r.hi))
        .collect::<Vec<_>>()
        .join("|");
    println!(
        "{a},{d},{count},{},{lo},{hi},{width},{err},{}",
        flag(ok),
        if intervals.is_empty() {
            "-"
        } else {
            &intervals
        }
    );
}

fn pairs(mut run: impl FnMut(usize, usize)) {
    for a in (160..=200).step_by(5) {
        for d in 1..=120 {
            run(a, d)
        }
    }
}
pub fn blind() {
    let s = Setup::default();
    let all = lines(s);
    let rule = Ruler::default();
    println!("site_a,tenths,components,contains,lower,upper,width,error,intervals");
    pairs(|a, d| {
        let r = marks(&all, a - FIRST, a + d - FIRST, 0, s.gain);
        let reading = rule.read(&r);
        let swap = r.map(|[a, b]| [b, a]);
        assert_eq!(reading, rule.read(&swap));
        row(a, d, reading);
    })
}

#[derive(Default)]
struct Counts {
    n: usize,
    pending: usize,
    empty: usize,
    many: usize,
    many_ok: usize,
    full: usize,
    hit: usize,
    wrong: usize,
    width: f64,
    max_width: f64,
    err: f64,
    max_err: f64,
    first: Option<(usize, usize)>,
}
impl Counts {
    fn add(&mut self, a: usize, d: usize, reading: Reading) {
        self.n += 1;
        let x = d as f64 / 10.;
        match reading {
            Reading::Pending => self.pending += 1,
            Reading::Distances(v) if v.is_empty() => self.empty += 1,
            Reading::Distances(v) if v.len() > 1 => {
                self.many += 1;
                self.many_ok += usize::from(v.iter().any(|r| r.contains(x)));
            }
            Reading::Distances(v) => {
                let r = v[0];
                if r.width() >= 12. {
                    self.full += 1;
                    return;
                }
                let e = ((r.hi + r.lo) / 2. - x).abs();
                self.err += e;
                self.width += r.width();
                self.max_width = self.max_width.max(r.width());
                self.max_err = self.max_err.max(e);
                if r.contains(x) {
                    self.hit += 1;
                    return;
                }
                self.wrong += 1;
            }
        }
        self.first.get_or_insert((a, d));
    }
    fn header() {
        println!("case,n,pending,empty,many,many_ok,full,hit,wrong,mean_width,max_width,mean_error,max_error,first_a,first_d")
    }
    fn print(self, name: &str) {
        let denom = (self.hit + self.wrong).max(1) as f64;
        let (a, d) = self.first.unwrap_or_default();
        println!(
            "{name},{},{},{},{},{},{},{},{},{},{},{},{},{a},{d}",
            self.n,
            self.pending,
            self.empty,
            self.many,
            self.many_ok,
            self.full,
            self.hit,
            self.wrong,
            self.width / denom,
            self.max_width,
            self.err / denom,
            self.max_err
        )
    }
}
pub fn choices() {
    let s = Setup::default();
    let all = lines(s);
    let rule = Ruler::default();
    Counts::header();
    for (name, reader) in [
        ("declared", rule),
        ("one", Ruler { lanes: 1, ..rule }),
        ("three", Ruler { lanes: 3, ..rule }),
        (
            "unsigned",
            Ruler {
                use_face: false,
                ..rule
            },
        ),
        (
            "face",
            Ruler {
                use_angle: false,
                ..rule
            },
        ),
        (
            "strict",
            Ruler {
                tolerance: 0.1,
                ..rule
            },
        ),
        (
            "broad",
            Ruler {
                tolerance: 0.3,
                ..rule
            },
        ),
        (
            "loose",
            Ruler {
                tolerance: 0.5,
                ..rule
            },
        ),
        ("long", Ruler { limit: 48., ..rule }),
        ("second", rule),
        ("opposite", rule),
        ("reversed", rule),
    ] {
        let mut c = Counts::default();
        pairs(|a, d| {
            let mut r = marks(
                &all,
                a - FIRST,
                a + d - FIRST,
                usize::from(name == "second"),
                s.gain,
            );
            for pair in &mut r {
                if let Some(b) = &mut pair[1] {
                    match name {
                        "opposite" => b.positive = !b.positive,
                        "reversed" => b.angle = -b.angle,
                        _ => {}
                    }
                }
            }
            c.add(a, d, reader.read(&r))
        });
        c.print(name)
    }
}

fn tags(r: &Record) -> String {
    r.iter()
        .map(|pair| {
            pair[1].map_or_else(
                || "_".into(),
                |m| format!("{}{}", if m.positive { 'p' } else { 'n' }, m.angle),
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}
pub fn price() {
    // Re-run propagation for each draw, on the same line as the second tap.
    // Every candidate B is passive. Only A can change the wave.
    let s = Setup::default();
    let rule = Ruler::default();
    let taps: Vec<_> = (160..=280).collect();
    println!("fraction,work,drift,marks_a,marks_b,site_a,tenths,components,contains,lower,upper,width,error,intervals");
    for fraction in [0., 1. / 16., 0.25, 1.] {
        let scans = LANES.map(|lane| scan(s, lane, &taps, Some((160, fraction))));
        let mut paid = 0.;
        let mut drift = 0_f64;
        for scan in &scans {
            let work = scan.events[0][0].work;
            paid += work;
            drift = drift.max((scan.initial - scan.final_energy - work - scan.heat).abs());
        }
        let base = tags(&marks(&scans, 0, 0, 0, s.gain));
        for d in 1..=120 {
            let r = marks(&scans, 0, d, 0, s.gain);
            print!("{fraction},{paid},{drift},{base},{},", tags(&r));
            row(160, d, rule.read(&r));
        }
    }
}

// Use a shorter window to compare exactly the same pairs at finer pitch.
fn evaluate(name: &str, s: Setup, all: &[Scan; 5]) {
    let rule = Ruler::default();
    let mut count = Counts::default();
    for a in (160..=180).step_by(5) {
        for d in 1..=40 {
            let r = marks(all, a - FIRST, a + d - FIRST, 0, s.gain);
            count.add(a, d, rule.read(&r))
        }
    }
    count.print(name)
}
fn subset(s: Setup) -> [Scan; 5] {
    let sites: Vec<_> = (FIRST..=220).collect();
    LANES.map(|l| scan(s, l, &sites, None))
}
pub fn changes() {
    let s = Setup {
        half: 164.,
        until: 148.,
        ..Setup::default()
    };
    Counts::header();
    let law = s.law;
    for (name, q) in [
        ("control", s),
        ("less", Setup { power: 0.99, ..s }),
        ("more", Setup { power: 1.01, ..s }),
        (
            "light_drag",
            Setup {
                law: Law {
                    drag: 0.0001,
                    ..law
                },
                ..s
            },
        ),
        (
            "drag",
            Setup {
                law: Law { drag: 0.001, ..law },
                ..s
            },
        ),
        (
            "harmonic",
            Setup {
                law: Law {
                    harmonic: true,
                    ..law
                },
                ..s
            },
        ),
    ] {
        evaluate(name, q, &subset(q));
    }
}
pub fn resolution() {
    let s = Setup {
        half: 164.,
        until: 148.,
        ..Setup::default()
    };
    let half_step = Setup {
        law: Law {
            dt: 0.0125,
            ..s.law
        },
        ..s
    };
    let fine = Setup {
        law: Law::new(0.05),
        ..s
    };
    Counts::header();
    evaluate("half_step", half_step, &subset(half_step));
    let all = subset(fine);
    evaluate("fine_native", fine, &all);
    evaluate("fine_adjusted", Setup { gain: 20., ..fine }, &all);
}

// A negative value from the acceleration bound alone can be inconclusive.
// Only then evaluate the extrema of the actual quadratic interpolant.
fn margins(a: &Line) -> (f64, f64) {
    let quick = a.clearance();
    if quick > 0. {
        return (quick, quick);
    }
    let dt = a.law().dt;
    let mut peak = 0_f64;
    for i in 1..a.sites.len() - 1 {
        let v = a.sites[i];
        let acc = a.acceleration(i);
        let q = |t: f64| v.q + t * (v.p + t * 0.5 * acc);
        peak = peak.max(q(0.).abs()).max(q(dt).abs());
        if acc != 0. {
            let t = -v.p / acc;
            if (0.0..dt).contains(&t) {
                peak = peak.max(q(t).abs());
            }
        }
    }
    (quick, PI - peak)
}

#[derive(Clone, Copy)]
struct Gap {
    start: usize,
    last: usize,
    quick: f64,
    margin: f64,
    low: f64,
}
pub fn crossings() {
    audit(false)
}
pub fn breaks() {
    audit(true)
}

/// Record the full guide on precisely the far measurements. Only count
/// certified gaps with at least one full step. No tap sees this counter.
fn audit(detail: bool) {
    let s = Setup::default();
    if detail {
        println!("lane,blank,begin,end,bound,margin,low,certified")
    } else {
        println!("lane,site,step,sign,bin,blanks,certified,begin,end,margin,latest_min_peak");
    }
    for lane in LANES {
        let (mut a, start, _) = s.start(lane);
        let mut prior = [Sample::default(); POINTS];
        let mut read = [false; POINTS];
        let (mut blanks, mut safe) = (0, 0);
        let mut gap: Option<Gap> = None;
        let mut previous = (0., 0.);
        let mut latest = None;
        let mut seen = false;
        for t in start..=s.steps() {
            let peak = a.sites.iter().map(|v| v.q.abs()).fold(0., f64::max);
            if peak >= PI {
                if let Some(g) = gap.take() {
                    blanks += 1;
                    if g.margin > 0. && g.last > g.start {
                        safe += 1
                    }
                    if detail {
                        println!(
                            "{},{blanks},{},{},{},{},{},{safe}",
                            lane.id, g.start, g.last, g.quick, g.margin, g.low
                        );
                    }
                    latest = Some(g);
                }
                seen = true;
            } else if seen {
                let entry = gap.get_or_insert(Gap {
                    start: t,
                    last: t,
                    quick: PI,
                    margin: PI,
                    low: peak,
                });
                entry.last = t;
                entry.low = entry.low.min(peak);
                if entry.start != t {
                    entry.quick = entry.quick.min(previous.0);
                    entry.margin = entry.margin.min(previous.1);
                }
                previous = margins(&a);
            }
            for j in 0..POINTS {
                if read[j] {
                    continue;
                }
                let now = Sample::at(&a, a.origin() + FIRST + j);
                if now.entered(prior[j]) {
                    let m = Mark::from_crossing(now.threshold(prior[j]), s.gain);
                    let g = latest.expect("a distant first mark after a blank");
                    if !detail {
                        println!(
                            "{},{},{t},{},{},{blanks},{safe},{},{},{},{}",
                            lane.id,
                            j + FIRST,
                            if m.positive { 1 } else { -1 },
                            m.angle,
                            g.start,
                            g.last,
                            g.margin,
                            g.low
                        );
                    }
                    read[j] = true;
                }
                prior[j] = now;
            }
            if read.iter().all(|v| *v) {
                break;
            }
            a.step();
        }
        assert!(read.iter().all(|v| *v));
    }
}

/// Different meanings of a local sighting, on one evolution per lane.
/// None of the five observers can alter the torque or the calibration.
pub fn depth() {
    let setup = Setup::default();
    let factors = [0.5, 1., 1.1, 1.25, 1.5];
    println!("lane,site,peak,pi_units,step,sign,bin");
    for lane in LANES {
        let (mut a, start, _) = setup.start(lane);
        let mut reports = [[None; 5]; POINTS];
        let mut peak = [0_f64; POINTS];
        let mut prior = [Sample::default(); POINTS];
        for t in start..=setup.steps() {
            for j in 0..POINTS {
                let s = Sample::at(&a, a.origin() + FIRST + j);
                peak[j] = peak[j].max(s.q.abs());
                for (k, f) in factors.iter().enumerate() {
                    if reports[j][k].is_some() || s.q.abs() < PI * f {
                        continue;
                    }
                    // Scaling q alone changes the trigger level, while
                    // interpolating the same two rate and difference samples.
                    let scaled = |v: Sample| Sample { q: v.q / f, ..v };
                    let v = scaled(s).threshold(scaled(prior[j]));
                    let m = Mark::from_crossing(v, setup.gain);
                    reports[j][k] = Some((t as i64, if m.positive { 1 } else { -1 }, m.angle))
                }
                prior[j] = s;
            }
            a.step();
        }
        for j in 0..POINTS {
            for (f, hit) in factors.iter().zip(reports[j]) {
                let (t, sign, bin) = hit.unwrap_or((-1, 0, 0));
                println!("{},{},{},{f},{t},{sign},{bin}", lane.id, FIRST + j, peak[j])
            }
        }
    }
}

// Does an arbitrary trigger on a subcritical vibration do as well?
// Retain rates and half-differences to check alternative calibrations.
const WEAK: [f64; 4] = [0.125, 0.25, 0.5, 1.];
const STRONG: [f64; 4] = [0.5, 0.75, 1., 1.1];
const TAPS: usize = 81 + POINTS;
pub fn shallow() {
    record_levels(0.5, WEAK, true, &mut vec![])
}
pub fn levels() {
    record_levels(1., STRONG, true, &mut vec![])
}
fn record_levels(power: f64, levels: [f64; 4], write: bool, all: &mut Marks) {
    if write {
        println!("lane,power,peak,site,local_peak,level,step,sign,rate,difference,bin");
    }
    let s = Setup {
        power,
        ..Setup::default()
    };
    for lane in LANES {
        let (mut a, start, _) = s.start(lane);
        let mut peak = 0_f64;
        let mut peaks = [0_f64; TAPS];
        let mut prior = [Sample::default(); TAPS];
        let mut contacts = [[None; 4]; TAPS];
        let site = |j: usize| if j < 81 { 70 + j } else { FIRST + j - 81 };
        for t in start..=s.steps() {
            peak = a.sites.iter().map(|v| v.q.abs()).fold(peak, f64::max);
            for i in 0..TAPS {
                let v = Sample::at(&a, a.origin() + site(i));
                peaks[i] = peaks[i].max(v.q.abs());
                for (k, f) in levels.iter().enumerate() {
                    if contacts[i][k].is_none() && v.q.abs() >= PI * f {
                        let rescale = |u: Sample| Sample { q: u.q / f, ..u };
                        let cross = rescale(v).threshold(rescale(prior[i]));
                        contacts[i][k] = Some((t, cross));
                    }
                }
                prior[i] = v;
            }
            a.step();
        }
        if !write {
            all.push(contacts.map(|cs| cs.map(|c| c.map(|(_, s)| s))));
            continue;
        }
        for (i, trace) in contacts.iter().enumerate() {
            for (level, slot) in levels.iter().zip(trace) {
                let (t, sign, p, b, k) = slot.map_or((-1, 0, 0., 0., 0), |(t, c)| {
                    let m = Mark::from_crossing(c, s.gain);
                    (
                        t as i64,
                        if m.positive { 1 } else { -1 },
                        c.rate,
                        c.difference,
                        m.angle,
                    )
                });
                println!(
                    "{},{},{peak},{},{},{level},{t},{sign},{p},{b},{k}",
                    lane.id,
                    lane.lamp.work * s.power * 2.,
                    site(i),
                    peaks[i]
                );
            }
        }
    }
}

type Marks = Vec<[[Option<Sample>; 4]; TAPS]>;
pub fn rivals() {
    Counts::header();
    compare(0.5, WEAK, "weak");
    compare(1., STRONG, "full")
}
fn compare(power: f64, levels: [f64; 4], name: &str) {
    let mut all: Marks = vec![];
    record_levels(power, levels, false, &mut all);
    for (k, f) in levels.iter().enumerate() {
        let mut models = LANES;
        if k < 3 || power == 1. {
            for (i, lane) in models.iter_mut().enumerate() {
                let mut previous = 0.;
                let mut band = 0.;
                let mut rows = vec![];
                for (j, points) in all[i][..81].iter().enumerate() {
                    let Some(x) = points[k] else { continue };
                    let sign = x.q.signum();
                    if previous != 0. && sign != previous {
                        band += 1.;
                    }
                    previous = sign;
                    let a = (-10. * x.difference * sign).atan2(x.rate * sign);
                    rows.push([1., band, a, a * a, (70 + j) as f64 / 10.]);
                }
                let [_, p, u, v] = super::scale::regress(&rows);
                lane.pitch = p;
                lane.u = u;
                lane.v = v;
            }
        }
        for (label, fit) in [("old", &LANES), ("refit", &models)] {
            if power < 1. && k == 3 && label == "refit" {
                continue;
            }
            let mut c = Counts::default();
            pairs(|a, d| {
                let m = std::array::from_fn(|i| {
                    [a, a + d]
                        .map(|x| all[i][81 + x - FIRST][k].map(|s| Mark::from_crossing(s, 10.)))
                });
                c.add(a, d, Ruler::default().calibrated(&m, fit));
            });
            c.print(&format!("{name}_{label}_{f}"));
        }
    }
}
