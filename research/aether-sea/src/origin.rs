//! Encounters before a space. No grain holds a position, a separation, a
//! list of possible neighbours or a reading of an external clock.
//!
//! This is a reduced hypothesis, separate from [crate::strand]. It keeps
//! the internal angular momentum of [crate::Turn] and weak optical fields.
//! An opportunity for contact remains a primitive. The laboratory supplies
//! two handles. Only the endpoints can accept the offer or change state.
//!
//! ```
//! use aether_sea::origin::{Cloud, Device, Rule};
//! let mut cloud = Cloud::new(3, 1, Rule::Bind)?;
//! assert_eq!(cloud.bonds().count(), 0);
//! let dark = [Device::Dark; 2];
//! assert!(cloud.meet([0, 1], dark)?.is_some());
//! assert!(cloud.meet([0, 2], dark)?.is_none());
//! assert_eq!(cloud.bonds().collect::<Vec<_>>(), [(0, 1, 1)]);
//! # Ok::<(), &'static str>(())
//! ```
use crate::{prepare::draw, Result, Turn};
use std::f64::consts::TAU;

mod light;
pub mod resonance;
use light::Optics;
pub use light::{Device, Exposure, Reading, Watch, PULSE};

// Shared by the hard-port control and the anonymous medium.
fn excite(a: f64, b: f64) -> [f64; 2] {
    let mean = (a + b) * 0.5;
    let half = (a - b) * 0.5;
    let kick = (half * half + 0.5).sqrt();
    [mean + kick, mean - kick]
}

fn rotation(spin: f64, load: f64) -> f64 {
    2. * (0.24 * load * spin).atan()
}

/// One unit at *each* endpoint provides 1/2 of a unit of energy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Store the encounter. Once a grain is spent it admits only known partners.
    Bind,
    /// Retain every association as in Bind, but admit strangers as well.
    Open,
    /// Same contacts and stored energy as Bind, but dissipate the spin work.
    Still,
    /// Discard every association and keep accepting strangers even when spent.
    Mix,
}

#[derive(Clone, Debug, PartialEq)]
struct Grain {
    free: u16,
    // In order of first contact, never sorted by external handle.
    ports: Vec<(usize, u16)>,
    spin: f64,
    angle: f64,
    // Local phase swept since saturation. Capped after two full turns.
    swept: f64,
    locked: f64,
    light: Optics,
}

impl Grain {
    fn partner(&self, peer: usize) -> Option<usize> {
        self.ports.iter().position(|&(id, _)| id == peer)
    }

    fn choose(&self, fraction: f64) -> Option<usize> {
        let sum = self.ports.iter().map(|p| p.1).sum::<u16>();
        let mut rank = (fraction * f64::from(sum)) as u16;
        for &(peer, weight) in &self.ports {
            if rank < weight {
                return Some(peer);
            }
            rank -= weight;
        }
        self.ports.last().map(|p| p.0)
    }

    fn capture(&mut self, peer: usize, port: Option<usize>, rule: Rule) {
        self.free -= 1;
        self.light.fuel += 0.125;
        if rule == Rule::Mix {
            self.light.heat += 0.125;
        } else {
            self.locked += 0.125;
            match port {
                Some(p) => self.ports[p].1 += 1,
                None => self.ports.push((peer, 1)),
            }
        }
        if rule == Rule::Still {
            self.light.heat += 0.25;
        }
    }

    fn awake(&self) -> bool {
        self.swept >= 2. * TAU
    }

    // An encounter rotates the hand. Bound the increment below half a
    // turn, even for an unusually fast rotor or a very thick bond.
    fn turn(&mut self, load: f64) -> bool {
        let arc = rotation(self.spin, load);
        self.angle = (self.angle + arc).rem_euclid(TAU);
        if self.free != 0 {
            return false;
        }
        self.swept += arc.abs();
        if self.swept >= 3. * TAU {
            self.swept -= TAU;
            return true;
        }
        false
    }

    fn interact(&mut self, device: Device, load: f64) -> (bool, Option<Exposure>) {
        let ready = self.awake();
        let crest = self.turn(load);
        let device = device.local(self.spin);
        self.light.sample(ready, device, self.spin);
        (crest, if crest { self.light.emit(device) } else { None })
    }
}

/// A lab record of one accepted contact. The two readings are in argument order.
/// There is no event serial number in this type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub captured: bool,
    /// Mechanical crests, including those with a closed shutter.
    pub crests: [bool; 2],
    pub flashes: [Option<Exposure>; 2],
}

/// Diagnostics only. Light entering a detector has already left the field.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Budget {
    pub free: f64,
    pub spin: f64,
    pub kinetic: f64,
    pub locked: f64,
    pub fuel: f64,
    pub field: f64,
    pub heat: f64,
}

impl Budget {
    pub fn total(self) -> f64 {
        self.free + self.kinetic + self.locked + self.fuel + self.field + self.heat
    }
}

/// Equality includes all optical, mechanical and stored contact state.
#[derive(Clone, Debug, PartialEq)]
pub struct Cloud {
    grains: Vec<Grain>,
    rule: Rule,
}

impl Cloud {
    pub fn new(count: usize, units: u16, rule: Rule) -> Result<Self> {
        if !(2..=65536).contains(&count) || !(1..=256).contains(&units) {
            return Err("expected 2..65536 grains and 1..256 free units per grain");
        }
        let grain = Grain {
            free: units,
            ports: Vec::new(),
            spin: 0.,
            angle: 0.,
            swept: 0.,
            locked: 0.,
            light: Optics::default(),
        };
        Ok(Self {
            grains: vec![grain; count],
            rule,
        })
    }

    pub fn count(&self) -> usize {
        self.grains.len()
    }

    /// Only associations that have formed, reported once for the laboratory.
    pub fn bonds(&self) -> impl Iterator<Item = (usize, usize, u16)> + '_ {
        self.grains.iter().enumerate().flat_map(|(i, g)| {
            g.ports
                .iter()
                .filter_map(move |&(j, w)| (i < j).then_some((i, j, w)))
        })
    }

    /// The exact plane rotor embedded in the old internal sphere. Its
    /// two coordinates are a phase, never a position.
    pub fn rotor(&self, id: usize) -> Option<Turn> {
        self.grains.get(id).map(|g| {
            let (y, x) = g.angle.sin_cos();
            Turn {
                n: [x, y, 0., 0., 0.],
                p: [-y * g.spin, x * g.spin, 0., 0., 0.],
            }
        })
    }

    pub fn awake(&self, id: usize) -> bool {
        self.grains.get(id).is_some_and(Grain::awake)
    }

    pub fn budget(&self) -> Budget {
        let mut b = Budget::default();
        for g in &self.grains {
            b.free += f64::from(g.free) * 0.5;
            b.spin += g.spin;
            b.kinetic += 0.5 * g.spin * g.spin;
            b.locked += g.locked;
            b.fuel += g.light.fuel;
            b.field += g.light.energy();
            b.heat += g.light.heat;
        }
        b
    }

    /// Diagnostic for the experimenter. With fewer than two unspent
    /// grains, no future opportunity can add or deepen a bond.
    pub fn settled(&self) -> bool {
        self.grains.iter().filter(|g| g.free > 0).nth(1).is_none()
    }

    /// Lift just the admission condition, preserving all mechanical and
    /// optical state. Useful for one counterfactual continuation.
    pub fn open(&mut self) -> Result {
        if self.rule != Rule::Bind {
            return Err("expected a binding cloud");
        }
        self.rule = Rule::Open;
        Ok(())
    }

    /// Optional external sampler. The first handle is uniform. With
    /// probability `recall` it retries a stored partner (by multiplicity)
    /// when possible. Otherwise the other handle is drawn uniformly among
    /// *all* other grains. This generator never advances a particle.
    pub fn offer(&self, seed: &mut u64, recall: f64) -> Result<[usize; 2]> {
        if !(0.0..=1.0).contains(&recall) {
            return Err("recall must be in [0,1]");
        }
        let n = self.count();
        let i = ((draw(seed) + 0.5) * n as f64) as usize;
        let retry = draw(seed) + 0.5 < recall;
        let pick = draw(seed) + 0.5;
        if retry {
            if let Some(peer) = self.grains[i].choose(pick) {
                return Ok([i, peer]);
            }
        }
        let j = (pick * (n - 1) as f64) as usize;
        Ok([i, j + usize::from(j >= i)])
    }

    /// Select a previously encountered partner using only this grain's
    /// internal phase. No external draw. The intervals on the dial follow
    /// first-contact order and are proportional to stored multiplicity.
    pub fn intent(&self, id: usize) -> Option<usize> {
        let g = self.grains.get(id)?;
        g.choose(g.angle / TAU)
    }

    /// Offer an ordered pair. An invalid or refused offer is an exact no-op.
    /// Device settings are local shutters and never affect eligibility or spin.
    pub fn meet(&mut self, pair: [usize; 2], devices: [Device; 2]) -> Result<Option<Contact>> {
        let [i, j] = pair;
        if i == j || i >= self.count() || j >= self.count() {
            return Err("expected two distinct handles in this cloud");
        }
        let (a, b) = if i < j {
            let (left, right) = self.grains.split_at_mut(j);
            (&mut left[i], &mut right[0])
        } else {
            let (left, right) = self.grains.split_at_mut(i);
            (&mut right[0], &mut left[j])
        };
        let port = a.partner(j);
        let captured = a.free > 0 && b.free > 0;
        if captured {
            a.capture(j, port, self.rule);
            b.capture(i, b.partner(i), self.rule);
            if self.rule != Rule::Still {
                // Keep J_i+J_j, add exactly 1/2 of kinetic energy to the pair.
                // The offer direction breaks the initial symmetry, not an ID.
                [a.spin, b.spin] = excite(a.spin, b.spin);
            }
        } else if port.is_none() && !matches!(self.rule, Rule::Mix | Rule::Open) {
            return Ok(None);
        }
        let weight = port.map(|p| a.ports[p].1).unwrap_or(1);
        let load = f64::from(weight).sqrt();
        light::exchange(&mut a.light, &mut b.light, load);
        let (ca, fa) = a.interact(devices[0], load);
        let (cb, fb) = b.interact(devices[1], load);
        Ok(Some(Contact {
            captured,
            crests: [ca, cb],
            flashes: [fa, fb],
        }))
    }
}
