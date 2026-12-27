//! Laboratory section through a clamped guide, taken when the striker
//! is seated. It is invalid to use this reduction while the body moves.
use crate::{
    contact::{Contact, Motion},
    instrument::{prepare, Probe, ROUND},
    lab::{run, Account, Event},
    loopback::{End, Mount},
    width, Result,
};

#[derive(Clone, Debug)]
pub struct Orbit {
    contact: Contact,
    h: f64,
    incoming: Vec<f64>,
}

#[derive(Debug, Default)]
pub struct Lap {
    pub strikes: Vec<Event>,
    pub peak: f64,
    pub incident: f64,
    pub escaping: f64,
    pub loss: f64,
    pub next: f64,
    pub slack: f64,
    pub difference: f64,
    pub end: Motion,
}

impl Lap {
    /// A repeatable idle orbit even if its energy exceeds the lift.
    pub fn locked(&self) -> bool {
        self.end == Motion::default() && self.slack > 0.0001
    }
}

impl Orbit {
    pub fn prepare(spec: Mount, n: usize, word: &str, gain: f64) -> Result<(Self, usize)> {
        if spec.length != ROUND / 2. || spec.end != End::Clamp {
            return Err("a clamped road is required");
        }
        let mut incoming = Vec::with_capacity(4 * n);
        let trial = run(spec, n, ROUND, &prepare(word, gain)?, |_, s| {
            incoming.push(-s.step.out[1])
        })?;
        if trial.body != Motion::default() {
            return Err("moving at first return");
        }
        let x = Self {
            contact: spec.law.contact()?,
            h: width(n)?,
            incoming,
        };
        if (x.energy() - trial.live()).abs() > 1e-10 {
            return Err("bad section");
        }
        Ok((x, trial.strikes.len()))
    }

    pub fn energy(&self) -> f64 {
        self.h * self.incoming.iter().map(|x| x * x).sum::<f64>()
    }
    pub fn slack(&self) -> f64 {
        let m = self.contact.material();
        self.incoming
            .iter()
            .map(|r| m.preload - 2. * m.side * r)
            .fold(f64::INFINITY, f64::min)
    }
    pub fn trace(&self) -> &[f64] {
        &self.incoming
    }

    /// Restore no state here. The restriction to a seated start is
    /// certified by the preparation or the end of the preceding lap.
    pub fn query(&self, q: Probe) -> Result<(Lap, Option<Self>)> {
        let p = q.light(0);
        p.validate((1. / self.h) as usize, ROUND)?;
        let mut after = Vec::with_capacity(self.incoming.len());
        let mut s = Motion::default();
        let m = self.contact.material();
        let mut r = Lap {
            slack: f64::INFINITY,
            ..Lap::default()
        };
        let mut b = Account::default();
        for (j, &old) in self.incoming.iter().enumerate() {
            let t = j as f64 * self.h;
            let incident = [p.at(t), old];
            let next = self.contact.advance(s, incident, self.h)?;
            s = next.after;
            b.see(self.h, incident, next);
            if let Some(hit) = next.die {
                r.strikes.push(Event {
                    time: t + hit.offset,
                    energy: hit.energy,
                });
            }
            let x = -next.out[1];
            after.push(x);
            r.slack = r.slack.min(m.preload - 2. * m.side * x);
            r.difference += self.h * (x - old).powi(2);
        }
        r.end = s;
        r.peak = b.peak;
        r.incident = b.input;
        r.escaping = b.out;
        r.loss = b.die + b.seat + b.spread + b.drag;
        r.next = b.side_out;
        if !(b.residual(m.energy(s)).abs() < 1e-9 && b.defect < 1e-9) {
            return Err("unbalanced interrogation");
        }
        let next = (s == Motion::default()).then_some(Self {
            contact: self.contact,
            h: self.h,
            incoming: after,
        });
        Ok((r, next))
    }
}
