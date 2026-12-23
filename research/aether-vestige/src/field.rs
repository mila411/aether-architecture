//! Mechanical law and static bonds. No time parameter or saved turn.
use crate::{Law, Light, Rotor};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub const WIDTH: usize = 24;
pub const DEPTH: usize = 49;

pub fn start() -> Rotor {
    Rotor {
        q: FRAC_PI_2,
        p: -2.,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub law: Law,
    /// Fraction of energy above the barrier taken on passing the crest.
    pub load: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            law: Law {
                exposure: 0.125,
                ..Law::default()
            },
            load: 0.,
        }
    }
}

/// An isolated output. Its sign selects one of two loads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash {
    pub port: i8,
    pub work: f64,
}

/// Ephemeral quantities for the external bench. Nothing here is fed back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meeting {
    pub before: Rotor,
    pub rays: Light,
    pub out: Light,
    pub after: Rotor,
    pub arc: f64,
    pub crest: i8,
    pub paid: f64,
}
impl Meeting {
    pub fn flash(self) -> Option<Flash> {
        (self.paid > 0.).then_some(Flash {
            port: self.crest,
            work: self.paid,
        })
    }
}

/// Contact phase belongs to [-π, π). Only a single free flight has an
/// unwrapped displacement. Resolve more finely if one flight can lap.
impl Material {
    pub fn validate(self) {
        self.law.validate();
        assert!((0.0..=1.).contains(&self.load));
    }

    pub fn meet(self, m: Rotor, rays: Light) -> Meeting {
        self.resolved(m, rays).expect("unresolved turn")
    }

    /// Reject any flight that might contain a complete turn.
    pub fn resolved(self, m: Rotor, rays: Light) -> Option<Meeting> {
        let c = self.law.meet(m, rays);
        let mut after = c.after;
        let arc = after.q - m.q;
        if !arc.is_finite() || arc.abs() >= TAU {
            return None;
        }
        let crest = if after.q >= PI {
            1
        } else if after.q < -PI {
            -1
        } else {
            0
        };
        let mut paid = 0.;
        if crest != 0 {
            after.q -= f64::from(crest) * TAU;
            let excess = self.law.energy(after) - self.law.stiffness;
            if self.load > 0. && excess > 0. {
                paid = self.load * excess;
                // The coast is over. Withdraw kinetic energy now. All
                // potential energies are bounded by the crest height.
                let remains = after.p * after.p - paid;
                assert!(remains >= -8. * f64::EPSILON * self.law.energy(after));
                after.p = remains.max(0.).sqrt().copysign(after.p);
            }
        }
        Some(Meeting {
            before: m,
            rays,
            out: c.out,
            after,
            arc,
            crest,
            paid,
        })
    }
}

/// One permutation per direction. All indices belong to the transport,
/// never to a contact or a flash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wiring {
    Ring,
    Advance,
    Reciprocal,
    /// Exchange both incoming channels at two sites of the advancing stack.
    Splice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bonds {
    pub width: usize,
    pub depth: usize,
    pub wiring: Wiring,
}
impl Bonds {
    pub fn stack(wiring: Wiring) -> Self {
        Self {
            width: WIDTH,
            depth: DEPTH,
            wiring,
        }
    }
    pub fn index(self, layer: usize, site: usize) -> usize {
        assert!(layer < self.depth && site < self.width);
        layer * self.width + site
    }
    pub fn receivers(self, i: usize) -> (usize, usize) {
        let (layer, x) = (i / self.width, i % self.width);
        let ahead = (layer + 1) % self.depth;
        let right = (x + 1) % self.width;
        let left = (x + self.width - 1) % self.width;
        let crossed = |site| {
            let other = self.depth / 2;
            if site == 0 && (ahead == 0 || ahead == other) {
                other - ahead
            } else {
                ahead
            }
        };
        let (a, b) = match self.wiring {
            Wiring::Ring => (layer, layer),
            Wiring::Advance => (ahead, ahead),
            Wiring::Splice => (crossed(right), crossed(left)),
            Wiring::Reciprocal => (ahead, (layer + self.depth - 1) % self.depth),
        };
        (self.index(a, right), self.index(b, left))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct World {
    pub material: Material,
    pub bonds: Bonds,
    motion: Vec<Rotor>,
    arriving: Vec<Light>,
}
impl World {
    pub fn dark(bonds: Bonds, material: Material) -> Self {
        material.validate();
        assert!(bonds.width >= 3 && bonds.depth > 0);
        let n = bonds.width.checked_mul(bonds.depth).unwrap();
        Self {
            material,
            bonds,
            motion: vec![Rotor::default(); n],
            arriving: vec![Light::DARK; n],
        }
    }
    pub fn uniform(bonds: Bonds, material: Material, seed: Rotor) -> Self {
        let mut world = Self::dark(bonds, material);
        for layer in 0..bonds.depth {
            world.replace(bonds.index(layer, 0), seed);
        }
        world
    }
    pub fn motion(&self) -> &[Rotor] {
        &self.motion
    }
    pub fn rays(&self) -> &[Light] {
        &self.arriving
    }
    pub fn energy(&self) -> f64 {
        self.motion
            .iter()
            .zip(&self.arriving)
            .map(|(&m, &l)| self.material.law.energy(m) + l.energy())
            .sum()
    }

    /// Tests of cause on copies. Signed energy supplied to the medium.
    pub fn replace(&mut self, i: usize, m: Rotor) -> f64 {
        assert!((-PI..PI).contains(&m.q) && m.p.is_finite());
        let prior = std::mem::replace(&mut self.motion[i], m);
        self.material.law.energy(m) - self.material.law.energy(prior)
    }
    pub fn illuminate(&mut self, i: usize, light: Light) -> f64 {
        assert!(light.energy().is_finite());
        let prior = std::mem::replace(&mut self.arriving[i], light);
        light.energy() - prior.energy()
    }
    /// Catch only the departing pair from i after a step.
    pub fn collect(&mut self, i: usize) -> f64 {
        let (a, b) = self.bonds.receivers(i);
        Light::new(
            std::mem::take(&mut self.arriving[a].a),
            std::mem::take(&mut self.arriving[b].b),
        )
        .energy()
    }

    /// Run without a witness. Escaping work is absorbed outside.
    pub fn drift(&mut self) {
        self.inspect(false, |_, _| {});
    }

    /// A local consumer receives only work that has left the medium.
    /// The instrument cable is fixed. No site number reaches the consumer.
    pub fn port(&mut self, tap: usize) -> Option<Flash> {
        assert!(tap < self.motion.len());
        let mut result = None;
        self.inspect(false, |i, m| {
            if i == tap {
                result = m.flash()
            }
        });
        result
    }

    /// The bench has no way to return a decision to this update.
    pub fn inspect(&mut self, reverse: bool, mut audit: impl FnMut(usize, Meeting)) {
        let mut incoming = vec![Light::DARK; self.arriving.len()];
        for j in 0..self.motion.len() {
            let i = if reverse {
                self.motion.len() - 1 - j
            } else {
                j
            };
            let hit = self.material.meet(self.motion[i], self.arriving[i]);
            self.motion[i] = hit.after;
            let (a, b) = self.bonds.receivers(i);
            incoming[a].a = hit.out.a;
            incoming[b].b = hit.out.b;
            audit(i, hit);
        }
        self.arriving = incoming;
    }
}
