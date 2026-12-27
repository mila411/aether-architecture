//! Outside the experiment. Neither these records nor the lamp schedule
//! can be accessed by the mass, end or lines.
use crate::{
    contact::{Motion, Strip},
    loopback::{Mount, Sample},
    width, Result,
};

#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub at: f64,
    pub duration: f64,
    pub value: f64,
}
impl Pulse {
    pub const fn new(at: f64, duration: f64, value: f64) -> Self {
        Self {
            at,
            duration,
            value,
        }
    }
    pub fn validate(&self, n: usize, until: f64) -> Result<()> {
        let on_grid = |x: f64| (x * n as f64).fract() == 0.;
        if self.at >= 0.
            && self.duration > 0.
            && self.at + self.duration <= until
            && on_grid(self.at)
            && on_grid(self.duration)
            && self.value.abs() <= 8.
        {
            Ok(())
        } else {
            Err("unresolved drive")
        }
    }
    pub fn at(self, t: f64) -> f64 {
        if (self.at..self.at + self.duration).contains(&t) {
            self.value
        } else {
            0.
        }
    }
}

#[derive(Default, Debug)]
pub struct Account {
    pub input: f64,
    pub out: f64,
    pub far: f64,
    pub screen: f64,
    pub die: f64,
    pub seat: f64,
    pub drag: f64,
    pub spread: f64,
    pub peak: f64,
    pub defect: f64,
    pub side_out: f64,
    pub side_in: f64,
}

impl Account {
    pub fn see(&mut self, h: f64, a: [f64; 2], s: Strip) {
        self.input += h * a[0] * a[0];
        self.side_in += h * a[1] * a[1];
        self.out += h * s.out[0] * s.out[0];
        self.side_out += h * s.out[1] * s.out[1];
        self.seat += s.seat.map_or(0., |x| x.energy);
        self.die += s.die.map_or(0., |x| x.energy);
        self.drag += s.drag;
        self.peak = self.peak.max(s.peak);
        self.spread += s.spread[0] + s.spread[1];
        self.defect += s.defect.abs();
    }
    pub fn residual(&self, body: f64) -> f64 {
        self.input + self.side_in
            - self.out
            - self.side_out
            - self.seat
            - self.die
            - self.drag
            - self.spread
            - body
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub time: f64,
    pub energy: f64,
}
#[derive(Default, Debug)]
pub struct Trial {
    /// Stored at launch, outside the incoming power integral.
    pub initial: f64,
    pub book: Account,
    pub strikes: Vec<Event>,
    pub seats: Vec<Event>,
    pub body: Motion,
    pub stored: f64,
    pub flight: [f64; 2],
    pub before_return: Option<(Motion, f64)>,
    pub first_return: Option<f64>,
}

impl Trial {
    pub fn live(&self) -> f64 {
        self.stored + self.flight[0] + self.flight[1]
    }
    pub fn residual(&self) -> f64 {
        let b = &self.book;
        self.initial + b.input
            - b.out
            - b.far
            - b.screen
            - b.seat
            - b.die
            - b.drag
            - b.spread
            - self.live()
    }
    pub fn bounded(&self, law: crate::contact::Material) -> bool {
        self.live() + self.book.defect + self.residual().abs() + 1e-10 < law.lift()
    }
    pub fn record(&mut self, t: f64, h: f64, inc: [f64; 2], s: Strip) {
        self.book.see(h, inc, s);
        if let Some(d) = s.die {
            self.strikes.push(Event {
                time: t + d.offset,
                energy: d.energy,
            });
        }
        if let Some(d) = s.seat {
            self.seats.push(Event {
                time: t + d.offset,
                energy: d.energy,
            });
        }
    }
}

pub fn run(
    spec: Mount,
    n: usize,
    until: f64,
    drive: &[Pulse],
    save: impl FnMut(f64, Sample),
) -> Result<Trial> {
    screened(spec, n, until, drive, |_| true, save)
}
pub fn screened(
    spec: Mount,
    n: usize,
    until: f64,
    drive: &[Pulse],
    pass: impl Fn(f64) -> bool,
    save: impl FnMut(f64, Sample),
) -> Result<Trial> {
    prepared(spec, n, Motion::default(), until, drive, pass, save)
}

pub fn prepared(
    spec: Mount,
    n: usize,
    start: Motion,
    until: f64,
    drive: &[Pulse],
    pass: impl Fn(f64) -> bool,
    mut save: impl FnMut(f64, Sample),
) -> Result<Trial> {
    let h = width(n)?;
    if !((h..=128.).contains(&until) && (until / h).fract() == 0. && drive.len() <= 16) {
        return Err("invalid observation cut");
    }
    for lamp in drive {
        lamp.validate(n, until)?;
    }
    let mut machine = spec.start(n, start)?;
    let mut r = Trial {
        initial: spec.law.energy(start),
        ..Trial::default()
    };
    let first = drive.iter().map(|p| p.at).min_by(f64::total_cmp);
    for j in 0..(until / h) as usize {
        let t = h * j as f64;
        let a = drive.iter().map(|x| x.at(t)).sum();
        if let Some(start) = first {
            if t == start + 2. * spec.length {
                r.before_return = Some((machine.motion(), machine.energy_in_flight().iter().sum()));
            }
        }
        let s = machine.screen(a, pass(t))?;
        r.book.screen += s.screen;
        if s.incident[1] != 0. {
            r.first_return.get_or_insert(t);
        }
        r.record(t, h, s.incident, s.step);
        r.book.far += s.far_heat;
        save(t, s);
    }
    r.body = machine.motion();
    r.stored = spec.law.energy(r.body);
    r.flight = machine.energy_in_flight();
    if !(r.residual().abs() < 1e-9
        && r.book.defect < 1e-9
        && (r.initial + r.book.residual(r.stored)).abs() < 1e-9)
    {
        return Err("lost energy in the side road");
    }
    Ok(r)
}
