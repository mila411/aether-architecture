#![forbid(unsafe_code)]
//! A line of identical sites. Only velocity, strain and heat evolve.
//! Every link couples its two neighbours. No site has a prescribed tone.
//! Frequencies and contact numbers appear only in external experiments.

pub mod apparatus;
mod cascade;
mod pair;
pub use cascade::{Cascade, Flow};
pub use pair::Pair;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    LeftFirst,
    RightFirst,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub sites: usize,
    /// Tangent of the cold half-angle of velocity/strain exchange.
    pub link: f64,
    pub softening: f64,
    pub loss: f64,
    pub cooling: f64,
    /// Per-neighbour transport of site heat, with insulated ends.
    pub diffusion: f64,
    /// Energy exchange at the two faces. A closed face reflects all light.
    pub left: f64,
    pub right: f64,
    pub order: Order,
    /// Close both transport paths immediately before this site, if present.
    pub cut: Option<usize>,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            sites: 96,
            link: 0.75,
            softening: 12.,
            loss: 0.08,
            cooling: 1. / 4096.,
            diffusion: 0.125,
            left: 0.75,
            right: 0.,
            order: Order::LeftFirst,
            cut: None,
        }
    }
}

impl Material {
    fn validate(self) -> Result<(), &'static str> {
        if !(2..=4096).contains(&self.sites)
            || !(0.0..=1.).contains(&self.link)
            || !(0.0..=1e6).contains(&self.softening)
            || !(0.0..=0.5).contains(&self.diffusion)
            || ![self.loss, self.cooling, self.left, self.right]
                .into_iter()
                .all(|x| (0.0..=1.).contains(&x))
            || self.cut.is_some_and(|i| i == 0 || i >= self.sites)
        {
            return Err("invalid material or cut");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    pub left: f64,
    pub right: f64,
}

impl Light {
    pub const DARK: Self = Self {
        left: 0.,
        right: 0.,
    };
    pub fn energy(self) -> f64 {
        self.left * self.left + self.right * self.right
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Exit {
    pub light: Light,
    pub cooled: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stock {
    pub motion: f64,
    pub heat: f64,
}
impl Stock {
    pub fn total(self) -> f64 {
        self.motion + self.heat
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Angle {
    c: f64,
    s: f64,
}

impl Angle {
    fn half(t: f64) -> Self {
        let c = (1. + t * t).sqrt().recip();
        Self { c, s: t * c }
    }
    fn double(self) -> Self {
        Self {
            c: self.c * self.c - self.s * self.s,
            s: 2. * self.c * self.s,
        }
    }
    fn rotate(self, v: &mut f64, strain: &mut f64, orientation: f64) {
        let s = self.s * orientation;
        (*v, *strain) = (self.c * *v - s * *strain, s * *v + self.c * *strain);
    }
}

/// The angles are scratch for one step, recomputed from local heat before
/// any use. No past input or clock is retained.
#[derive(Clone, Debug)]
pub struct Chain {
    law: Material,
    velocity: Vec<f64>,
    strain: Vec<f64>,
    heat: Vec<f64>,
    angles: Vec<Angle>,
}

/// Reciprocal two-channel junction. The incident light and old velocity
/// pay for both the outgoing light and new velocity.
fn port(velocity: &mut f64, input: f64, exchange: f64) -> f64 {
    let c = (1. - exchange).sqrt();
    let s = exchange.sqrt();
    let out = s * *velocity - c * input;
    *velocity = c * *velocity + s * input;
    out
}

impl Chain {
    pub fn cold(law: Material) -> Result<Self, &'static str> {
        law.validate()?;
        let n = law.sites;
        Ok(Self {
            law,
            velocity: vec![0.; n],
            strain: vec![0.; n - 1],
            heat: vec![0.; n],
            angles: vec![Angle::default(); n - 1],
        })
    }

    /// External preparation or restart. The cut cannot carry strain.
    pub fn prepare(
        law: Material,
        velocity: &[f64],
        strain: &[f64],
        heat: &[f64],
    ) -> Result<Self, &'static str> {
        let mut m = Self::cold(law)?;
        if velocity.len() != law.sites
            || strain.len() != law.sites - 1
            || heat.len() != law.sites
            || heat.iter().any(|&v| v < 0.)
            || law.cut.is_some_and(|j| strain[j - 1] != 0.)
        {
            return Err("invalid field lengths, heat or cut");
        }
        m.velocity.copy_from_slice(velocity);
        m.strain.copy_from_slice(strain);
        m.heat.copy_from_slice(heat);
        if !(0.0..=1e18).contains(&m.stock().total()) {
            return Err("invalid field energy");
        }
        Ok(m)
    }

    pub fn material(&self) -> Material {
        self.law
    }
    pub fn velocity(&self) -> &[f64] {
        &self.velocity
    }
    pub fn strain(&self) -> &[f64] {
        &self.strain
    }
    pub fn heat(&self) -> &[f64] {
        &self.heat
    }

    pub fn stock(&self) -> Stock {
        Stock {
            motion: self
                .velocity
                .iter()
                .chain(&self.strain)
                .map(|x| x * x)
                .sum(),
            heat: self.heat.iter().sum(),
        }
    }

    pub fn step(&mut self, light: Light) -> Result<Exit, &'static str> {
        if !(0.0..=1e6).contains(&light.energy()) {
            return Err("invalid incident energy");
        }
        let n = self.law.sites;
        let left = port(&mut self.velocity[0], light.left, self.law.left);
        let right = port(&mut self.velocity[n - 1], light.right, self.law.right);
        self.couple();
        let cooled = self.dissipate();
        Ok(Exit {
            light: Light { left, right },
            cooled,
        })
    }

    /// Optional local work on a moving link. Return the energy accepted.
    /// The caller must debit its source. Ordinary steps never call this.
    pub fn strengthen(&mut self, link: usize, work: f64) -> Result<f64, &'static str> {
        let e = self.strain.get_mut(link).ok_or("missing link")?;
        if !(0.0..=1e6).contains(&work) {
            return Err("invalid link work");
        }
        if *e == 0. || work == 0. {
            return Ok(0.);
        }
        *e = (*e * *e + work).sqrt().copysign(*e);
        Ok(work)
    }

    fn couple(&mut self) {
        for (i, r) in self.angles.iter_mut().enumerate() {
            let mean = 0.5 * (self.heat[i] + self.heat[i + 1]);
            let t = if self.law.cut == Some(i + 1) {
                0.
            } else {
                self.law.link / (1. + self.law.softening * mean)
            };
            *r = Angle::half(t);
        }
        // Each sweep touches disjoint velocity/strain pairs. Use one
        // angle field for all three sweeps, including at a hot boundary.
        let first = usize::from(self.law.order == Order::RightFirst);
        for (side, full) in [(first, false), (1 - first, true), (first, false)] {
            let sign = if side == 0 { 1. } else { -1. };
            for ((v, e), a) in self.velocity[side..]
                .iter_mut()
                .zip(&mut self.strain)
                .zip(&self.angles)
            {
                let r = if full { a.double() } else { *a };
                r.rotate(v, e, sign);
            }
        }
    }

    fn dissipate(&mut self) -> f64 {
        let law = self.law;
        let retain = (1. - law.loss).sqrt();
        let mut cooled = 0.;
        for (v, h) in self.velocity.iter_mut().zip(&mut self.heat) {
            cooled += law.cooling * *h;
            *h = (1. - law.cooling) * *h + law.loss * *v * *v;
            *v *= retain;
        }
        for (i, e) in self.strain.iter_mut().enumerate() {
            let share = 0.5 * law.loss * *e * *e;
            self.heat[i] += share;
            self.heat[i + 1] += share;
            *e *= retain;
        }
        if let Some(j) = law.cut {
            let (l, r) = self.heat.split_at_mut(j);
            diffuse(l, law.diffusion);
            diffuse(r, law.diffusion);
        } else {
            diffuse(&mut self.heat, law.diffusion);
        }
        cooled
    }
}

// The left neighbour cached here belongs to the old layer. Heat travels
// across at most one link per diffusion pass.
fn diffuse(h: &mut [f64], d: f64) {
    let mut left = h[0];
    for i in 0..h.len() {
        let current = h[i];
        let right = h.get(i + 1).copied().unwrap_or(current);
        h[i] = (1. - 2. * d) * current + d * (left + right);
        left = current;
    }
}
