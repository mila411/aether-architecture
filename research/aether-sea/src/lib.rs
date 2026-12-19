//! An oriented optical medium and its optional moving support.
//! [Sea] evolves a unit direction and tangent momentum at each site.
//! With [Shear], each positive edge also has a natural difference.
//! Holes, emitters and clocks are properties of a solution. Their
//! measured positions never enter a solver step.
//! [strand::Strand] puts the same internal motion on a moving
//! material loop. Its neighbouring particles can decide which pair
//! may interact without looking up a world time or fixed lattice.
//!
//! [continuity::Motion] removes the grains themselves. The distribution
//! over internal phase persists. A delayed response is optional.
//! [origin::resonance] replaces remembered partners with a finite
//! superposition of mechanical oscillations.
//! [origin::Cloud] asks which associations and clocks remain when the
//! loop itself is removed. Its plane rotors start with no known partners.
//!
//! ```
//! use aether_sea::{Axes, Law, Shear, prepare};
//! let medium = Shear {
//!     density: 0.25, rigidity: 4., tau: 2.,
//!     axes: Axes::All, thinning: Some(2e-6),
//! };
//! let law = Law::default().conservative().with_shear(medium);
//! let mut sea = prepare::cloud(25, law, 0.25, 0.85)?;
//! let heat = sea.advance(10, 0.025)?;
//! assert!(heat > 0. && sea.budget().shear > 0.);
//! # Ok::<(), &'static str>(())
//! ```
//!
//! [continuum::World] couples the same sea to shear, compression,
//! gravity and contact. [instruments] consumes local readings without
//! access to simulation time or to the coefficients used to evolve it.
//! To ask what enforcing exact incompressibility costs, give two
//! otherwise identical supports the same local impulse.
//!
//! ```
//! use aether_sea::{Law, Sea, Turn, continuum::{Constraint, Model, World}};
//! let sea = Sea::new([16, 16], 1., Law::default(), |_, _| Turn::default())?;
//! let run = |constraint| -> aether_sea::Result<_> {
//!     let model = Model { constraint, ..Model::default() };
//!     let mut world = World::new(sea.clone(), model, |_| ([0.; 2], [0.; 2]))?;
//!     world.impulse(|p| if p == [0.; 2] { [1., 0.] } else { [0.; 2] })?;
//!     Ok((world.budget()?.flow.divergence, world.velocity()?[0]))
//! };
//! let (div, far) = run(Constraint::Free)?;
//! assert!(div > 0. && far == [0.; 2]);
//! let (div, far) = run(Constraint::Solenoidal)?;
//! assert!(div < 1e-12 && far != [0.; 2]);
//! # Ok::<(), &'static str>(())
//! ```
#![forbid(unsafe_code)]
mod flight;
mod motion;
mod shear;
mod state;
pub use shear::{Axes, LinearResponse, Shear};
pub use state::BYTES;
pub mod chronometer;
pub mod continuity;
pub mod continuum;
pub mod instruments;
pub mod measure;
pub mod origin;
pub mod prepare;
pub mod strand;
pub mod tide;

pub type Result<T = ()> = std::result::Result<T, &'static str>;
pub type Vector = [f64; 5];

/// Two circular components, a tilt, a luminous component and the background.
/// Coordinates on one sphere. The constraint couples every component.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub n: Vector,
    pub p: Vector,
}

impl Default for Turn {
    fn default() -> Self {
        Self {
            n: [0., 0., 0., 0., 1.],
            p: [0.; 5],
        }
    }
}

pub(crate) fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] + a[4] * b[4]
}

impl Turn {
    /// Local depletion of the background polarization.
    pub fn hollow(self) -> f64 {
        self.n[0] * self.n[0] + self.n[1] * self.n[1] + self.n[2] * self.n[2]
    }
    pub fn spin(self) -> f64 {
        self.n[0] * self.p[1] - self.n[1] * self.p[0]
    }
    fn validate(self) -> Result {
        if (dot(self.n, self.n) - 1.).abs() < 1e-9
            && dot(self.n, self.p).abs() < 1e-9
            && dot(self.p, self.p) < 1e8
        {
            Ok(())
        } else {
            Err("orientation or tangent constraint failed")
        }
    }
}

/// Spatially homogeneous, dimensionless constitutive coefficients.
/// No body positions, speeds, frequencies or instructions to emit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub elastic: f64,
    /// Permanent optical spring's speed, zero with relaxing shear.
    pub light: f64,
    pub shear: Option<Shear>,
    pub depth: f64,
    pub outside: f64,
    pub inside: f64,
    pub coupling: f64,
    pub opacity: f64,
    /// Small intrinsic breaking of tilt reflection. Present everywhere
    /// or nowhere. In particular it cannot select a light source.
    pub skew: f64,
    pub drag: f64,
    pub axial_loss: f64,
    pub optical_loss: f64,
}

impl Default for Law {
    fn default() -> Self {
        Self {
            elastic: 0.65,
            light: 1.,
            shear: None,
            depth: 0.78,
            outside: 4.,
            inside: 0.36,
            coupling: 0.4,
            opacity: 0.65,
            skew: 0.,
            drag: 0.0008,
            axial_loss: 0.36,
            optical_loss: 0.01,
        }
    }
}

impl Law {
    /// Clear all three on-site losses. A relaxing edge, if present,
    /// continues exporting heat through its own constitutive law.
    pub fn conservative(self) -> Self {
        Self {
            drag: 0.,
            axial_loss: 0.,
            optical_loss: 0.,
            ..self
        }
    }
    fn validate(self) -> Result {
        if let Some(s) = self.shear {
            s.validate()?;
            if self.light != 0. {
                return Err("relaxing shear replaces the optical spring");
            }
        } else if !(0.01..=10.).contains(&self.light) {
            return Err("invalid permanent optical spring");
        }
        if ![
            self.depth,
            self.outside,
            self.inside,
            self.coupling.abs(),
            self.opacity,
            self.drag,
            self.axial_loss,
            self.optical_loss,
        ]
        .into_iter()
        .all(|v| (0.0..=100.).contains(&v))
            || !(0.0..1.).contains(&self.depth)
            || !(0.01..=10.).contains(&self.elastic)
            || !(0.0..=(1. - self.depth)).contains(&self.skew.abs())
            || self.inside * self.opacity < self.coupling * self.coupling
        {
            return Err("invalid medium coefficients");
        }
        Ok(())
    }
    pub fn potential(self, c: Turn) -> f64 {
        let s = c.hollow();
        let [_, _, z, w, _] = c.n;
        let d = self.outside + (self.inside - self.outside) * s;
        0.5 * (s * (1. - self.depth * s) + d * z * z + self.opacity * s * w * w)
            + self.coupling * s * z * w
            + self.skew * s * c.n[0] * z
    }
    pub(crate) fn springs(self) -> Vector {
        let mut a = [self.elastic * self.elastic; 5];
        a[3] = self.light * self.light;
        a
    }
}

/// Current state of a periodic square lattice. No step counter, world
/// clock, external forcing or observer data are part of this type.
#[derive(Clone, Debug, PartialEq)]
pub struct Sea {
    pub(crate) nx: usize,
    pub(crate) ny: usize,
    pub(crate) h: f64,
    pub(crate) law: Law,
    pub(crate) cells: Vec<Turn>,
    pub(crate) rest: Vec<shear::Rest>,
}

impl Sea {
    pub fn new(
        shape: [usize; 2],
        h: f64,
        law: Law,
        mut init: impl FnMut(usize, usize) -> Turn,
    ) -> Result<Self> {
        law.validate()?;
        let [nx, ny] = shape;
        let count = nx.checked_mul(ny).ok_or("mesh overflow")?;
        if !(1e-5..=1e3).contains(&h) || nx < 3 || ny < 3 || count > 16_777_216 {
            return Err("invalid mesh");
        }
        let mut cells = Vec::new();
        cells
            .try_reserve_exact(count)
            .map_err(|_| "mesh too large")?;
        for i in 0..count {
            let c = init(i % nx, i / nx);
            c.validate()?;
            cells.push(c);
        }
        let mut sea = Self {
            nx,
            ny,
            h,
            law,
            cells,
            rest: Vec::new(),
        };
        if law.shear.is_some() {
            sea.rest
                .try_reserve_exact(count)
                .map_err(|_| "mesh too large")?;
            sea.release_shear();
        }
        Ok(sea)
    }
    pub fn shape(&self) -> [usize; 2] {
        [self.nx, self.ny]
    }
    pub fn spacing(&self) -> f64 {
        self.h
    }
    pub fn law(&self) -> Law {
        self.law
    }
    pub fn samples(&self) -> &[Turn] {
        &self.cells
    }
    pub fn at(&self, i: usize, j: usize) -> Option<&Turn> {
        if i < self.nx && j < self.ny {
            Some(&self.cells[j * self.nx + i])
        } else {
            None
        }
    }
    pub fn validate(&self) -> Result {
        for &c in &self.cells {
            c.validate()?;
        }
        if self.law.shear.is_some() {
            if self.rest.len() != self.cells.len()
                || self
                    .rest
                    .iter()
                    .flatten()
                    .flatten()
                    .any(|x| x.abs() > 2.00000001 || !x.is_finite())
            {
                return Err("invalid natural differences");
            }
        } else if !self.rest.is_empty() {
            return Err("unexpected natural differences");
        }
        Ok(())
    }
}

#[cfg(test)]
mod check;
