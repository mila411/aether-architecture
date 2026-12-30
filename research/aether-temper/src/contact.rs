//! Each head is a pair of equal moving masses. A spring, a viscous
//! bond and a creeping contact act on their relative coordinate.
//! Time, displacement and heat are measured in chamber units.
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub mass: f64, // reduced mass
    pub spring: f64,
    pub drag: f64,
    pub shear: f64,
    pub limit: f64, // cold yield force
    pub rate: f64,  // inverse relaxation time
    pub faster: f64,
    pub weaker: f64,
    pub capacity: f64,
    pub backing: f64,
    pub conductance: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            mass: 1.,
            spring: 1.,
            drag: 0.5,
            shear: 4.,
            limit: 16.,
            rate: 0.5,
            faster: 15.,
            weaker: 3.,
            capacity: 8.,
            backing: 64.,
            conductance: 1.,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Head {
    pub y: f64,
    pub v: f64,
    pub e: f64,
    /// Thermal energies. They remain inside this head.
    pub skin: f64,
    pub body: f64,
}
impl Head {
    pub fn offset(self) -> f64 {
        self.y - self.e
    }
    pub fn mechanical(self, m: Material) -> f64 {
        0.5 * (m.mass * self.v * self.v + m.spring * self.y * self.y + m.shear * self.e * self.e)
    }
    pub fn heat(self) -> f64 {
        self.skin + self.body
    }
    pub(crate) fn finite(self) -> bool {
        [self.y, self.v, self.e, self.skin, self.body]
            .iter()
            .all(|a| a.is_finite())
            && self.skin >= 0.
            && self.body >= 0.
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Exchange {
    pub force: f64,
    pub limit: f64,
    pub rate: f64,
    /// Signed inelastic displacements. Only the second reaches the cap.
    pub creep: f64,
    pub slide: f64,
    pub flow_heat: f64,
    pub dry_heat: f64,
    pub drag_heat: f64,
    pub conduction: f64,
    pub work: f64,
    pub loss: f64,
}

impl Material {
    pub fn validate(self) -> Result<()> {
        if [self.mass, self.shear, self.limit]
            .into_iter()
            .all(|x| (1e-9..=1e9).contains(&x))
            && [self.capacity, self.backing]
                .into_iter()
                .all(|x| (1e-18..=1e9).contains(&x))
            && [
                self.spring,
                self.drag,
                self.rate,
                self.faster,
                self.weaker,
                self.conductance,
            ]
            .into_iter()
            .all(|x| (0.0..=1e9).contains(&x))
        {
            Ok(())
        } else {
            Err("invalid material")
        }
    }
    /// Evaluate both resistances at the old skin temperature. The
    /// stiffness is constant, so no unbooked change of spring energy.
    pub fn law(self, b: Head) -> (f64, f64) {
        let t = b.skin / (self.capacity + b.skin);
        (
            self.rate * (1. + self.faster * t),
            self.limit / (1. + self.weaker * t),
        )
    }
    /// Solve m(v'-v)=h(drive-port*v'-drag*v'-spring*(y+h*v'/2)-F).
    /// The loading line supplies both drive and port resistance.
    pub(crate) fn solve(
        self,
        old: Head,
        h: f64,
        drive: f64,
        port: f64,
    ) -> Result<(Head, Exchange)> {
        let (rate, limit) = self.law(old);
        let k = self.shear / (1. + h * rate);
        let mass = self.mass + h * (port + self.drag + 0.5 * h * self.spring);
        let push = self.mass * old.v + h * (drive - self.spring * old.y);
        let free = (push - h * k * old.e) / (mass + h * h * k);
        let trial = k * (old.e + h * free);
        let (v, e, slide) = if trial.abs() <= limit {
            (free, (old.e + h * free) / (1. + h * rate), 0.)
        } else {
            let cap = limit.copysign(trial);
            let v = (push - h * cap) / mass;
            let e = cap / self.shear;
            (v, e, old.e + h * v - (1. + h * rate) * e)
        };
        self.finish(old, h, (v, e, slide), h * (drive - port * v) * v)
    }
    fn finish(
        self,
        old: Head,
        h: f64,
        solution: (f64, f64, f64),
        work: f64,
    ) -> Result<(Head, Exchange)> {
        let (v, e, slide) = solution;
        let (rate, limit) = self.law(old);
        let force = self.shear * e;
        let creep = h * rate * e;
        let flow_heat = force * creep;
        let dry_heat = limit * slide.abs();
        let drag_heat = h * self.drag * v * v;
        let skin = old.skin + flow_heat + dry_heat;
        let body = old.body + drag_heat;
        // Implicit conduction between finite reservoirs. It cannot
        // invert their temperature order, even for a large conductance.
        let g = h * self.conductance;
        let conduction = g * (skin / self.capacity - body / self.backing)
            / (1. + g * (self.capacity.recip() + self.backing.recip()));
        let new = Head {
            y: old.y + h * v,
            v,
            e,
            skin: skin - conduction,
            body: body + conduction,
        };
        let loss = 0.5 * (self.mass * (v - old.v).powi(2) + self.shear * (e - old.e).powi(2));
        let paid = Exchange {
            force,
            limit,
            rate,
            creep,
            slide,
            flow_heat,
            dry_heat,
            drag_heat,
            conduction,
            work,
            loss,
        };
        if !new.finite() || !loss.is_finite() || !work.is_finite() || force * slide < 0. {
            return Err("invalid contact update");
        }
        Ok((new, paid))
    }
    /// Bench coupons impose the signed increment of shear displacement.
    /// They test the material alone, without a moving mass or a return spring.
    pub fn coupon(self, old: Head, h: f64, travel: f64) -> Result<(Head, Exchange)> {
        self.validate()?;
        if !old.finite()
            || old.v != 0.
            || self.drag != 0.
            || self.spring != 0.
            || !(1e-12..=1.).contains(&h)
            || !travel.is_finite()
        {
            return Err("coupon needs an isolated pad and a positive step");
        }
        let (rate, limit) = self.law(old);
        let trial = (old.e + travel) / (1. + h * rate);
        let cap = limit / self.shear;
        let e = trial.clamp(-cap, cap);
        let slide = if e == trial {
            0.
        } else {
            old.e + travel - (1. + h * rate) * e
        };
        let (mut next, cost) = self.finish(old, h, (0., e, slide), self.shear * e * travel)?;
        next.y += travel;
        if !next.finite() {
            return Err("invalid coupon");
        }
        Ok((next, cost))
    }
}
