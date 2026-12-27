//! Energy and signed momentum cross the same surface. Newtonian inertia,
//! fixed ray speed in the medium, no prescribed frequency shift.
use crate::{
    mechanics::{Body, Front, Rig, Strip},
    Result,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
}
impl Direction {
    fn sign(self) -> f64 {
        if self == Self::Right {
            1.
        } else {
            -1.
        }
    }
    fn opposite(self) -> Self {
        if self == Self::Right {
            Self::Left
        } else {
            Self::Right
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub energy: f64,
    pub c: f64,
    pub direction: Direction,
}

/// A local exchange only. Positive cost supplies energy, positive heat removes it.
#[derive(Clone, Copy, Debug)]
pub struct Exchange {
    pub after: Body,
    pub outgoing: Option<Ray>,
    pub impulse: f64,
    pub cost: f64,
    pub heat: f64,
    pub residual: f64,
    pub momentum_error: f64,
}
impl Ray {
    pub fn momentum(self) -> f64 {
        self.direction.sign() * self.energy / self.c
    }
    fn valid(self, body: Body) -> bool {
        body.valid()
            && self.energy > 0.
            && self.energy <= 1024.
            && (0.25..=256.).contains(&self.c)
            && body.v.abs() < self.c
    }
    fn exchange(self, body: Body, incoming: bool, out: Option<Ray>) -> Result<Exchange> {
        if !self.valid(body) {
            return Err("invalid ray or body");
        }
        let incident = if incoming { self.energy } else { 0. };
        let pin = if incoming { self.momentum() } else { 0. };
        let impulse = pin - out.map_or(0., Self::momentum);
        let after = body.kick(impulse);
        if !self.valid(after) || out.is_some_and(|o| !o.valid(after)) {
            return Err("outside subluminal pulse sector");
        }
        let dk = impulse * (body.v + 0.5 * impulse / body.mass);
        let cost = if incoming { 0. } else { self.energy + dk };
        let heat = if out.is_none() { incident - dk } else { 0. };
        let residual = incident + body.kinetic() + cost
            - after.kinetic()
            - out.map_or(0., |o| o.energy)
            - heat;
        let momentum_error = after.momentum() - body.momentum() - impulse;
        if !(heat >= 0. && cost >= 0. && residual.abs() < 2e-11 && momentum_error.abs() < 2e-11) {
            return Err("unbalanced ray exchange");
        }
        Ok(Exchange {
            after,
            outgoing: out,
            impulse,
            cost,
            heat,
            residual,
            momentum_error,
        })
    }
    /// The source pays for its own change in kinetic energy.
    pub fn emit(self, body: Body) -> Result<Exchange> {
        self.exchange(body, false, Some(self))
    }
    pub fn absorb(self, body: Body) -> Result<Exchange> {
        self.exchange(body, true, None)
    }
    pub fn reflect(self, body: Body) -> Result<Exchange> {
        if !self.valid(body) {
            return Err("invalid reflection");
        }
        let a = self.c + self.direction.sign() * body.v;
        // Positive root of j²/(2M) + (c + d u)j = 2E, rationalised.
        let j = 4. * self.energy / (a + (a * a + 4. * self.energy / body.mass).sqrt());
        let back = Self {
            energy: self.c * j - self.energy,
            direction: self.direction.opposite(),
            ..self
        };
        self.exchange(body, true, Some(back))
    }
    pub fn to_hammer(self, from: f64, rig: Rig) -> Result<Strip> {
        if self.direction != Direction::Right || !self.valid(rig.hammer()) {
            return Err("need right-going ray");
        }
        rig.intercept(Front { x: from, c: self.c })
    }
    pub fn to_end(self, from: f64, end: Body) -> Result<f64> {
        if self.direction != Direction::Left
            || !self.valid(end)
            || !(from > end.x && from.abs() <= 1e6)
        {
            return Err("need left-going ray and a reachable end");
        }
        Ok((from - end.x) / (self.c + end.v))
    }
}

/// A separate, finite interrogator to the left of a coasting reflector.
/// Only a single paid shot. The flight uses the reflector's *incoming*
/// velocity, while the next reading inherits its kick.
#[derive(Clone, Copy, Debug)]
pub struct Echo {
    pub lamp: Body,
    pub target: Body,
    pub returned: f64,
    pub time: f64,
    pub cost: f64,
    pub heat: f64,
    pub residual: f64,
    pub momentum_error: f64,
}
pub fn ping(lamp: Body, target: Body, c: f64, energy: f64) -> Result<Echo> {
    if lamp.x >= target.x || !target.valid() || target.v.abs() >= c {
        return Err("invalid probe geometry");
    }
    let ray = Ray {
        energy,
        c,
        direction: Direction::Right,
    };
    let send = ray.emit(lamp)?;
    let t = (target.x - lamp.x) / (c - target.v);
    let turn = ray.reflect(target.after(t))?;
    let back = turn.outgoing.ok_or("no echo")?;
    let t2 = back.to_end(turn.after.x, send.after.after(t))?;
    let catch = back.absorb(send.after.after(t + t2))?;
    let after = turn.after.after(t2);
    let residual = lamp.kinetic() + target.kinetic() + send.cost
        - catch.heat
        - catch.after.kinetic()
        - after.kinetic();
    let momentum_error =
        lamp.momentum() + target.momentum() - catch.after.momentum() - after.momentum();
    if !(residual.abs() < 2e-11 && momentum_error.abs() < 2e-11 && after.valid() && t + t2 <= 256.)
    {
        return Err("unresolved free echo");
    }
    Ok(Echo {
        lamp: catch.after,
        target: after,
        returned: back.energy,
        time: t + t2,
        cost: send.cost,
        heat: catch.heat,
        residual,
        momentum_error,
    })
}
