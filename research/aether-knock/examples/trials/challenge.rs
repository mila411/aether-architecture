//! Question and response share one world. The observing policy has two inputs:
//! its chosen follow-up amplitude and the first nonempty detector reading.
use super::n;
use aether_knock::{
    closed::Episode,
    medium::{Light, Rotor},
    record::{Mark, Sample},
    search::{candidates, History, Kind, EXPOSURES, GAINS},
};
use std::{cmp::Ordering, collections::BTreeMap};

const DOSES: [f64; 9] = [0., 0.5, -0.5, 2., -2., 4., -4., 8., -8.];
const AT: [usize; 7] = [0, 1, 4, 8, 16, 32, 64];
struct Frame {
    sample: Sample,
    mark: Mark,
    local: Rotor,
    energy: f64,
    flying: f64,
    total: f64,
    received: f64,
}
struct Trial {
    h: History,
    first: usize,
    trace: Vec<Frame>,
    later: Episode,
    error: f64,
    initial: f64,
}
impl Trial {
    fn until(&self, other: &Trial) -> usize {
        assert_eq!(self.first, other.first);
        let k = self
            .trace
            .iter()
            .zip(&other.trace)
            .position(|(a, b)| a.mark != b.mark)
            .unwrap_or(self.trace.len());
        assert!(k > self.first);
        k - self.first
    }
    fn before(&self) -> f64 {
        self.trace[self.first].energy
    }
}

fn test(h: History, gain: u32, x: f64) -> Trial {
    let (mut line, _) = h.stage();
    let law = line.law();
    let initial = line.energy();
    let (mut cost, mut error, mut received) = (initial, 0_f64, 0.);
    let mut trace = vec![];
    let mut later = Episode::default();
    let mut first = None;
    let mut offer = Light::new(-0.5, 0.);
    for t in 0..69 {
        let got = line.observe(offer, false, |i, c| {
            if i == h.site && first.is_some() {
                later.see(law, t, c);
            }
        });
        received += got.energy();
        cost += offer.energy();
        let sample = Sample { sent: offer, got };
        let mark = sample.read(gain).unwrap();
        offer = Light::DARK;
        if first.is_none() && mark.returned() {
            first = Some(t);
            offer = Light::new(x, 0.);
        }
        let local = line.motion()[h.site - 1];
        let total = line.energy();
        error = error.max((total + received - cost).abs());
        trace.push(Frame {
            sample,
            mark,
            local,
            energy: law.energy(local),
            flying: line.flying(),
            total,
            received,
        });
        if first.is_some_and(|f| t == f + 64) {
            break;
        }
    }
    let first = first.unwrap();
    assert_eq!(trace.len(), first + 65);
    assert!(error < 1e-9);
    Trial {
        h,
        trace,
        first,
        later,
        error,
        initial,
    }
}

#[derive(Default)]
struct Count {
    pairs: usize,
    same: [usize; 7],
    early: usize,
    late: usize,
    resolve: usize,
    obscure: usize,
    active: usize,
    remnant: usize,
    quiet: usize,
    new: usize,
    lost: usize,
    error: f64,
}
impl Count {
    fn compare(&mut self, base: usize, now: usize) {
        self.pairs += 1;
        for (v, k) in self.same.iter_mut().zip(AT) {
            *v += usize::from(now > k);
        }
        match now.cmp(&base) {
            Ordering::Less => self.early += 1,
            Ordering::Greater => self.late += 1,
            Ordering::Equal => {}
        }
        self.resolve += usize::from(base == 65 && now < 65);
        self.obscure += usize::from(base < 65 && now == 65);
    }
    fn print(&self, site: usize, e: f64, gain: u32, x: f64) {
        let [a, b, c, d, f, g, h] = self.same;
        println!(
            "{site},{e},{gain},{x},{},{},{a},{b},{c},{d},{f},{g},{h},{},{},{},{},{},{},{},{},{},{}",
            x * x / 2.,
            self.pairs,
            self.early,
            self.late,
            self.resolve,
            self.obscure,
            self.active,
            self.remnant,
            self.quiet,
            self.new,
            self.lost,
            self.error
        );
    }
}
fn show(kind: &str, gain: u32, x: f64, old: &Trial, trial: &Trial) {
    for (mode, r) in [("listen", old), ("ask", trial)] {
        let h = r.h;
        for (t, f) in r.trace.iter().enumerate() {
            let [a, b, c, d] = f.mark.0;
            println!("{kind},{mode},{gain},{},{},{},{},{x},{},{},{t},{},{},{},{},{a},{b},{c},{d},{},{},{},{},{},{},{},{},{},{}",
                h.site,h.exposure,h.amplitude,h.age,r.initial,r.first,
                f.sample.sent.a,f.sample.sent.b,f.sample.got.a,f.sample.got.b,
                f.local.q,f.local.p,f.energy,f.flying,f.total,f.received,
                n(r.later.entry),n(r.later.complete),n(r.later.finish),r.error);
        }
    }
}

// A paired exchange is a comparison made outside the instrument.
fn exchange(gain: u32, x: f64, aw: &Trial, bw: &Trial, a: &Trial, b: &Trial) {
    if !(a.before() > 1.
        && b.before() < 1.
        && aw.later.complete.is_some()
        && bw.later.complete.is_none()
        && a.later.complete.is_none()
        && b.later.complete.is_some())
    {
        return;
    }
    let first = a.first;
    let from = first + 2 * a.h.site - 1;
    let bins = [a, b].map(|z| z.trace[from].mark.0[2]);
    let same = a.until(b);
    let blind = usize::from(first + same > from && bins[0] != 0);
    let signed = |v: &Trial| v.later.direction;
    println!(
        "{gain},{},{},{x},{},{},{},{},{first},{from},{},{same},{},{},{blind},{},{},{},{},{},{}",
        a.h.site,
        a.h.exposure,
        a.h.amplitude,
        a.h.age,
        b.h.amplitude,
        b.h.age,
        aw.until(bw),
        bins[0],
        bins[1],
        a.before(),
        b.before(),
        n(aw.later.complete),
        signed(aw),
        n(b.later.complete),
        signed(b)
    );
}

#[derive(PartialEq, Eq)]
pub enum Report {
    Counts,
    Voices,
    Exchange,
}

pub fn challenge(report: Report) {
    if report == Report::Exchange {
        println!("gain,site,exposure,dose,amp_a,age_a,amp_b,age_b,first,arrival,listen,ask,near_a,near_b,blind,energy_a,energy_b,turn_a,sign_a,turn_b,sign_b");
    } else if report == Report::Voices {
        println!("change,mode,gain,site,exposure,amplitude,age,dose,initial,first,t,sent_a,sent_b,got_a,got_b,sa,sb,ra,rb,q,p,energy,flying,total,received,entry,turn,end,error");
    } else {
        println!("site,exposure,gain,dose,cost,pairs,same0,same1,same4,same8,same16,same32,same64,earlier,later,resolved,obscured,active,remnant,below,created,lost,error");
    }
    let mut printed = [false; 2];
    for site in 1..=3 {
        for e in EXPOSURES {
            let mut all = candidates(site, e);
            for f in &mut all {
                f.invert();
            }
            for gain in GAINS {
                let mut groups: BTreeMap<_, [Vec<History>; 2]> = BTreeMap::new();
                for f in &all {
                    let kind = match f.classify(gain) {
                        Kind::Active => 0,
                        Kind::Remnant => 1,
                        Kind::Other => continue,
                    };
                    groups.entry(f.got.code(gain)).or_default()[kind].push(f.history);
                }
                let mut counts = DOSES.map(|_| Count::default());
                for [a, b] in groups.into_values() {
                    if a.is_empty() || b.is_empty() {
                        continue;
                    }
                    let run = |h: History| DOSES.map(|x| test(h, gain, x));
                    let active = a.into_iter().map(run).collect::<Vec<_>>();
                    let residual = b.into_iter().map(run).collect::<Vec<_>>();
                    for (j, c) in counts.iter_mut().enumerate() {
                        c.active += active.len();
                        c.remnant += residual.len();
                        for p in &active {
                            for q in &residual {
                                c.compare(p[0].until(&q[0]), p[j].until(&q[j]));
                                if report == Report::Exchange {
                                    exchange(gain, DOSES[j], &p[0], &q[0], &p[j], &q[j]);
                                }
                            }
                        }
                        for (label, group) in [&active, &residual].into_iter().enumerate() {
                            for trials in group {
                                let (old, t) = (&trials[0], &trials[j]);
                                assert_eq!(old.before(), t.before());
                                c.error = c.error.max(t.error);
                                let quiet = t.before() < 1.;
                                if label == 1 && quiet {
                                    c.quiet += 1;
                                }
                                let event = match (label, old.later.complete, t.later.complete) {
                                    (1, None, Some(_)) if quiet => {
                                        c.new += 1;
                                        "created"
                                    }
                                    (0, Some(_), None) => {
                                        c.lost += 1;
                                        "lost"
                                    }
                                    _ => continue,
                                };
                                if report == Report::Voices && !printed[label] {
                                    show(event, gain, DOSES[j], old, t);
                                    printed[label] = true;
                                }
                            }
                        }
                    }
                }
                for (c, x) in counts.iter().zip(DOSES) {
                    if c.pairs > 0 && report == Report::Counts {
                        c.print(site, e, gain, x)
                    }
                }
            }
        }
    }
}
