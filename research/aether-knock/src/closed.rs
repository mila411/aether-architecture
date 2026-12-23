//! Close the loop with one more instance of the contact law.
//! There is no port in the dynamics. The bench can watch the initial site.
use crate::medium::{Contact, Law, Light, Line, Rotor};
use crate::record::Sample;

#[derive(Clone, Debug)]
pub struct Ring {
    rest: Line,
    origin: Rotor,
    from: Light,
    to: Light,
}
impl Ring {
    pub fn new(n: usize, law: Law, origin: Rotor) -> Self {
        Self {
            rest: Line::new(n, law),
            origin,
            from: Light::DARK,
            to: Light::DARK,
        }
    }
    pub fn origin(&self) -> Rotor {
        self.origin
    }
    pub fn rest(&self) -> &[Rotor] {
        self.rest.motion()
    }
    pub fn flying(&self) -> f64 {
        self.rest.flying() + self.from.energy() + self.to.energy()
    }
    pub fn energy(&self) -> f64 {
        self.rest.law().energy(self.origin) + self.rest.bound() + self.flying()
    }
    /// Replace local motion only. No flying light is modified.
    pub fn replace(&mut self, site: usize, rotor: Rotor) -> f64 {
        if site == 0 {
            let prev = std::mem::replace(&mut self.origin, rotor);
            self.rest.law().energy(rotor) - self.rest.law().energy(prev)
        } else {
            self.rest.replace(site, rotor)
        }
    }

    /// External interventions for the closed-loop controls.
    pub fn discard_offer(&mut self) -> f64 {
        std::mem::take(&mut self.from).energy()
    }
    pub fn forget_origin(&mut self) -> f64 {
        self.rest.law().energy(std::mem::take(&mut self.origin))
    }
    pub fn take_departure(&mut self, site: usize) -> f64 {
        self.rest.collect_pair(site)
    }
    pub fn remove(&mut self, site: usize) -> f64 {
        -self.rest.replace(site, Rotor::default())
    }
    pub fn step(&mut self, cut: bool, mut see: impl FnMut(usize, Contact)) -> (Sample, f64) {
        let c = self.rest.law().meet(self.origin, self.to);
        see(0, c);
        self.origin = c.after;
        self.to = self.rest.observe(self.from, false, see).flip();
        self.from = c.out;
        let lost = if cut {
            0.5 * std::mem::take(&mut self.from.b).powi(2)
        } else {
            0.
        };
        // Record the outgoing wave *before* a possible external collector.
        (
            Sample {
                sent: c.out,
                got: c.rays,
            },
            lost,
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Episode {
    pub entry: Option<usize>,
    pub complete: Option<usize>,
    pub finish: Option<usize>,
    pub direction: i32,
    pub longest: f64,
    cumulative: f64,
}
impl Episode {
    pub fn see(&mut self, law: Law, t: usize, c: Contact) {
        if self.finish.is_some() {
            return;
        }
        if law.energy(c.after) > law.stiffness {
            self.entry.get_or_insert(t);
            self.cumulative += c.turns();
            self.longest = self.longest.max(self.cumulative.abs());
            if self.cumulative.abs() >= 1. && self.complete.is_none() {
                self.complete = Some(t);
                self.direction = if self.cumulative > 0. { 1 } else { -1 };
            }
        } else if self.complete.is_some() {
            self.finish = Some(t);
        } else {
            self.entry = None;
            self.cumulative = 0.;
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Status {
    pub first_paid: Option<usize>,
    pub first_above: Option<usize>,
    pub first_return: Option<usize>,
    pub first_end: Option<usize>,
    pub other: Option<usize>,
    pub ties: usize,
    pub other_count: usize,
    pub other_ended: usize,
    pub other_heard: Option<usize>,
    pub coded: Option<usize>,
    pub origin: Episode,
    pub witness: Episode,
    pub removed: f64,
    pub dump: f64,
    pub error: f64,
    pub residual: f64,
    pub start: f64,
    pub end: f64,
    pub flight: f64,
}

pub fn observe(
    n: usize,
    law: Law,
    seed: Rotor,
    cut: bool,
    slots: usize,
    mut log: impl FnMut(usize, &Ring, Sample, Option<Sample>),
) -> Status {
    let mut ring = Ring::new(n, law, seed);
    let mut s = Status {
        start: ring.energy(),
        ..Status::default()
    };
    let mut absent: Option<Ring> = None;
    let mut episodes = vec![Episode::default(); n];
    for t in 0..slots {
        let (optical, lost) = ring.step(cut, |i, c| {
            episodes[i].see(law, t, c);
            if i == 0 {
                if law.energy(c.after) <= law.stiffness {
                    s.first_end.get_or_insert(t);
                }
                return;
            }
            if c.deposit() > 0. {
                s.first_paid.get_or_insert(t);
            }
            if law.energy(c.after) > law.stiffness {
                s.first_above.get_or_insert(t);
            }
            if episodes[i].complete == Some(t) {
                if s.other.is_none() {
                    s.other = Some(i);
                }
                if episodes[s.other.unwrap()].complete == Some(t) {
                    s.ties += 1;
                }
            }
        });
        s.dump += lost;
        s.error = s.error.max((ring.energy() + s.dump - s.start).abs());
        if optical.got != Light::DARK {
            s.first_return.get_or_insert(t);
        }
        let alternative = if let Some(copy) = &mut absent {
            let (missing, sink) = copy.step(cut, |_, _| {});
            assert_eq!(sink, 0.);
            s.residual = s.residual.max((s.start - copy.energy() - s.removed).abs());
            if optical.got != missing.got {
                s.other_heard.get_or_insert(t);
            }
            let bins = |got| {
                Sample {
                    sent: Light::DARK,
                    got,
                }
                .read(4096)
            };
            if bins(optical.got) != bins(missing.got) {
                s.coded.get_or_insert(t);
            }
            Some(missing)
        } else {
            None
        };
        log(t, &ring, optical, alternative);
        if let Some(i) = s.other {
            if absent.is_none() {
                assert!(!cut);
                let mut copy = ring.clone();
                s.removed = copy.remove(i);
                s.residual = (s.start - copy.energy() - s.removed).abs();
                absent = Some(copy);
            }
        }
    }
    s.origin = episodes[0];
    if let Some(i) = s.other {
        s.witness = episodes[i];
    }
    s.other_count = episodes[1..]
        .iter()
        .filter(|e| e.complete.is_some())
        .count();
    s.other_ended = episodes[1..].iter().filter(|e| e.finish.is_some()).count();
    s.end = ring.energy();
    s.flight = ring.flying();
    s
}
