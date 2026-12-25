//! Two illuminated loads linked by a return ray. All lengths and
//! couplings are fixed material properties. No event is timed or
//! detected by either load. Travel is the integral of delivered power.

use crate::{
    source::{first, motion, second, valid_age},
    Result,
};

#[derive(Debug, Copy, Clone)]
pub struct Crossing {
    coupling: f64,
    length: f64,
    overlap: f64,
    share: f64,
}

#[derive(Debug, Copy, Clone)]
pub struct Instant {
    pub a: f64,
    pub b: f64,
    pub stored_motion: f64,
    pub through: f64,
    pub reflected: f64,
    pub arrived: f64,
    pub drive_a: f64,
    pub drive_b: [f64; 2],
    pub other: [f64; 2],
}
pub(crate) fn mix(b: f64, r: f64, share: f64, overlap: f64) -> ([f64; 2], [f64; 2]) {
    let x = r * overlap;
    let y = r * (1. - overlap * overlap).sqrt();
    let u = share.sqrt();
    let v = (1. - share).sqrt();
    ([u * b + v * x, v * y], [v * b - u * x, -u * y])
}
pub fn power(p: [f64; 2]) -> f64 {
    p[0] * p[0] + p[1] * p[1]
}
#[derive(Debug, Default, Copy, Clone)]
pub struct Balance {
    pub remaining: f64,
    pub through: f64,
    pub held: f64,
    pub travelling: f64,
    pub a: f64,
    pub b: f64,
    pub other: f64,
}
impl Balance {
    pub fn total(self) -> f64 {
        self.remaining + self.through + self.held + self.travelling + self.a + self.b + self.other
    }
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Load {
    First,
    Second,
}
impl Balance {
    pub fn travel(self, load: Load) -> f64 {
        match load {
            Load::First => self.a,
            Load::Second => self.b,
        }
    }
}
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Passage {
    Reached(f64),
    Short,
    /// A numerical coincidence with the requested distance. At exact
    /// equality a positive infinite tail precludes finite passage.
    Boundary,
}
impl Crossing {
    pub fn new(coupling: f64, length: f64, overlap: f64, share: f64) -> Result<Self> {
        if !(0.0..=1.).contains(&coupling)
            || !(0.0..=64.).contains(&length)
            || !(-1.0..=1.).contains(&overlap)
            || !(0.0..=1.).contains(&share)
        {
            return Err("invalid coupling, path length, polarization or share");
        }
        Ok(Self {
            coupling,
            length,
            overlap,
            share,
        })
    }
    pub fn standard() -> Self {
        Self {
            coupling: 0.5,
            length: 3.,
            overlap: 0.8,
            share: 0.5,
        }
    }
    pub fn initial_energy() -> f64 {
        first().stored() + second().stored()
    }

    /// Sample the left-going reaction at a point along its guide.
    /// Before the front reaches the point the guide is empty there.
    pub fn on_path(self, t: f64, distance: f64) -> Result<f64> {
        valid_age(t)?;
        if !(0.0..=self.length).contains(&distance) {
            return Err("outside the return guide");
        }
        Ok(-self.coupling * motion().advanced((t - distance).max(0.)).amplitude())
    }
    pub fn at(self, t: f64) -> Result<Instant> {
        let r = self.on_path(t, self.length)?;
        let a = first().advanced(t).amplitude();
        let b = second().advanced(t).amplitude();
        let h = motion().advanced(t).amplitude();
        let k = self.coupling;
        let (drive_b, other) = mix(b, r, self.share, self.overlap);
        Ok(Instant {
            a,
            b,
            stored_motion: h,
            through: a - k * h,
            reflected: -k * h,
            arrived: r,
            drive_a: (2. * k * (1. - k)).sqrt() * h,
            drive_b,
            other,
        })
    }
    fn integrate(self, end: Option<f64>) -> Balance {
        let (a, b, h) = (first(), second(), motion());
        let k = self.coupling;
        let s = self.share;
        let aa = a.pair(a, end);
        let bb = b.pair(b, end);
        let hh = h.pair(h, end);
        let ah = a.pair(h, end);
        let retarded = end.map(|t| (t - self.length).max(0.));
        let arrived = h.pair(h, retarded);
        let mixed = b.advanced(self.length).pair(h, retarded);
        let cross = 2. * (s * (1. - s)).sqrt() * k * self.overlap * mixed;
        let (held, remaining) = end.map_or((0., 0.), |t| {
            (
                k * h.advanced(t).amplitude().powi(2),
                a.advanced(t).stored() + b.advanced(t).stored(),
            )
        });
        Balance {
            remaining,
            held,
            through: aa - 2. * k * ah + k * k * hh,
            travelling: k * k * (hh - arrived),
            a: 2. * k * (1. - k) * hh,
            b: s * bb + (1. - s) * k * k * arrived - cross,
            other: (1. - s) * bb + s * k * k * arrived + cross,
        }
    }
    pub fn balance(self, t: f64) -> Result<Balance> {
        valid_age(t)?;
        Ok(self.integrate(Some(t)))
    }
    pub fn lifetime(self) -> Balance {
        self.integrate(None)
    }

    /// A laboratory audit, never called by the constitutive law.
    pub fn passage(self, load: Load, distance: f64) -> Result<Passage> {
        if !distance.is_finite() || distance <= 0. {
            return Err("need positive travel");
        }
        let more = self.lifetime().travel(load) - distance;
        if more.abs() < 1e-11 {
            return Ok(Passage::Boundary);
        }
        if more < 0. {
            return Ok(Passage::Short);
        }
        let (mut low, mut high) = (0., 192.);
        if self.balance(high)?.travel(load) < distance {
            return Err("passage unresolved");
        }
        for _ in 0..58 {
            let at = (low + high) * 0.5;
            if self.balance(at)?.travel(load) < distance {
                low = at
            } else {
                high = at
            }
        }
        Ok(Passage::Reached(high))
    }
}
