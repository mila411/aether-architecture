//! External apparatus. Sites and links never import this module.
//! The period, exposure, illumination and release times are supplied.
use super::Material;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

pub const EXPOSURE: usize = 328;
pub const SPAN: usize = 65_536;
pub const PERIOD: usize = 30;
pub const FIELD: f64 = 15. / 8.;
pub const PEAK: f64 = 3. / 128.;
pub const WINDOW: usize = 64 * PERIOD;

pub fn specimen() -> Material {
    Material {
        sites: 12,
        loss: 1. / 64.,
        left: 0.25,
        ..Default::default()
    }
}

pub fn lamp() -> [f64; PERIOD] {
    std::array::from_fn(|k| PEAK * (TAU * (k as f64 / PERIOD as f64)).sin())
}

pub fn single_lamp() -> [f64; PERIOD] {
    lamp().map(|x| x * FRAC_1_SQRT_2)
}

/// Passive, one-way optical path with an independent input at its far end.
/// Only light in flight occupies the delay. Splitting happens at arrival.
#[derive(Clone, Debug)]
pub struct Guide {
    path: Vec<f64>,
    cursor: usize,
    t: f64,
    r: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Junction {
    pub input: f64,
    pub rejected: f64,
}

impl Guide {
    pub fn new(delay: usize, transmission: f64) -> Result<Self, &'static str> {
        if !(1..=4096).contains(&delay) || !(0.0..=1.).contains(&transmission) {
            return Err("need delay 1..4096 and field transmission in [0, 1]");
        }
        Ok(Self {
            path: vec![0.; delay],
            cursor: 0,
            t: transmission,
            r: (1. - transmission * transmission).sqrt(),
        })
    }

    pub fn couple(&mut self, emitted: f64, local: f64) -> Result<Junction, &'static str> {
        if ![emitted, local].into_iter().all(|x| x.abs() <= 500.) {
            return Err("invalid guide input");
        }
        let j = self.arrival(local);
        self.launch(emitted);
        Ok(j)
    }
    fn arrival(&self, local: f64) -> Junction {
        let old = self.path[self.cursor];
        Junction {
            input: self.t * old + self.r * local,
            rejected: self.r * old - self.t * local,
        }
    }
    fn launch(&mut self, emitted: f64) {
        self.path[self.cursor] = emitted;
        self.cursor = (self.cursor + 1) % self.path.len();
    }

    pub fn energy(&self) -> f64 {
        self.path.iter().map(|x| x * x).sum()
    }
}

/// Integrals over two intervals of a reflected beam. Observational only.
/// The caller supplies zero-based offsets in a SPAN-contact record.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reading {
    pub earlier: f64,
    pub last: f64,
    pub earlier_in: f64,
    pub last_in: f64,
}

impl Reading {
    pub fn collect(&mut self, k: usize, input: f64, output: f64) {
        if (SPAN - 5 * WINDOW..SPAN - 4 * WINDOW).contains(&k) {
            self.earlier_in += input * input;
            self.earlier += output * output;
        }
        if (SPAN - WINDOW..SPAN).contains(&k) {
            self.last_in += input * input;
            self.last += output * output;
        }
    }

    pub fn fractions(&self) -> Option<[f64; 2]> {
        (self.earlier_in > 0. && self.last_in > 0.)
            .then(|| [self.earlier / self.earlier_in, self.last / self.last_in])
    }
}

/// A directed ring. Guide i ends at line i. Every rejected field is
/// available once. There is no internal monitor on any transmitted field.
#[derive(Clone, Debug)]
pub struct Ring {
    lines: Vec<super::Chain>,
    guides: Vec<Guide>,
}
impl Ring {
    pub fn close(
        lines: Vec<super::Chain>,
        delay: usize,
        transmission: f64,
    ) -> Result<Self, &'static str> {
        if !(1..=256).contains(&lines.len()) || lines.iter().any(|m| m.material().right != 0.) {
            return Err("need 1..256 lines with closed far faces");
        }
        let guides = vec![Guide::new(delay, transmission)?; lines.len()];
        Ok(Self { lines, guides })
    }
    pub fn stored(&self) -> f64 {
        self.lines.iter().map(|x| x.stock().total()).sum::<f64>()
            + self.guides.iter().map(Guide::energy).sum::<f64>()
    }

    /// Each line gets the previous line's old field after the guide delay.
    /// Write the external optical ports and return heat lost to the bath.
    pub fn step(&mut self, lamps: &[f64], escaped: &mut [f64]) -> Result<f64, &'static str> {
        let n = self.lines.len();
        if lamps.len() != n
            || escaped.len() != n
            || self
                .guides
                .iter()
                .zip(lamps)
                .any(|(g, &x)| !(x.abs() <= 500. && g.arrival(x).input.abs() <= 1000.))
        {
            return Err("need one bounded lamp and one outlet per line");
        }
        let mut cooled = 0.;
        for (i, (m, g)) in self.lines.iter_mut().zip(&self.guides).enumerate() {
            let j = g.arrival(lamps[i]);
            let out = m.step(super::Light {
                left: j.input,
                right: 0.,
            })?;
            cooled += out.cooled;
            escaped[i] = out.light.left;
        }
        // All inputs have been consumed. Advance every path synchronously,
        // including the single line coupled to itself.
        let mut field = escaped[n - 1];
        for i in 0..n {
            let g = &mut self.guides[i];
            let j = g.arrival(lamps[i]);
            g.launch(field);
            field = std::mem::replace(&mut escaped[i], j.rejected);
        }
        Ok(cooled)
    }
}
