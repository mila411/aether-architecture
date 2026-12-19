//! Light in stationary, translating and deformable media.
//! No messages, subscriber lists or wall clock.
//!
//! [Material] specifies local inertia and rigidity. Use [Plane::from_fn]
//! and [Plane::advance] to follow a pulse through any stationary 2D map.
//! Use [scatter] to measure the steady response of a stack of layers.
//!
//! [ElasticSheet] lets local elastic and optical stresses move the material.
//! [ElasticSheet::flow_patch] follows its circulation and local rotation.
//! [LightProbes] compares transport laws on a single moving background.
//! [Viscoplasticity] lets the sheet retain changes of shape or density.
//! [Annealing] gives the relaxed shapes a thermal recovery law.
//! [BondExchange] changes the load-bearing connections between material points.
//! [PhaseTransition] allows local disorder to absorb heat and soften those links.
//! [EmbeddedBody] adds a co-moving mass, absorber and thermal reservoir.
//! [MobileBody] can be born in flight and move through the medium independently.
//! [Dissipation] converts optical and mechanical work into local heat.
//! [ThermalFluctuations] couples local heat back to in-plane motion.
//! [HeatBath] exchanges heat with the surroundings through faces and edges.
//! [ThermalFeedback] couples that heat to expansion, stiffness and viscosity.
//! [MovingPlane] carries the whole grid past fixed laboratory probes.
//! In a homogeneous medium [Wind::flight] and [Michelson] resolve long
//! optical paths without sampling every wavelength. [Photon] models a
//! separate single-photon measurement at the two output ports.
//! [observer] measures drift using a moving light clock and a material ruler.
//! Its observer has access only to locally counted optical returns.
//! [ether] puts the internal motions, a deformable medium, heat and slow
//! structural change in one persistent world. [ether::recorder] interrogates
//! that world by tilting the same local oscillations that serve as clocks.
//! [matter] starts with a homogeneous lattice and local impulses. Any
//! oscillating body, its inertia and its optical response must be measured.
//! [matter::Volume] extends that same spring law to all six neighbours
//! of a three-dimensional lattice.
//!
//! On a line a tick transports each incident transverse field one cell, so Δx = c Δt.
//! Amplitudes are real instantaneous fields. Intensities require a time average.
//!
//! ```
//! use aether_optics::{Line, Field};
//! let mut space = Line::new(9)?;
//! let flash = Field { y: 1.0, z: 0.0 };
//! space.step(flash, Field::ZERO)?; // enters at x = 0, tick 1
//! for _ in 0..6 {
//!     space.step(Field::ZERO, Field::ZERO)?; // no active source or observer
//! }
//! assert_eq!(space.at(6).unwrap().electric(), flash);
//! assert_eq!(space.at(7).unwrap().electric(), Field::ZERO);
//! # Ok::<(), &'static str>(())
//! ```

mod detector;
mod elastic;
pub mod ether;
mod layers;
mod material;
pub mod matter;
mod michelson;
pub mod observer;
mod photon;
mod plane;
mod wind;
pub use detector::{Detector, Exposure};
pub use elastic::{
    Annealing, Balance, BodyState, BondCell, BondExchange, BondFlux, Compaction,
    DeformationElement, Dissipation, ElasticSheet, EmbeddedBody, FlowElement, FlowPatch,
    FluctuationExchange, FrozenOptics, Heat, HeatBath, HeatExchange, LightDrag, LightProbes,
    LocalState, MobileBody, MobileId, MobileState, OpticalFlux, PhaseCell, PhaseTransition,
    ProbeReading, ThermalFeedback, ThermalFluctuations, ThermalNode, VelocityGradient,
    Viscoplasticity,
};
pub use layers::{scatter, Phasor, Scattering};
pub use material::Material;
pub use michelson::{ArmLaw, Echo, Michelson, Observation};
pub use photon::{Click, Photon, Port, Probabilities};
pub use plane::{Motion, Plane, PointForce};
pub use wind::{Flight, LabForce, MovingPlane, Reflection, Wind};

/// Vacuum light speed in m/s. Reference speed for the dimensionless material model.
pub const C: f64 = 299_792_458.0;

/// Transverse components (y, z) perpendicular to the propagation axis x.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Field {
    pub y: f64,
    pub z: f64,
}

impl Field {
    pub const ZERO: Self = Self { y: 0.0, z: 0.0 };

    pub fn norm_squared(self) -> f64 {
        self.y * self.y + self.z * self.z
    }

    pub fn scaled(self, factor: f64) -> Self {
        Self {
            y: self.y * factor,
            z: self.z * factor,
        }
    }

    fn finite(self) -> bool {
        self.y.is_finite() && self.z.is_finite()
    }
}

impl std::ops::Add for Field {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

/// Two local characteristics of the field, irrespective of how many sources
/// produced them. A passive observer may measure just the electric component.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    /// Propagates towards increasing x.
    pub right: Field,
    /// Propagates towards decreasing x.
    pub left: Field,
}

impl Sample {
    pub fn electric(self) -> Field {
        self.right + self.left
    }

    /// c B = x̂ × (E_right − E_left).
    pub fn magnetic_c(self) -> Field {
        Field {
            y: self.left.z - self.right.z,
            z: self.right.y - self.left.y,
        }
    }

    /// Energy density in units of ε E₀², including the magnetic contribution.
    pub fn energy(self) -> f64 {
        self.right.norm_squared() + self.left.norm_squared()
    }

    /// Signed Poynting flux along x, in units of c ε E₀².
    pub fn flux(self) -> f64 {
        self.right.norm_squared() - self.left.norm_squared()
    }
}

/// Exact characteristic transport for a homogeneous, nondispersive 1D line.
/// Each end is open. Sources prescribe the *incoming* field at the next tick.
/// Storage depends on the spatial extent only.
#[derive(Clone, Debug)]
pub struct Line {
    right: Vec<Field>,
    left: Vec<Field>,
    gain: f64,
    tick: u64,
}

impl Line {
    pub fn new(nodes: usize) -> Result<Self, &'static str> {
        Self::with_gain(nodes, 1.0)
    }

    /// Amplitude multiplier per traversed cell, applied in both directions.
    /// Use exp(-α Δx) for a matched, uniformly absorbing propagation model.
    pub fn with_gain(nodes: usize, gain: f64) -> Result<Self, &'static str> {
        if nodes < 2 || !(0.0..=1.0).contains(&gain) {
            return Err("need at least two nodes and an amplitude gain in [0, 1]");
        }
        let allocate = || {
            let mut fields = Vec::new();
            fields
                .try_reserve_exact(nodes)
                .map_err(|_| "cannot allocate line")?;
            fields.resize(nodes, Field::ZERO);
            Ok::<_, &'static str>(fields)
        };
        Ok(Self {
            right: allocate()?,
            left: allocate()?,
            gain,
            tick: 0,
        })
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Read the current state, with no catch-up or registration.
    pub fn at(&self, node: usize) -> Option<Sample> {
        Some(Sample {
            right: *self.right.get(node)?,
            left: self.left[node],
        })
    }

    /// Sum of normalized energy over nodes. Multiply by Δx for the spatial integral.
    pub fn energy(&self) -> f64 {
        self.right
            .iter()
            .chain(&self.left)
            .map(|f| f.norm_squared())
            .sum()
    }

    /// Advance one tick. The two inputs are the new boundary values at x=0 and
    /// x=N-1 respectively. The incident fields already include any source mixing.
    pub fn step(&mut self, from_left: Field, from_right: Field) -> Result<(), &'static str> {
        if !from_left.finite() || !from_right.finite() {
            return Err("incident fields must be finite");
        }
        self.tick = self
            .tick
            .checked_add(1)
            .ok_or("simulation clock exhausted")?;
        let last = self.right.len() - 1;
        self.right.copy_within(..last, 1);
        self.left.copy_within(1.., 0);
        if self.gain != 1.0 {
            for value in self.right[1..].iter_mut().chain(&mut self.left[..last]) {
                *value = value.scaled(self.gain);
            }
        }
        self.right[0] = from_left;
        self.left[last] = from_right;
        Ok(())
    }
}
