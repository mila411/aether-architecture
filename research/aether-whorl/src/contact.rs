//! Two unit-impedance guides, each terminated by a massless slide working
//! against unit radial resistance on the same rotor. No clock is attached.
use crate::{Pair, Result};

pub const INERTIA: f64 = 0.07;

#[derive(Clone, Copy, Debug)]
pub struct Mount {
    inertia: f64,
    lever: f64,
    locked: bool,
}
impl Mount {
    pub const FREE: Self = Self {
        inertia: INERTIA,
        lever: 0.,
        locked: false,
    };
    pub const LOCKED: Self = Self {
        locked: true,
        ..Self::FREE
    };
    /// An optional third, empty guide at fixed radius takes away spin.
    pub fn new(inertia: f64, lever: f64) -> Result<Self> {
        if !(0.01..=10.).contains(&inertia) || !(0.0..=1.).contains(&lever) {
            return Err("unsupported inertia or witness radius");
        }
        Ok(Self {
            inertia,
            lever,
            locked: false,
        })
    }
    pub fn inertia(self) -> f64 {
        self.inertia
    }
    pub fn lever(self) -> f64 {
        self.lever
    }
    pub fn locked(self) -> bool {
        self.locked
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Contact {
    /// Signed velocities of the two radial loads.
    pub radial: Pair,
    /// Signed outgoing velocities along each positive tangent.
    pub exit: Pair,
    /// Tangential velocity leaving on the optional guide.
    pub witness: f64,
    /// Total applied moment, including the optional guide.
    pub torque: f64,
}
impl Contact {
    /// Joint access to local radial and tangential amplitudes. Report
    /// missing evidence at the pivot or below the declared resolution.
    pub fn infer_spin(self, q: Pair, min_radius: f64) -> Result<Option<f64>> {
        let r2 = q.norm2();
        if !r2.is_finite()
            || !self.radial.finite()
            || !self.exit.finite()
            || !min_radius.is_finite()
            || min_radius < 0.
        {
            return Err("invalid readout");
        }
        if r2.sqrt() <= min_radius {
            return Ok(None);
        }
        let spin = q.dot(self.exit - self.radial.turn()) / r2;
        if !spin.is_finite() {
            return Err("unresolved spin");
        }
        Ok(Some(spin))
    }
}

/// The only state entering the contact law.
#[derive(Clone, Copy, Default, Debug)]
pub struct Motion {
    pub q: Pair,
    pub angle: f64,
    pub spin: f64,
}
impl Motion {
    pub fn meet(self, mount: Mount, f: Pair) -> Contact {
        let z = f.rotate(-self.angle);
        let exit = self.q * self.spin + z.turn();
        let witness = mount.lever * self.spin;
        Contact {
            radial: z,
            exit,
            witness,
            torque: self.q.dot(z.turn() * (-1.) - exit) - mount.lever * witness,
        }
    }
    fn endpoints(self) -> [Pair; 2] {
        let n = Pair::axis(self.angle);
        [n * self.q.0, n.turn() * self.q.1]
    }
}

/// Integrals for an outside audit. The mixed and separate records are
/// two accounts of the *same* departures. Never add them together.
#[derive(Clone, Copy, Default, Debug)]
pub struct Ledger {
    pub incident: f64,
    pub work: Pair,
    pub separate: Pair,
    pub mixed: Pair,
    pub witness: f64,
    pub incoming: Pair,
    pub incoming_moment: f64,
    pub outgoing_moment: f64,
    pub support: f64,
}

#[derive(Clone, Copy, Default, Debug)]
struct State {
    motion: Motion,
    ledger: Ledger,
}
impl State {
    fn add(self, d: Self, h: f64) -> Self {
        let (m, n) = (self.motion, d.motion);
        let (a, b) = (self.ledger, d.ledger);
        Self {
            motion: Motion {
                q: m.q + n.q * h,
                angle: m.angle + n.angle * h,
                spin: m.spin + n.spin * h,
            },
            ledger: Ledger {
                incident: a.incident + b.incident * h,
                work: a.work + b.work * h,
                separate: a.separate + b.separate * h,
                mixed: a.mixed + b.mixed * h,
                witness: a.witness + b.witness * h,
                incoming: a.incoming + b.incoming * h,
                incoming_moment: a.incoming_moment + b.incoming_moment * h,
                outgoing_moment: a.outgoing_moment + b.outgoing_moment * h,
                support: a.support + b.support * h,
            },
        }
    }
    fn rate(self, mount: Mount, f: Pair) -> Self {
        let m = self.motion;
        let c = m.meet(mount, f);
        let a = self.ledger.incoming;
        let [b, d] = m.endpoints();
        let n = Pair::axis(m.angle);
        let out_b = n.turn() * c.exit.0;
        let out_c = n * (-c.exit.1);
        Self {
            motion: Motion {
                q: c.radial,
                angle: m.spin,
                spin: if mount.locked {
                    0.
                } else {
                    c.torque / mount.inertia
                },
            },
            ledger: Ledger {
                incident: 2. * f.norm2(),
                work: c.radial.squared(),
                separate: c.exit.squared(),
                mixed: c.exit.mix().squared(),
                witness: c.witness.powi(2),
                incoming: f,
                incoming_moment: 2. * a.area(f),
                outgoing_moment: (b - a).area(out_b) + (d - a).area(out_c),
                support: if mount.locked { c.torque } else { 0. },
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rotor {
    mount: Mount,
    birth_heading: f64,
    state: State,
}
impl Rotor {
    /// All ordinary trials start with both slides at the pivot, empty
    /// loads and zero angular momentum. Heading selects laboratory axes.
    pub fn rest(mount: Mount, heading: f64) -> Result<Self> {
        if !heading.is_finite() || heading.abs() > 10. {
            return Err("invalid heading");
        }
        let mut state = State::default();
        state.motion.angle = heading;
        Ok(Self {
            mount,
            birth_heading: heading,
            state,
        })
    }
    pub fn mount(self) -> Mount {
        self.mount
    }
    pub fn motion(self) -> Motion {
        self.state.motion
    }
    pub fn ledger(self) -> Ledger {
        self.state.ledger
    }
    pub fn contact(self, f: Pair) -> Contact {
        self.motion().meet(self.mount, f)
    }
    pub fn kinetic(self) -> f64 {
        0.5 * self.mount.inertia * self.motion().spin.powi(2)
    }
    pub fn energy_error(self) -> f64 {
        let a = self.ledger();
        a.incident - (self.kinetic() + a.work.sum() + a.separate.sum() + a.witness)
    }
    /// The two travelling displacements overlap at each end. Keeping
    /// only the two pure travelling fluxes would lose their cross term.
    pub fn angular_error(self) -> f64 {
        let a = self.ledger();
        let m = self.motion();
        let [b, d] = m.endpoints();
        a.incoming_moment
            - a.outgoing_moment
            - a.incoming.area(b + d)
            - self.mount.lever.powi(2) * (m.angle - self.birth_heading)
            - a.support
            - self.mount.inertia * m.spin
    }
    /// Classical RK4 over one piece of the incident field. Endpoints at
    /// a discontinuity are one-sided. A rejected step changes nothing.
    pub fn advance(&mut self, h: f64, light: [Pair; 3]) -> Result<()> {
        if !(h > 0. && h <= 1. / 32.) || light.iter().any(|f| !f.finite() || f.norm2() > 100.) {
            return Err("invalid step or wave");
        }
        let y = self.state;
        let m = self.mount;
        let k1 = y.rate(m, light[0]);
        let k2 = y.add(k1, h / 2.).rate(m, light[1]);
        let k3 = y.add(k2, h / 2.).rate(m, light[1]);
        let k4 = y.add(k3, h).rate(m, light[2]);
        let next = y
            .add(k1, h / 6.)
            .add(k2, h / 3.)
            .add(k3, h / 3.)
            .add(k4, h / 6.);
        let r = Self {
            state: next,
            ..*self
        };
        if !r.energy_error().is_finite()
            || !r.angular_error().is_finite()
            || !next.ledger.mixed.finite()
            || (next.motion.q.norm2() + m.lever.powi(2)) * h > m.inertia
            || next.motion.spin.abs() * h > 0.25
        {
            return Err("unresolved contact, refine the step");
        }
        *self = r;
        Ok(())
    }
    /// All further departures for exactly zero incident field. No more
    /// radial work is possible. At zero coupling the flywheel coasts.
    pub fn tail(self) -> Result<Tail> {
        let q = self.motion().q;
        let w = self.mount.lever;
        let d = q.0.hypot(q.1).hypot(w);
        let k = self.kinetic();
        if d == 0. {
            return Ok(Tail {
                stored: k,
                ..Tail::default()
            });
        }
        if d < 1e-8 {
            // A rounding residual can unlock the entire flywheel if
            // allowed infinite time. Never snap it to a physical zero.
            return Err("unresolved radius, do not extrapolate");
        }
        let unit = Pair(q.0 / d, q.1 / d);
        Ok(Tail {
            separate: unit.squared() * k,
            mixed: unit.mix().squared() * k,
            witness: k * (w / d).powi(2),
            stored: 0.,
        })
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Tail {
    pub separate: Pair,
    pub mixed: Pair,
    pub witness: f64,
    pub stored: f64,
}
