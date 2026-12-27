//! A source-free step. Light can return from a previous stroke on
//! the same strip as a new illumination. There is no end-of-job reset.
use crate::{
    end::{Body, Contact, End},
    line::{power, Line},
    rocker::Rocker,
    spacing, Result, CATCH,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bench {
    pub material: End,
    /// One-way flight from the bearing to the load.
    pub flight: f64,
    /// The separated control absorbs the incoming field at the bearing.
    pub connected: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Ledger {
    pub input: f64,
    pub escaped: f64,
    pub diverted: f64,
    /// Heat intercepted on the outward journey in the dark control.
    pub shade: f64,
    pub launches: f64,
    pub arrivals: f64,
    pub answers: f64,
    pub returns: f64,
    pub signed: f64,
    pub peak: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub book: Ledger,
    pub rotor: Rocker,
    pub load: Body,
    pub forward: f64,
    pub backward: f64,
}
impl Reading {
    pub fn live(self) -> f64 {
        self.forward + self.backward + self.rotor.stored() + self.load.stored()
    }
    pub fn residual(self) -> f64 {
        self.book.input
            - self.book.escaped
            - self.book.diverted
            - self.book.shade
            - self.load.removed()
            - self.live()
    }
    /// With the lamps off, let even a returning wave become useful.
    /// No part of an already earned stroke is available a second time.
    pub fn count(self, margin: f64) -> Option<usize> {
        if !(margin > self.book.peak && margin < CATCH / 2.) {
            return None;
        }
        let lo = (self.load.removed() - margin).max(0.);
        let hi = self.load.removed() + self.live() + margin;
        let n = (lo / CATCH).floor() as usize;
        (hi < (n + 1) as f64 * CATCH).then_some(n)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Step {
    pub arriving: f64,
    pub velocity: f64,
    pub sent: f64,
    pub answer: f64,
    pub returning: f64,
    /// Part of the arriving return that actually reaches the joint.
    pub admitted: f64,
    pub outlet: [f64; 2],
    pub work: f64,
}
pub struct Machine {
    spec: Bench,
    h: f64,
    rotor: Rocker,
    load: Body,
    to: Line<1>,
    from: Line<1>,
    book: Ledger,
}
impl Bench {
    pub fn start(self, n: usize) -> Result<Machine> {
        Ok(Machine {
            spec: self,
            h: spacing(n)?,
            rotor: Rocker::default(),
            load: self.material.at_rest()?,
            to: Line::new(n, self.flight)?,
            from: Line::new(n, self.flight)?,
            book: Ledger::default(),
        })
    }
}
impl Machine {
    pub fn step(&mut self, inc: [f64; 2]) -> Result<Step> {
        self.screen(inc, true, false)
    }

    pub(crate) fn body(&self) -> Body {
        self.load
    }
    /// External intervention for the causal controls. Blocked light
    /// heats a separate termination after the entire return flight.
    pub(crate) fn screen(&mut self, inc: [f64; 2], allow: bool, shade: bool) -> Result<Step> {
        let h = self.h;
        let [arriving] = self.to.arriving();
        let incoming = if shade { 0. } else { arriving };
        let [back] = self.from.arriving();
        let r = if self.spec.connected && allow {
            back
        } else {
            0.
        };
        let mut rotor = self.rotor;
        let split = rotor.step(inc, r, h)?;
        let mut load = self.load;
        let Contact {
            outgoing,
            velocity,
            removed,
            residual,
        } = load.accept(incoming, h)?;
        self.rotor = rotor;
        self.load = load;
        self.to.send([split.sent]);
        self.from.send([outgoing]);
        let b = &mut self.book;
        b.peak = b.peak.max(residual.abs()).max(split.residual.abs());
        b.input += h * power(inc);
        b.escaped += h * power(split.out);
        b.diverted += h * (back * back - r * r);
        if shade {
            b.shade += h * arriving * arriving;
        }
        b.signed += h * velocity;
        b.launches += h * split.sent * split.sent;
        b.arrivals += h * incoming * incoming;
        b.answers += h * outgoing * outgoing;
        b.returns += h * back * back;
        Ok(Step {
            arriving: incoming,
            velocity,
            sent: split.sent,
            answer: outgoing,
            returning: back,
            admitted: r,
            outlet: split.out,
            work: removed,
        })
    }
    pub fn read(&self) -> Result<Reading> {
        let b = self.book;
        let q = Reading {
            book: b,
            rotor: self.rotor,
            load: self.load,
            forward: self.to.energy(),
            backward: self.from.energy(),
        };
        let contact = b.arrivals - b.answers - q.load.stored() - q.load.removed();
        if !(q.residual().abs() < 2e-10
            && contact.abs() < 2e-10
            && (b.launches - b.arrivals - b.shade - q.forward).abs() < 2e-10
            && (b.answers - b.returns - q.backward).abs() < 2e-10)
        {
            return Err("lost work in a returning line");
        }
        Ok(q)
    }
}
