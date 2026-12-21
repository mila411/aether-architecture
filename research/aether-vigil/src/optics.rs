//! Propagation, passive mixing, and a single-aperture body. No routine
//! here has an event number or any indication of who supplied a field.
use crate::*;

/// A physical path has one signed field per cell, including in darkness.
#[derive(Clone, Debug, PartialEq)]
pub struct Guide(Vec<Ray>);
impl Guide {
    pub fn new(cells: usize) -> Self {
        assert!(cells > 0);
        Self(vec![DARK; cells])
    }
    pub fn exit(&self) -> Ray {
        *self.0.last().unwrap()
    }
    pub fn fields(&self) -> &[Ray] {
        &self.0
    }
    pub fn energy(&self) -> f64 {
        self.0.iter().map(|z| z.energy()).sum()
    }
    pub fn advance(&mut self, mut field: Ray) -> Ray {
        for cell in &mut self.0 {
            std::mem::swap(cell, &mut field);
        }
        field
    }
}

/// One physical mode between bodies. Each sender encounter mixes with
/// the remaining field and loses the orthogonal combination. A receiving
/// encounter drains the mode, even if there has been no sender encounter.
#[derive(Default, Clone, Copy, Debug)]
pub struct Cavity(pub Ray);
impl Cavity {
    pub fn enter(&mut self, field: Ray) -> Ray {
        let lost;
        (self.0, lost) = self.0.mix(field, 0.5);
        lost
    }
    pub fn drain(&mut self) -> Ray {
        std::mem::take(&mut self.0)
    }
}

/// The spring receives a field, turns its two motions into one another
/// and leaks one of them. No setting for the sense of circulation.
#[derive(Default, Clone, Copy, Debug)]
pub struct Spring {
    pub u: Ray,
    pub v: Ray,
}
impl Spring {
    pub fn contact(&mut self, field: Ray, link: f64) -> (Ray, Ray) {
        let (reflection, leak);
        (self.u, reflection) = self.u.mix(field, 1. / 16.);
        (self.u, self.v) = self.u.mix(self.v, link);
        (self.u, leak) = self.u.mix(DARK, 1. / 32.);
        (leak, reflection)
    }
    pub fn energy(self) -> f64 {
        self.u.energy() + self.v.energy()
    }
    /// External measurement only. For real linear components this is the
    /// signed area of the two material vectors.
    pub fn area(self) -> f64 {
        self.u.0.dot(self.v.1) - self.u.1.dot(self.v.0)
    }
}

pub const TOLL: f64 = FLOOR / 32.;

#[derive(Clone, Debug)]
pub struct Vigil {
    pub body: Witness,
    pub guide: Guide,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reaction {
    pub reference: Ray,
    pub sum: Ray,
    pub load: Ray,
    pub received: Ray,
    pub body: Output,
    pub sent: Ray,
    pub routed: Ray,
    pub unused: [Ray; 2],
}
impl Reaction {
    /// This load absorbs even sub-threshold arrivals.
    pub fn effect(self) -> bool {
        self.load.energy() >= TOLL
    }
    /// Excludes the report and tap, which were divided, and the sent field,
    /// which is still in flight. Includes both arm loads.
    pub fn absorbed(self) -> f64 {
        self.load.energy()
            + self.sum.energy()
            + self.routed.energy()
            + self.body.reflection.energy()
            + self.body.dump.energy()
            + self.unused[0].energy()
            + self.unused[1].energy()
    }
}
impl Vigil {
    pub fn new(cells: usize) -> Self {
        Self {
            body: Witness::default(),
            guide: Guide::new(cells),
        }
    }
    pub fn energy(&self) -> f64 {
        self.body.motion.energy() + self.guide.energy()
    }
    /// Always one inlet. An uncancelled field can drive further recollection.
    /// Four balanced divisions put a quarter of the *power* of a report in
    /// the return path, another quarter in the oriented loads and an eighth
    /// in the reference path. Both unused rays are paid for too.
    pub fn contact(&mut self, mouth: Ray) -> Reaction {
        let reference = self.guide.exit();
        let (sum, residual) = reference.mix(mouth, 0.5);
        let (load, received) = DARK.mix(residual, 0.5);
        let body = self.body.contact(received);
        let (a, b) = DARK.mix(body.report, 0.5);
        let (sent, routed) = DARK.mix(a, 0.5);
        let (c, u) = DARK.mix(b, 0.5);
        let (kept, v) = DARK.mix(c, 0.5);
        self.guide.advance(kept);
        Reaction {
            reference,
            sum,
            load,
            received,
            body,
            sent,
            routed,
            unused: [u, v],
        }
    }
}
