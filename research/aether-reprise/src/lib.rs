#![forbid(unsafe_code)]
//! Reprise. A recipient moves on one spring. The same contact law can
//! put motion into a seated observer. No outcome register or timer.
mod arm;
mod bob;
use aether_harp::{Lamp, Reading, Result};
use aether_witness::{split::Wheels, Load, Motion, Rub, Shape};
use arm::{Arm, Edge};
pub use bob::{Exchange, Material};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    Coupled,
    /// Laboratory control. The original fixed stop absorbs the strike.
    Absorber,
    /// The receiver can move but the seat is disconnected.
    Open,
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Strike { speed: f64, received: f64 },
    Seat,
    Return { speed: f64, delivered: f64 },
    Miss { speed: f64 },
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Loss {
    pub seat: f64,
    pub rub: f64,
    pub drag: f64,
    pub impact: f64,
    pub impulse_error: f64,
}
impl Loss {
    pub fn total(self) -> f64 {
        self.seat + self.rub + self.drag + self.impact
    }
    fn contact(&mut self, e: Exchange) {
        self.impact += e.heat;
        self.impulse_error = self.impulse_error.max(e.residual)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Apparatus {
    wheels: Wheels,
    arm: Arm,
    pads: Rub,
    material: Material,
    bob: Motion,
    port: Port,
}
impl Apparatus {
    pub fn new(initial: Lamp, material: Material, port: Port) -> Result<Self> {
        material.validate()?;
        Ok(Self {
            wheels: Wheels::launch(initial),
            arm: Arm::seated(),
            pads: Rub::new(1.)?,
            material,
            bob: Motion::default(),
            port,
        })
    }
    pub fn recipient(&self) -> Motion {
        self.bob
    }
    pub fn recipient_energy(&self) -> f64 {
        self.material.energy(self.bob)
    }
    pub fn held(&self) -> bool {
        self.bob.x != 0. && self.material.rests(self.bob)
    }
    pub fn pointer(&self) -> Motion {
        self.arm.motion()
    }
    pub fn guide(&self) -> &'static str {
        self.arm.guide()
    }
    pub fn axial(&self) -> f64 {
        self.wheels.axial
    }
    pub fn local(&self) -> [f64; 8] {
        let p = self.pointer();
        let [a, b] = self.pads.hands.map(|u| u.motion);
        [
            self.wheels.reference,
            self.wheels.moving,
            p.x,
            p.v,
            a.x,
            a.v,
            b.x,
            b.v,
        ]
    }
    pub fn quiet(&self) -> bool {
        self.arm.ready()
            && self.wheels.reference == 0.
            && self.wheels.moving == 0.
            && self.pads.quiet()
    }
    pub fn energy(&self) -> f64 {
        self.wheels.energy()
            + self.pads.energy()
            + self.pointer().energy(1., Shape::calibrated().stiffness)
            + self.recipient_energy()
    }
    pub fn absorb(&mut self, light: &Reading, n: usize) -> Result<f64> {
        if n == 0 {
            return Err("empty mesh");
        }
        self.wheels.receive(light, n)
    }
    /// Lab intervention on copies only. Preserve both bodies' energies
    /// in total and leave all local observer coordinates where they were.
    pub fn swap_recipients(&mut self, other: &mut Self) -> Result<()> {
        if self.material != other.material {
            return Err("different material");
        }
        std::mem::swap(&mut self.bob, &mut other.bob);
        Ok(())
    }
    pub fn reflect_recipient(&mut self) {
        self.bob.x = -self.bob.x;
        self.bob.v = -self.bob.v
    }
    pub fn uncouple_seat(&mut self) {
        self.port = Port::Open
    }

    /// Time within one mechanical step is supplied only to an outgoing
    /// diagnostic. The mechanism has no clock and cannot read the log.
    pub fn advance(
        &mut self,
        h: f64,
        sample_end: bool,
        mut note: impl FnMut(f64, Event),
    ) -> Result<Loss> {
        if !(h > 0. && h <= 0.125) {
            return Err("mechanical step outside (0,1/8]");
        }
        let before = self.arm.uses_pads();
        let mut s = [self.wheels.reference, self.wheels.moving];
        let mut loss = Loss::default();
        let mut left = h;
        for _ in 0..12 {
            if left <= 0. {
                break;
            }
            let boundary = self.arm.edge().filter(|&(dt, _)| dt <= left);
            let limit = boundary.map_or(left, |e| e.0);
            if limit <= 0. {
                return Err("ambiguous guide edge");
            }
            let seg = self.material.segment(&mut self.bob, limit)?;
            let dt = seg.time;
            loss.drag += seg.heat;
            loss.seat += self.arm.coast(&mut s, dt)?;
            left -= dt;
            if let Some((_, edge)) = boundary.filter(|_| dt == limit) {
                if seg.crossing {
                    return Err("simultaneous contacts require a joint law");
                }
                match edge {
                    Edge::Seat => {
                        loss.seat += self.pointer().energy(1., Shape::calibrated().stiffness);
                        self.arm = Arm::seated();
                        note(h - left, Event::Seat);
                    }
                    Edge::Strike(mut p) => {
                        let speed = p.v;
                        let mut received = 0.;
                        if self.port == Port::Absorber {
                            loss.impact += 0.5 * p.v * p.v;
                            p.v = 0.;
                        } else if self.bob == Motion::default() {
                            let e = self.material.exchange(p.v, self.bob.v);
                            self.bob.v = e.bob;
                            p.v = e.arm;
                            loss.contact(e);
                            received = self.recipient_energy();
                        }
                        // A moving or displaced target leaves the fork empty.
                        self.arm = Arm::Guide(p);
                        note(h - left, Event::Strike { speed, received });
                    }
                }
            }
            if seg.crossing {
                let speed = self.bob.v;
                if self.port == Port::Coupled && self.arm.ready() {
                    let e = self.material.exchange(0., speed);
                    self.bob.v = e.bob;
                    loss.contact(e);
                    self.arm = Arm::Guide(Motion { x: 0., v: e.arm });
                    note(
                        h - left,
                        Event::Return {
                            speed,
                            delivered: 0.5 * e.arm * e.arm,
                        },
                    )
                } else {
                    note(h - left, Event::Miss { speed })
                }
            }
        }
        if left > 0. {
            return Err("too many contacts in one step");
        }
        if sample_end && self.arm.uses_pads() || !sample_end && before {
            loss.rub = self.pads.advance(&mut s, h)?.heat
        } else if !self.pads.quiet() {
            let mut coast = Rub::new(0.)?;
            coast.hands = self.pads.hands;
            loss.rub = coast.advance(&mut s, h)?.heat;
            self.pads.hands = coast.hands;
        }
        if !s.iter().all(|x| x.is_finite() && *x >= 0.)
            || !loss.total().is_finite()
            || loss.total() < 0.
        {
            return Err("invalid payment");
        }
        [self.wheels.reference, self.wheels.moving] = s;
        Ok(loss)
    }
}
