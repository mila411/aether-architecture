//! A ring of light-sensitive material. The first three stations are physical
//! references, exposed along with the unknowns. No barriers between stations.
//! A reader arrives later with a weak lamp and a set of local dials.
//!
//! ```
//! use aether_optics::ether::recorder::{Recorder, Side, WRITE, READ, STEP, SETTLE};
//! let mut archive = Recorder::new(3)?;
//! archive.expose("101", WRITE)?;
//! archive.advance(SETTLE, STEP)?;
//! let answer = archive.read(Side::Left, READ)?;
//! assert_eq!(answer.symbols(), "101");
//! # Ok::<(), &'static str>(())
//! ```

mod eye;
pub use eye::{Reception, Trace, SAMPLES};

use super::{Cell, Constitution, Index, Result, World};
use eye::Eye;

/// Separation, in material sites. There is no partition at this interval.
pub const PERIOD: usize = 32;
pub const WRITE: f64 = 0.60;
pub const READ: f64 = 0.055;
pub const STEP: f64 = 1. / 12.;
pub const SETTLE: usize = 240 * 12;
const REFERENCES: &[u8; 3] = b".01";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// All persistent state resides in the world. Station locations and
/// reference order are conventions of the laboratory, not of the solver.
#[derive(Clone)]
pub struct Recorder {
    world: World,
}

impl Recorder {
    /// Use the coexistence temperature measured in the phase experiments.
    pub fn material() -> Constitution {
        let mut k = Constitution::default();
        k.ambient = k.structure.transition;
        k
    }

    pub fn new(slots: usize) -> Result<Self> {
        Self::with_material(slots, Self::material())
    }

    pub fn with_material(slots: usize, law: Constitution) -> Result<Self> {
        let n = slots
            .checked_add(REFERENCES.len())
            .and_then(|n| n.checked_mul(PERIOD))
            .ok_or("ring too large")?;
        if slots == 0 {
            return Err("empty recording");
        }
        let cell = Cell::rotating(1., law.internal.binding)?;
        Ok(Self {
            world: World::new([n, 1, 1], 1., law, |_| cell)?,
        })
    }

    pub fn resume(world: World) -> Result<Self> {
        let [n, y, z] = world.shape();
        if y != 1
            || z != 1
            || world.spacing() != 1.
            || n % PERIOD != 0
            || n / PERIOD <= REFERENCES.len()
        {
            return Err("incompatible recording geometry");
        }
        Ok(Self { world })
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn into_world(self) -> World {
        self.world
    }

    pub fn advance(&mut self, steps: usize, dt: f64) -> Result<()> {
        self.world.advance(steps, dt)
    }

    pub fn slots(&self) -> usize {
        self.world.shape()[0] / PERIOD - REFERENCES.len()
    }

    /// The two writers on either side of a meeting point receive equal
    /// rotations (`0`), opposite rotations (`1`), or no action (`.`).
    /// No light field, rest lengths, phase or temperature are assigned.
    pub fn expose(&mut self, word: &str, angle: f64) -> Result<()> {
        if word.len() != self.slots()
            || !word.bytes().all(|x| REFERENCES.contains(&x))
            || !angle.is_finite()
        {
            return Err("need one of . 0 1 at every station and a finite angle");
        }
        self.world.intervene(|[x, _, _], c| {
            let lane = x / PERIOD;
            let symbol = if lane < REFERENCES.len() {
                REFERENCES[lane]
            } else {
                word.as_bytes()[lane - REFERENCES.len()]
            };
            let offset = x % PERIOD;
            if symbol == b'.' || offset.abs_diff(PERIOD / 2) != 4 {
                return Ok(());
            }
            let sign = if offset > PERIOD / 2 && symbol == b'1' {
                -1.
            } else {
                1.
            };
            c.tip(sign * angle)
        })
    }

    /// External heat exchange, per unit volume, signed. Only the temperature
    /// changes here. A phase change, if any, must occur during evolution.
    pub fn heat(&mut self, density: f64) -> Result<()> {
        self.world.add_heat(density)
    }

    /// A lamp and an eye straddle every meeting point. Reading consumes
    /// rotations, scatters light and leaves the medium in the new state.
    pub fn read(&mut self, side: Side, angle: f64) -> Result<Reception> {
        self.read_with_step(side, angle, STEP)
    }

    /// An unresolved dial leaves a physical trace of the attempt. A
    /// numerical error rolls back the whole probe, including its torque.
    pub fn read_with_step(&mut self, side: Side, angle: f64, dt: f64) -> Result<Reception> {
        super::dynamics::Kernel::new(self.world.mesh, self.world.law, dt)?;
        let offset = match side {
            Side::Left => PERIOD / 2 - 1,
            Side::Right => PERIOD / 2 + 1,
        };
        let eye_at = |lane: usize| -> Index { [lane * PERIOD + PERIOD - offset, 0, 0] };
        let mut eyes = (0..self.slots() + REFERENCES.len())
            .map(|i| Eye::new(self.world.at(eye_at(i)).unwrap().site.q))
            .collect::<Vec<_>>();
        let mut world = self.world.clone();
        world.intervene(|[x, _, _], c| {
            if x % PERIOD == offset {
                c.tip(angle)?;
            }
            Ok(())
        })?;
        // A laboratory cutoff cannot supply an eye with a missing time.
        for _ in 0..4096 {
            world.step(dt)?;
            for (i, eye) in eyes.iter_mut().enumerate() {
                eye.sample(world.at(eye_at(i)).unwrap().site.q);
            }
            if eyes.iter().all(Eye::done) {
                break;
            }
        }
        self.world = world;
        Ok(Reception::from_eyes(eyes))
    }
}
