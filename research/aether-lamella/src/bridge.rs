//! A differential termination on two balanced lines. The third,
//! identical station has a free common return. All three arms charge
//! both directions of propagation, including the calibration wave.
use super::{Result, MARK};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load {
    /// Reduced mass. Each member of the pair has twice this mass.
    pub mass: f64,
    pub spring: f64,
    pub damping: f64,
    pub pad: f64,
    /// Force in original units.
    pub limit: f64,
}
impl Default for Load {
    fn default() -> Self {
        Self {
            mass: 1. / 1024.,
            spring: 0.,
            damping: 0.03125,
            pad: 0.125,
            limit: MARK / 4096.,
        }
    }
}
impl Load {
    pub(crate) fn valid(self) -> bool {
        (1. / 1048576. ..=64.).contains(&self.mass)
            && (0. ..=16384.).contains(&self.spring)
            && (0. ..=256.).contains(&self.damping)
            && (1. / 65536. ..=16384.).contains(&self.pad)
            && (1e-14..=0.01).contains(&self.limit)
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Receiver {
    pub y: f64,
    pub v: f64,
    pub elastic: f64,
}
impl Receiver {
    pub fn permanent(self) -> f64 {
        self.y - self.elastic
    }
    pub fn energy(self, m: Load) -> f64 {
        0.5 * (m.mass * self.v * self.v
            + m.spring * self.y * self.y
            + m.pad * self.elastic * self.elastic)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Echo {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub work: f64,
    pub viscous: f64,
    pub slip: f64,
    pub heat: f64,
    pub loss: f64,
    pub residual: f64,
}

/// Each side sends (+a, -a) into the terminal. The two common components
/// reflect freely. Their difference alone accelerates the receiving pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bridge {
    pub z: f64,
    /// Lengths in 1/64 of a time unit.
    pub length: [usize; 3],
    pub load: Load,
    /// Laboratory control. A locked pair returns every component.
    pub locked: bool,
}
impl Default for Bridge {
    fn default() -> Self {
        Self {
            z: 0.25,
            length: [4; 3],
            load: Load::default(),
            locked: false,
        }
    }
}
impl Bridge {
    pub fn bare() -> Self {
        Self {
            z: 0.,
            ..Self::default()
        }
    }
    pub fn lock(mut self) -> Self {
        self.locked = true;
        self
    }
    pub(crate) fn valid(self) -> bool {
        self.length.iter().all(|l| (1..=256).contains(l))
            && self.load.valid()
            && (0. ..=256.).contains(&self.z)
    }
    pub(crate) fn step(&self, h: f64, s: &mut Receiver, a: [f64; 3]) -> Result<Echo> {
        let [x, y, c] = a;
        let mut e = Echo {
            from: a,
            to: [y, x, c],
            ..Echo::default()
        };
        if self.locked || self.z == 0. {
            return Ok(e);
        }
        let m = self.load;
        let old = *s;
        let inertia = m.mass + h * (self.z + m.damping + 0.5 * h * m.spring);
        let push = m.mass * old.v + h * (2. * self.z * (x - y) - m.spring * old.y);
        let free = (push - h * m.pad * old.elastic) / (inertia + h * h * m.pad);
        let f = m.pad * (old.elastic + h * free);
        if f.abs() <= m.limit {
            s.v = free;
            s.elastic = old.elastic + h * free;
        } else {
            let value = m.limit.copysign(f);
            s.v = (push - h * value) / inertia;
            s.elastic = value / m.pad;
            e.slip = old.elastic + h * s.v - s.elastic;
            e.heat = m.limit * e.slip.abs();
            if value * e.slip < -1e-26 {
                return Err("receiver yield");
            }
        }
        s.y = old.y + h * s.v;
        e.to = [y + 0.5 * s.v, x - 0.5 * s.v, c];
        e.work = h * self.z * (2. * (x - y) - s.v) * s.v;
        e.viscous = h * m.damping * s.v * s.v;
        e.loss = 0.5 * (m.mass * (s.v - old.v).powi(2) + m.pad * (s.elastic - old.elastic).powi(2));
        e.residual = s.energy(m) - old.energy(m) + e.heat + e.viscous + e.loss - e.work;
        let flux =
            2. * h * self.z * ((x - e.to[0]) * (x + e.to[0]) + (y - e.to[1]) * (y + e.to[1]));
        if !(e.residual.abs() < 1e-18 && (flux - e.work).abs() < 1e-18) {
            return Err("bridge balance");
        }
        Ok(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rigid_return_of_the_difference_and_free_return_of_the_mean() {
        let b = Bridge::default();
        let mut s = Receiver::default();
        let a = [0.25 * MARK; 3];
        assert_eq!(b.step(1. / 256., &mut s, a).unwrap().to, a);
        let p = [MARK, -2. * MARK, 0.];
        assert_eq!(
            b.lock().step(1. / 256., &mut s, p).unwrap().to,
            [-2. * MARK, MARK, 0.]
        );
        assert_eq!(s, Receiver::default());
        let x = b.step(1. / 256., &mut s, p).unwrap();
        assert!(x.work > 0. && x.heat > 0. && s.permanent() > 0.);
    }
}
