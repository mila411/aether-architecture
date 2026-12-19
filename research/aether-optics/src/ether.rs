//! A periodic material universe. One state per piece of medium, in material
//! coordinates. There are no objects, emission timers or records in the
//! integrator. See `docs/notes/ETHER.md` for the energy, hypotheses and controls.
//!
//! `Constitution::isolated` gives the frozen-medium limit of [crate::matter].
//! In the full model the same optical strain exerts stress on moving material,
//! acts back on internal oscillations and can change the structure of the
//! medium. Some changes outlive the light. Others relax into heat.
//!
//! ```
//! use aether_optics::ether::{Cell, Constitution, World};
//! let mut world = World::new([31, 1, 1], 1., Constitution::default(), |[x, _, _]| {
//!     let mut cell = Cell::rotating(1., 0.5).unwrap();
//!     if x == 15 { cell.tip(0.15).unwrap(); }
//!     cell
//! })?;
//! world.advance(30, 0.05)?;
//! assert!(world.balance().light > 0.);
//! assert!(world.at([16, 0, 0]).unwrap().site.q[2] != 0.);
//! # Ok::<(), &'static str>(())
//! ```

mod amplifier;
mod dynamics;
pub mod recorder;
pub mod relay;
pub mod ring;
mod snapshot;
pub use amplifier::Amplifier;
pub use dynamics::Link;

use crate::matter::{Law, Site};

type Result<T> = std::result::Result<T, &'static str>;
pub type Index = [usize; 3];
type Vector = [f64; 3];

/// Slow local rearrangement. The two wells are in the constitutive law.
/// Whether and where the medium ever enters the second well is not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Structure {
    /// Coefficient of m²(1−m)².
    pub barrier: f64,
    /// Coexistence temperature at zero optical strain.
    pub transition: f64,
    /// Entropy gained in the soft phase m=1. Warming favours m=1.
    pub entropy: f64,
    /// Fractional reduction of the optical spring at m=1.
    pub contrast: f64,
    /// Mobility for local relaxation of m.
    pub mobility: f64,
}

/// Dimensionless material constants, identical at every point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Constitution {
    pub internal: Law,
    /// Inertia of the material displacement.
    pub mass: f64,
    /// Stiffness against changes of material separation.
    pub stiffness: f64,
    /// Coupling of longitudinal stretch to light, from 0 (fixed mesh) to 1.
    pub strain: f64,
    /// Diffusivity of transverse velocity at temperature one.
    pub viscosity: f64,
    /// Diffusivity of the material velocities at temperature one.
    pub shear: f64,
    /// Friction on the axial momentum of the internal oscillation.
    pub friction: f64,
    /// Heat stored per unit temperature change.
    pub capacity: f64,
    /// Diffusivity of heat.
    pub diffusion: f64,
    /// Bath temperature, also the reference for excess heat.
    pub ambient: f64,
    /// Rate of heat exchange with the bath.
    pub cooling: f64,
    /// Relaxation of the preferred longitudinal strains above yield.
    pub creep: f64,
    /// Cold yield stress. Decreases with temperature.
    pub yield_stress: f64,
    pub structure: Structure,
}

impl Constitution {
    /// With the other coordinates at rest, the original internal lattice.
    pub fn isolated(internal: Law) -> Self {
        Self {
            internal,
            mass: 1.,
            stiffness: 1.,
            strain: 0.,
            viscosity: 0.,
            shear: 0.,
            friction: 0.,
            capacity: 1.,
            ambient: 1.,
            diffusion: 0.,
            cooling: 0.,
            creep: 0.,
            yield_stress: 0.,
            structure: Structure {
                barrier: 0.,
                transition: 0.,
                entropy: 0.,
                contrast: 0.,
                mobility: 0.,
            },
        }
    }

    fn validate(self) -> Result<()> {
        let s = self.structure;
        let law = self.internal;
        if ![
            self.mass,
            self.stiffness,
            self.capacity,
            law.light_speed,
            self.ambient,
        ]
        .iter()
        .all(|n| (1e-10..=1e10).contains(n))
            || ![
                law.bond_speed,
                law.cohesion,
                law.coupling.abs(),
                self.viscosity,
                self.shear,
                self.friction,
                self.diffusion,
                self.cooling,
                self.creep,
                self.yield_stress,
                s.barrier,
                s.transition,
                s.entropy,
                s.mobility,
            ]
            .iter()
            .all(|n| (0.0..=1e10).contains(n))
            || !(0.0..=1.0).contains(&law.binding)
            || !(0.0..=1.0).contains(&self.strain)
            || !(0.0..1.0).contains(&s.contrast)
        {
            return Err("invalid constitutive coefficients");
        }
        Ok(())
    }
}

impl Default for Constitution {
    fn default() -> Self {
        Self {
            internal: Law {
                bond_speed: 0.3,
                coupling: 0.4,
                ..Law::default()
            },
            mass: 4.,
            stiffness: 1.,
            strain: 1.,
            viscosity: 0.12,
            shear: 0.2,
            friction: 0.36,
            capacity: 1.,
            ambient: 1.,
            diffusion: 0.04,
            cooling: 0.05,
            creep: 0.07,
            yield_stress: 0.0001,
            structure: Structure {
                barrier: 0.0003,
                transition: 1.08,
                entropy: 0.0025,
                contrast: 0.55,
                mobility: 400.,
            },
        }
    }
}

/// Densities refer to the undeformed mesh. `rest[a]` belongs to the
/// positive link on axis a and is shared with its neighbour.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub site: Site,
    pub displacement: Vector,
    pub velocity: Vector,
    pub rest: Vector,
    /// Excess thermal energy density above the external bath.
    pub heat: f64,
    /// Fraction in the disordered, optically soft phase, in `[0,1]`.
    pub disorder: f64,
}

impl Cell {
    /// A uniform circular solution of the continuous equations at zero tilt.
    pub fn rotating(radius: f64, binding: f64) -> Result<Self> {
        let s = radius * radius;
        let frequency = (1. + binding * s * (3. * s - 4.)).sqrt();
        if !(radius > 0. && radius < 1e8 && (0.0..=1.0).contains(&binding) && frequency > 0.) {
            return Err("no circular orbit");
        }
        Ok(Self {
            site: Site {
                q: [radius, 0., 0.],
                p: [0., radius * frequency, 0.],
                ..Site::default()
            },
            ..Self::default()
        })
    }

    /// Turn tangential velocity towards the internal axis. An external
    /// torque provides the action, but no kinetic energy or optical waveform.
    pub fn tip(&mut self, angle: f64) -> Result<()> {
        let [x, y, _] = self.site.q;
        let radius = x.hypot(y);
        if !(radius > 0. && radius.is_finite() && angle.is_finite()) {
            return Err("cannot tip an unresolved dial");
        }
        let [a, b] = [-y / radius, x / radius];
        let [px, py, pz] = self.site.p;
        let tangent = px * a + py * b;
        let (sin, cos) = angle.sin_cos();
        let delta = (cos - 1.) * tangent - sin * pz;
        self.site.p = [px + a * delta, py + b * delta, sin * tangent + cos * pz];
        Ok(())
    }

    pub fn temperature(&self, law: Constitution) -> f64 {
        law.ambient + self.heat / law.capacity
    }

    pub fn optical_coordinate(&self, law: Constitution) -> f64 {
        let [x, y, z] = self.site.q;
        self.site.w - law.internal.coupling * z * (x * x + y * y)
    }

    fn validate(&self, law: Constitution) -> Result<()> {
        let s = self.site;
        if !s
            .q
            .into_iter()
            .chain(s.p)
            .chain([s.w, s.rate, self.heat])
            .chain(self.displacement)
            .chain(self.velocity)
            .chain(self.rest)
            .all(|x| x.abs() < 1e20)
            || !(0.0..=1.0).contains(&self.disorder)
            || self.temperature(law) <= 1e-8
        {
            return Err("nonphysical material state");
        }
        Ok(())
    }
}

/// Integrated densities. `bath` is cumulative heat *exported*, signed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Balance {
    pub internal: f64,
    pub light: f64,
    pub motion: f64,
    pub structure: f64,
    pub heat: f64,
    pub bath: f64,
    pub spin: f64,
    pub momentum: Vector,
    /// Includes the bath at its fixed temperature.
    pub entropy: f64,
}

impl Balance {
    /// Includes the change of energy of the bath.
    pub fn energy(self) -> f64 {
        self.internal + self.light + self.motion + self.structure + self.heat + self.bath
    }
}

/// Axes grow from x (fastest) to z, with unused trailing axes set to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mesh {
    shape: Index,
    h: f64,
    dim: usize,
    count: usize,
}

impl Mesh {
    fn new(shape: Index, h: f64) -> Result<Self> {
        let dim = shape.iter().take_while(|&&n| n >= 3).count();
        let count = shape
            .into_iter()
            .try_fold(1usize, usize::checked_mul)
            .ok_or("mesh overflow")?;
        if dim == 0
            || shape[dim..].iter().any(|&n| n != 1)
            || !(1e-10..=1e10).contains(&h)
            || count > isize::MAX as usize / size_of::<Cell>()
        {
            return Err("invalid mesh");
        }
        Ok(Self {
            shape,
            h,
            dim,
            count,
        })
    }

    fn index(self, [x, y, z]: Index) -> Option<usize> {
        let [nx, ny, nz] = self.shape;
        (x < nx && y < ny && z < nz).then(|| x + nx * (y + ny * z))
    }

    fn position(self, i: usize) -> Index {
        let [nx, ny, _] = self.shape;
        [i % nx, i / nx % ny, i / nx / ny]
    }

    fn neighbours(self, i: usize) -> [[usize; 2]; 3] {
        let mut stride = 1;
        std::array::from_fn(|a| {
            let size = self.shape[a];
            let row = i / stride % size;
            let wrap = (size - 1) * stride;
            let prev = if row == 0 { i + wrap } else { i - stride };
            let next = if row + 1 == size {
                i - wrap
            } else {
                i + stride
            };
            stride *= size;
            [prev, next]
        })
    }

    fn measure(self) -> f64 {
        self.h.powi(self.dim as i32)
    }
}

fn buffer(count: usize) -> Result<Vec<Cell>> {
    let mut cells = Vec::new();
    cells
        .try_reserve_exact(count)
        .map_err(|_| "mesh too large")?;
    cells.resize(count, Cell::default());
    Ok(cells)
}

/// Periodic universe, with double buffering for atomic updates. Scratch
/// arrays are overwritten before use and have no effect on later dynamics.
#[derive(Clone)]
pub struct World {
    mesh: Mesh,
    law: Constitution,
    cells: Vec<Cell>,
    half: Vec<Cell>,
    next: Vec<Cell>,
    bath: f64,
    time: f64,
}

impl World {
    pub fn new(
        shape: Index,
        h: f64,
        law: Constitution,
        mut init: impl FnMut(Index) -> Cell,
    ) -> Result<Self> {
        let mesh = Mesh::new(shape, h)?;
        law.validate()?;
        let mut cells = buffer(mesh.count)?;
        for (i, c) in cells.iter_mut().enumerate() {
            *c = init(mesh.position(i));
        }
        dynamics::validate(mesh, law, &cells)?;
        Ok(Self {
            mesh,
            law,
            cells,
            half: buffer(mesh.count)?,
            next: buffer(mesh.count)?,
            bath: 0.,
            time: 0.,
        })
    }

    /// Read-only laboratory samples, x varying fastest.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    pub fn shape(&self) -> Index {
        self.mesh.shape
    }
    pub fn spacing(&self) -> f64 {
        self.mesh.h
    }
    pub fn law(&self) -> Constitution {
        self.law
    }
    pub fn time(&self) -> f64 {
        self.time
    }
    pub fn at(&self, point: Index) -> Option<&Cell> {
        self.mesh.index(point).map(|i| &self.cells[i])
    }

    /// Current unwrapped position of a material label. A uniform shift
    /// transports both the wave and any dial carried by this element.
    pub fn position(&self, point: Index) -> Option<Vector> {
        let c = self.at(point)?;
        Some(std::array::from_fn(|i| {
            point[i] as f64 * self.mesh.h + c.displacement[i]
        }))
    }

    /// A laboratory intervention. Applies all local changes or none.
    /// The caller is responsible for work and torque across this boundary.
    pub fn intervene(&mut self, mut f: impl FnMut(Index, &mut Cell) -> Result<()>) -> Result<()> {
        self.next.copy_from_slice(&self.cells);
        for (i, cell) in self.next.iter_mut().enumerate() {
            f(self.mesh.position(i), cell)?;
        }
        dynamics::validate(self.mesh, self.law, &self.next)?;
        std::mem::swap(&mut self.cells, &mut self.next);
        Ok(())
    }

    /// External heat per reference volume. Evolution, if any, is separate.
    pub fn add_heat(&mut self, density: f64) -> Result<()> {
        self.intervene(|_, c| {
            c.heat += density;
            Ok(())
        })
    }

    /// Each step commits separately. A rejected step leaves the last good
    /// state, including the bath and laboratory time, intact.
    pub fn advance(&mut self, steps: usize, dt: f64) -> Result<()> {
        self.advance_with(steps, dt, Amplifier::OFF)
    }

    /// As [World::advance], with an identical actuator at each point.
    /// Each actuator sees only its local q and p after the free step.
    pub fn advance_with(&mut self, steps: usize, dt: f64, drive: Amplifier) -> Result<()> {
        for _ in 0..steps {
            self.step_with(dt, drive)?;
        }
        Ok(())
    }
}
