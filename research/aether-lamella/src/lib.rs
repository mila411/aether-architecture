#![forbid(unsafe_code)]
//! Lamella. A deformable friction layer and a paid differential reading.
//! All spring origins move. A travelling pair can load the skin regardless
//! of whether either old hand carries a mark.
pub mod bench;
pub mod bridge;
pub mod cases;
mod return_map;
mod road;
pub mod trace;
pub mod world;
use aether_harp::Result;
pub use aether_stylus::bench::{rate, MARK, MESHES};
use aether_stylus::circuit::grid;
pub use aether_stylus::ring::Launch;
use aether_trestle::Mount;
use return_map::{Map, Step};

type V = [f64; 3];
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pickup {
    /// Measures S relative to P. This is entirely elastic over an
    /// interval with no slip, up to a constant plastic offset.
    Face,
    /// Measures the bond D minus S even during slip.
    Bond,
}
impl Pickup {
    pub fn weights(self) -> V {
        match self {
            Self::Face => [0., 0., 1.],
            Self::Bond => [0., 1., -1.],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// Material index on the level road in Stylus.
    pub row: usize,
    /// Fraction of D that becomes S.
    pub share: f64,
    pub bond: f64,
    pub viscosity: f64,
    pub shear: f64,
    /// Scale the surface yield force of the original detector.
    pub strength: f64,
    /// Reciprocal stiffness of the combined H and R catch. Zero
    /// reproduces their old ideal dry constraint as a control.
    pub hand_compliance: f64,
    pub pickup: Pickup,
}
impl Default for Surface {
    fn default() -> Self {
        Self {
            row: 3327,
            share: 0.25,
            bond: 64.,
            viscosity: 0.25,
            shear: 64.,
            strength: 1.,
            hand_compliance: 0.,
            pickup: Pickup::Face,
        }
    }
}

/// H and R are identical on the level road. They start together, see
/// half the same stop force and stay together. X is their centre.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub surface: Surface,
    /// X (H and R together), detector core, surface, remaining foot.
    pub mass: [f64; 4],
    pub stiffness: [f64; 2],
    pub limit: [f64; 2],
    pub jaw: f64,
    pub play: f64,
}
impl Material {
    pub fn new(base: Mount, surface: Surface) -> Result<Self> {
        let m = grid(surface.row)?;
        let c = base.pair;
        if c.mass[0] != c.mass[1]
            || c.spring[0] != c.spring[1]
            || c.drag[0] != c.drag[1]
            || ![c.mass[0], base.foot, c.spring[0], c.drag[0]]
                .iter()
                .all(|v| (1e-10..=512.).contains(v))
            || !(1. / 64. ..=63. / 64.).contains(&surface.share)
            || !(0.015625..=65536.).contains(&surface.bond)
            || !(0.015625..=65536.).contains(&surface.shear)
            || !(0. ..=64.).contains(&surface.viscosity)
            || !(0. ..=64.).contains(&surface.hand_compliance)
            || !(1. / 32. ..=64.).contains(&surface.strength)
            || base.foot - m.mass < 1. / 65536.
        {
            return Err("incompatible level surface");
        }
        let skin = m.mass * surface.share;
        Ok(Self {
            surface,
            mass: [2. * c.mass[0], m.mass - skin, skin, base.foot - m.mass],
            stiffness: [2. * c.spring[0], m.spring],
            limit: [2. * c.drag[0], m.drag * MARK * surface.strength],
            jaw: m.stop,
            play: m.play * MARK,
        })
    }
    pub fn compliance(self) -> [f64; 2] {
        [self.surface.hand_compliance, 1. / self.surface.shear]
    }
    pub fn jaw_extension(self, r: f64) -> f64 {
        r - r.clamp(-self.play, self.play)
    }
    pub fn energy(self, s: State) -> f64 {
        self.about(s, 0.)
    }
    pub fn about(self, s: State, u: f64) -> f64 {
        let [x, d, y] = s.y;
        let k = self.stiffness;
        let mut total = k[0] * x * x
            + k[1] * d * d
            + self.surface.bond * (d - y).powi(2)
            + self.jaw * self.jaw_extension(x - d).powi(2);
        for (m, v) in self.mass.into_iter().zip(s.v) {
            total += m * (v - u).powi(2)
        }
        for (e, c) in s.elastic.into_iter().zip(self.compliance()) {
            if c > 0. {
                total += e * e / c;
            }
        }
        0.5 * total
    }
    pub fn momentum(self, s: State) -> f64 {
        self.mass.into_iter().zip(s.v).map(|(m, v)| m * v).sum()
    }
    fn spring(self, y: V) -> V {
        let b = self.surface.bond * (y[1] - y[2]);
        [self.stiffness[0] * y[0], self.stiffness[1] * y[1] + b, -b]
    }
}

/// Strains and velocities are the only evolving state at C. The permanent
/// offsets are y[0]-elastic[0] and y[2]-elastic[1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub y: V,
    pub v: [f64; 4],
    pub elastic: [f64; 2],
}
impl State {
    pub fn set(self) -> f64 {
        self.y[2] - self.elastic[1]
    }
    pub fn bond(self) -> f64 {
        self.y[1] - self.y[2]
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Payment {
    pub foot_out: f64,
    pub pair_out: f64,
    pub jaw: f64,
    /// Recoverable tangential tractions and actual signed slip.
    pub force: [f64; 2],
    pub slip: [f64; 2],
    pub heat: [f64; 2],
    pub viscous: f64,
    pub terminal: f64,
    pub inertia: f64,
    pub return_loss: f64,
    pub foot_work: f64,
    pub pair_work: f64,
    pub residual: f64,
    pub impulse_error: f64,
}
impl Payment {
    pub fn losses(self) -> f64 {
        self.heat.iter().sum::<f64>()
            + self.viscous
            + self.terminal
            + self.inertia
            + self.return_loss
    }
    pub fn moving(self) -> bool {
        self.slip[1] != 0.
    }
}

#[derive(Clone, Debug)]
pub struct Joint {
    mat: Material,
    h: f64,
    z: f64,
    wire: f64,
    total: f64,
    free: Map,
    pressed: Map,
}
impl Joint {
    pub fn new(base: Mount, surface: Surface, q: usize, z: f64, wire: f64) -> Result<Self> {
        let m = Material::new(base, surface)?;
        let h = 1. / rate(q)? as f64;
        if ![z, wire].iter().all(|v| (0. ..=256.).contains(v)) {
            return Err("impedance");
        }
        let total = m.mass.iter().sum::<f64>() + 0.5 * h * z;
        let t = surface.pickup.weights();
        let make = |stop: f64| {
            let a = std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    let diag = if i == j {
                        m.mass[i] + 0.5 * h * h * m.stiffness.get(i).copied().unwrap_or(0.)
                    } else {
                        0.
                    };
                    let b = [0., 1., -1.];
                    let n = [1., -1., 0.];
                    diag - m.mass[i] * m.mass[j] / total
                        + h * (surface.viscosity + 0.5 * h * surface.bond) * b[i] * b[j]
                        + 0.5 * h * h * stop * n[i] * n[j]
                        + 0.5 * h * wire * t[i] * t[j]
                })
            });
            Map::new(a, m.compliance(), m.limit, h)
        };
        Ok(Self {
            mat: m,
            h,
            z,
            wire,
            total,
            free: make(0.),
            pressed: make(m.jaw),
        })
    }
    pub fn material(&self) -> Material {
        self.mat
    }
    // The secant of the potential pays for the exact change on steps
    // entering or leaving free play. Solve a scalar monotone equation
    // only on a crossing.
    fn contact(&self, p: V, r: f64, e: [f64; 2]) -> (Step, f64) {
        let h = self.h;
        let scale = h * self.mat.jaw;
        let a = self.mat.jaw_extension(r);
        let force = |s: Step| {
            let dv = h * (s.w[0] - s.w[1]);
            let b = self.mat.jaw_extension(r + dv);
            if a == 0. && b == 0. {
                0.
            } else if a * b > 0. {
                0.5 * scale * (a + b)
            } else {
                0.5 * scale * (a + b) * ((b - a) / dv)
            }
        };
        let shifted = |j| [p[0] - j, p[1] + j, p[2]];
        if a != 0. {
            let s = self.pressed.solve(shifted(scale * a), e);
            let b = self.mat.jaw_extension(r + h * (s.w[0] - s.w[1]));
            if a * b > 0. {
                return (s, 0.5 * scale * (a + b));
            }
        }
        let s = self.free.solve(p, e);
        let f = force(s);
        if f == 0. {
            return (s, 0.);
        }
        let (mut l, mut u) = (f.min(0.), f.max(0.));
        for _ in 0..64 {
            let j = 0.5 * (l + u);
            let w = self.free.solve(shifted(j), e);
            let term = force(w);
            if j == l || j == u || term == j {
                return (w, j);
            }
            if term > j {
                l = j
            } else {
                u = j
            }
        }
        let j = 0.5 * (l + u);
        (self.free.solve(shifted(j), e), j)
    }
    pub fn advance(&self, s: &mut State, foot: f64, pair: f64) -> Result<Payment> {
        let (m, h) = (self.mat, self.h);
        let t = m.surface.pickup.weights();
        let mut b = Payment::default();
        let old = *s;
        let u = old.v[3];
        let mass = [m.mass[0], m.mass[1], m.mass[2]];
        let p: V = std::array::from_fn(|i| mass[i] * (old.v[i] - u));
        let common = p.iter().sum::<f64>() + h * self.z * (foot - 0.5 * u);
        let spring = m.spring(old.y);
        let rhs = std::array::from_fn(|i| {
            p[i] - mass[i] * common / self.total - h * spring[i] + 2. * h * self.wire * pair * t[i]
        });
        let (sol, j) = self.contact(rhs, old.y[0] - old.y[1], old.elastic.map(|e| e / h));
        b.jaw = j;
        let w = sol.w;
        let v = u + (common - dot(mass, w)) / self.total;
        let mut new = State {
            v: [v + w[0], v + w[1], v + w[2], v],
            y: std::array::from_fn(|i| old.y[i] + h * w[i]),
            ..State::default()
        };
        for (k, i) in [0, 2].into_iter().enumerate() {
            let c = m.compliance()[k];
            let value = sol.j[k] / h;
            b.force[k] = value;
            let trial = old.elastic[k] + h * w[i];
            new.elastic[k] = if sol.sliding[k] {
                let held = c * value;
                let slip = trial - held;
                if value * slip < -1e-26 {
                    return Err("plastic sign");
                }
                b.slip[k] = slip;
                b.heat[k] = m.limit[k] * slip.abs();
                held
            } else {
                trial
            };
            if c > 0. {
                b.return_loss += 0.5 * (new.elastic[k] - old.elastic[k]).powi(2) / c;
            }
            if !(value.abs() <= m.limit[k] + 1e-16 && (new.elastic[k] - c * value).abs() < 1e-15) {
                return Err("return map");
            }
        }
        b.foot_out = 0.5 * v;
        b.pair_out = if self.wire == 0. {
            0.
        } else {
            0.5 * dot(t, w) - pair
        };
        let kick = h * self.z * (foot - b.foot_out);
        let load = h * self.wire * (pair - b.pair_out);
        b.foot_work = h * self.z * (foot * foot - b.foot_out * b.foot_out);
        b.pair_work = 2. * h * self.wire * (pair * pair - b.pair_out * b.pair_out);
        b.terminal = h * self.z * (foot - b.foot_out).powi(2);
        let drag = h * m.surface.viscosity * (w[1] - w[2]);
        b.viscous = drag * (w[1] - w[2]);
        let f = m.spring(std::array::from_fn(|i| old.y[i] + 0.5 * h * w[i]));
        let pulls = [
            h * f[0] + sol.j[0] + j,
            h * f[1] + drag - j - t[1] * load,
            h * f[2] - drag + sol.j[1] - t[2] * load,
        ];
        let forces = [
            -pulls[0],
            -pulls[1],
            -pulls[2],
            kick + pulls.iter().sum::<f64>(),
        ];
        for (i, expected) in forces.into_iter().enumerate() {
            let delta = new.v[i] - old.v[i];
            b.inertia += 0.5 * m.mass[i] * delta * delta;
            b.impulse_error = b.impulse_error.max((expected - m.mass[i] * delta).abs());
        }
        b.residual = m.energy(new) - m.energy(old) + b.losses() - b.foot_work - b.pair_work;
        if !(b.residual.abs() < 1e-17 && b.impulse_error < 1e-14) {
            return Err("surface balance");
        }
        *s = new;
        Ok(b)
    }
}
