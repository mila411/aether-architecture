//! A moving support for the same optical sea. Positions used to identify
//! clocks never enter the evolution. The support carries two displacement
//! components and their canonical momenta at each lattice site.
mod bath;
mod contact;
mod field;
pub use bath::{Region, Reservoir};
pub use field::FieldProbe;
mod dynamics;
mod memory;
mod mesh;
mod state;
pub use mesh::{Constraint, Flow, Mesh};

use crate::{dot, Result, Sea};
pub type Pair = [f64; 2];

/// A periodic gravitational potential has no solution for a nonzero mean
/// source. Removing the mean changes the hypothesis and is always explicit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gravity {
    Off,
    Literal(f64),
    Contrast(f64),
}

/// Matching condition at the instant an ideal constraint is removed.
/// On the constrained side these two variables cannot be inferred
/// from each other, even given the optical state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Release {
    /// Carry over the physical velocity without a kinetic energy jump.
    Velocity,
    /// Retain even the part of canonical momentum that could not move.
    Canonical,
}

/// Is the momentum transferred in a local encounter returned to the
/// support, or taken up by an unmodelled clamp?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    Mutual,
    Clamped,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Model {
    /// How a site samples face velocities. Forward is a deliberately
    /// biased registration kept for the reflection control.
    pub registration: Registration,
    /// Storage frame for the optical part of stress memory.
    pub memory: Memory,
    /// Longitudinal speed divided by the high-frequency shear speed.
    pub longitudinal: f64,
    pub constraint: Constraint,
    pub gravity: Gravity,
    /// Extra source mass per unit depletion, relative to the support.
    pub loading: f64,
    /// Potential energy per mass per (depletion times dilatation).
    pub dilation: f64,
    /// Dissipative coupling to material motion.
    pub drag: f64,
    /// Antisymmetric exchange of the axial and optical velocities.
    pub induction: f64,
    pub reaction: Reaction,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    /// Natural differences relax at the original edge.
    Fixed,
    /// Carry the gradient of a natural optical displacement with
    /// the support, returning the stress work to its momentum.
    Advected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration {
    Centred,
    Forward,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            registration: Registration::Centred,
            memory: Memory::Fixed,
            longitudinal: 1.5,
            constraint: Constraint::Free,
            gravity: Gravity::Off,
            loading: 1.,
            dilation: 0.,
            drag: 0.,
            induction: 0.,
            reaction: Reaction::Mutual,
        }
    }
}
impl Model {
    fn validate(self) -> Result {
        if ![
            self.longitudinal,
            self.loading,
            self.dilation.abs(),
            self.drag,
            self.induction.abs(),
        ]
        .into_iter()
        .all(|x| (0.0..=32.).contains(&x))
        {
            return Err("invalid moving medium");
        }
        match self.gravity {
            Gravity::Off => Ok(()),
            Gravity::Literal(g) | Gravity::Contrast(g) if g > 0. && g <= 32. => Ok(()),
            _ => Err("invalid gravity coefficient"),
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Balance {
    /// Irreversible heat including the existing optical shear.
    pub heat: f64,
    /// Part of heat produced in local contact.
    pub contact_heat: f64,
    /// Kinetic energy discarded by projecting a contact impulse.
    pub rejected: f64,
    /// External work when an impulse is withheld.
    pub work: f64,
    /// Momentum given to the material field by contact.
    pub material: Pair,
    /// Momentum given to the support by contact.
    pub support: Pair,
}
impl Balance {
    pub fn add(&mut self, b: Self) {
        self.heat += b.heat;
        self.contact_heat += b.contact_heat;
        self.rejected += b.rejected;
        self.work += b.work;
        for j in 0..2 {
            self.material[j] += b.material[j];
            self.support[j] += b.support[j];
        }
    }
    /// E_final - E_initial plus the measured exchanges with the environment.
    pub fn residual(self, start: f64, end: f64) -> f64 {
        (end - start) + self.heat + self.rejected - self.work
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Budget {
    pub energy: f64,
    pub kinetic: f64,
    pub shear: f64,
    pub compression: f64,
    pub interaction: f64,
    pub gravity: f64,
    pub removed_density: f64,
    pub min_density: f64,
    pub max_density: f64,
    pub flow: Flow,
    /// Spatial translation diagnostic, not a conservation guarantee
    /// on a lattice with fixed sites and internal stress memory.
    pub momentum: Pair,
}
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    sea: Sea,
    mesh: Mesh,
    model: Model,
    position: Vec<Pair>,
    canonical: Vec<Pair>,
}

fn norm2(v: Pair) -> f64 {
    v[0] * v[0] + v[1] * v[1]
}
fn product(x: Pair, y: Pair) -> f64 {
    x[0] * y[0] + x[1] * y[1]
}

impl World {
    /// Prepare the support with displacement and *physical* velocity.
    /// Projected laws require compatible initial data.
    pub fn new(sea: Sea, model: Model, mut init: impl FnMut(Pair) -> (Pair, Pair)) -> Result<Self> {
        model.validate()?;
        let [n, m] = sea.shape();
        if n != m {
            return Err("need a square sea");
        }
        let mesh = Mesh::new(n, sea.spacing())?;
        let (mut position, mut physical): (Vec<_>, Vec<_>) =
            (0..mesh.cells()).map(|i| init(mesh.point(i))).unzip();
        for v in [&mut position, &mut physical] {
            if mesh.project(v, model.constraint)? > 1e-18 * mesh.cells() as f64 {
                return Err("initial support violates its constraint");
            }
        }
        let mut world = Self {
            sea,
            model,
            mesh,
            position,
            canonical: physical,
        };
        for i in 0..mesh.cells() {
            let m = world.optical_face(i);
            for (a, x) in m.into_iter().enumerate() {
                world.canonical[i][a] += x;
            }
        }
        world.validate()?;
        Ok(world)
    }
    pub fn sea(&self) -> &Sea {
        &self.sea
    }
    pub fn mesh(&self) -> Mesh {
        self.mesh
    }
    pub fn model(&self) -> Model {
        self.model
    }
    pub fn displacement(&self) -> &[Pair] {
        &self.position
    }
    pub fn speed(&self) -> f64 {
        let law = self.sea.law();
        law.shear.map_or(law.light, |s| s.speed())
    }
    fn weight(&self) -> f64 {
        self.sea.law.density() * self.mesh.h().powi(2)
    }
    fn optical_momentum(&self, i: usize) -> Pair {
        let c = &self.sea.cells;
        let (r, l) = (self.mesh.plus(i), self.mesh.minus(i));
        std::array::from_fn(|a| c[i].p[3] * (c[r[a]].n[3] - c[l[a]].n[3]) / (2. * self.mesh.h()))
    }
    fn optical_face(&self, i: usize) -> Pair {
        let x = self.optical_momentum(i);
        if self.model.registration == Registration::Forward {
            return x;
        }
        let e = self.mesh.plus(i);
        std::array::from_fn(|a| 0.5 * (x[a] + self.optical_momentum(e[a])[a]))
    }
    fn at_site(&self, faces: &[Pair], i: usize) -> Pair {
        if self.model.registration == Registration::Forward {
            return faces[i];
        }
        let e = self.mesh.minus(i);
        std::array::from_fn(|a| 0.5 * (faces[i][a] + faces[e[a]][a]))
    }
    fn deposit(&self, faces: &mut [Pair], i: usize, impulse: Pair) {
        let e = self.mesh.minus(i);
        for a in 0..2 {
            if self.model.registration == Registration::Forward {
                faces[i][a] += impulse[a];
            } else {
                let half = 0.5 * impulse[a];
                faces[i][a] += half;
                faces[e[a]][a] += half;
            }
        }
    }
    pub fn site_velocity(&self) -> Result<Vec<Pair>> {
        let v = self.velocity()?;
        Ok((0..v.len()).map(|i| self.at_site(&v, i)).collect())
    }
    /// Physical velocities at positive faces, before collocation.
    pub fn velocity(&self) -> Result<Vec<Pair>> {
        let mut v = self
            .canonical
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let m = self.optical_face(i);
                [p[0] - m[0], p[1] - m[1]]
            })
            .collect::<Vec<_>>();
        self.mesh.project(&mut v, self.model.constraint)?;
        Ok(v)
    }
    pub fn density(&self) -> Vec<f64> {
        (0..self.mesh.cells())
            .map(|i| self.sea.law.density() * (1. - self.mesh.div(&self.position, i)))
            .collect()
    }
    pub fn source(&self) -> Vec<f64> {
        let extra = self.model.loading * self.sea.law.density();
        self.density()
            .into_iter()
            .zip(&self.sea.cells)
            .map(|(d, c)| d + extra * c.hollow())
            .collect()
    }
    fn potential(&self) -> Result<(Vec<f64>, f64)> {
        let g = match self.model.gravity {
            Gravity::Off => return Ok((vec![0.; self.mesh.cells()], 0.)),
            Gravity::Literal(g) | Gravity::Contrast(g) => g,
        };
        let mut source = self.source();
        let mean = source.iter().sum::<f64>() / source.len() as f64;
        if matches!(self.model.gravity, Gravity::Literal(_))
            && mean.abs() > 1e-12 * self.sea.law.density()
        {
            return Err("periodic gravity cannot carry a nonzero mean density");
        }
        for s in &mut source {
            *s = g * (*s - mean);
        }
        Ok((self.mesh.inverse(&source, [0.; 2])?, mean))
    }
    pub fn budget(&self) -> Result<Budget> {
        let m = self.mesh;
        let mut b = Budget::default();
        let c2 = self.speed().powi(2);
        let l2 = c2 * self.model.longitudinal.powi(2);
        let mass = self.weight();
        let (phi, removed) = self.potential()?;
        let v = self.velocity()?;
        b.flow = m.measure(&v)?;
        b.min_density = f64::INFINITY;
        b.removed_density = removed;
        let sea = self.sea.budget();
        b.momentum = sea.momentum;
        for (i, s) in self.sea.cells.iter().enumerate() {
            let d = m.div(&self.position, i);
            let density = (1. - d) * self.sea.law.density();
            b.min_density = b.min_density.min(density);
            b.max_density = b.max_density.max(density);
            b.kinetic += 0.5 * mass * norm2(v[i]);
            b.compression += 0.5 * mass * l2 * d * d;
            b.shear += 0.5 * mass * c2 * m.rot(&self.position, i).powi(2);
            b.interaction += mass * self.model.dilation * d * s.hollow();
            b.gravity += 0.5 * mass * phi[i] * (1. - d + self.model.loading * s.hollow());
            for j in 0..2 {
                b.momentum[j] += mass * self.canonical[i][j];
            }
        }
        b.energy = sea.energy + b.kinetic + b.compression + b.shear + b.interaction + b.gravity;
        Ok(b)
    }
    pub fn validate(&self) -> Result {
        self.sea.validate()?;
        self.model.validate()?;
        if self.position.len() != self.mesh.cells()
            || self.canonical.len() != self.mesh.cells()
            || self
                .position
                .iter()
                .chain(&self.canonical)
                .flatten()
                .any(|x| !x.is_finite() || x.abs() > 1e6)
        {
            return Err("invalid support state");
        }
        if self.density().iter().any(|x| *x <= 0.) {
            return Err("support left the positive density regime");
        }
        if matches!(self.model.gravity, Gravity::Literal(_)) {
            self.potential()?;
        }
        Ok(())
    }
}
