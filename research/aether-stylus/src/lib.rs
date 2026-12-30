#![forbid(unsafe_code)]
//! A stylus cut from a moving foot. Only differential motion, contact
//! forces and local incident waves enter the mechanical equations.
pub mod bench;
pub mod circuit;
pub mod optical;
pub mod relay;
pub mod ring;
mod solve;
pub mod twins;
pub mod wire;
use aether_harp::Result;
use aether_trestle::{Mount, Site};
use solve::{dot, Dry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tap {
    Hand,
    Ruler,
    Centre,
}
impl Tap {
    pub fn name(self) -> &'static str {
        match self {
            Self::Hand => "hand",
            Self::Ruler => "ruler",
            Self::Centre => "centre",
        }
    }
    fn normal(self) -> [f64; 3] {
        match self {
            Self::Hand => [1., 0., -1.],
            Self::Ruler => [0., 1., -1.],
            Self::Centre => [0.5, 0.5, -1.],
        }
    }
}

/// Distance and force in the original mechanical units. The centre
/// setting uses a massless equal-arm lever as a symmetry control.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reader {
    pub mass: f64,
    pub spring: f64,
    pub friction: f64,
    pub stiffness: f64,
    pub play: f64,
    pub offset: f64,
    pub tap: Tap,
}
impl Reader {
    fn excess(self, s: f64) -> f64 {
        s - s.clamp(-self.play, self.play)
    }
    pub fn reach(self, y: [f64; 3]) -> f64 {
        dot(self.tap.normal(), y) - self.offset
    }
    pub fn compression(self, s: &State) -> f64 {
        self.excess(self.reach(s.y))
    }
    pub fn stop_energy(self, s: &State) -> f64 {
        0.5 * self.stiffness * self.compression(s).powi(2)
    }
    /// Secant of the dead-zone spring potential, including partial
    /// contact on either side. Factor the difference of squares.
    fn force(self, x: f64, y: f64) -> f64 {
        let a = self.excess(x);
        let b = self.excess(y);
        let k = 0.5 * self.stiffness;
        if a == 0. && b == 0. {
            0.
        } else if (a > 0. && b > 0.) || (a < 0. && b < 0.) {
            k * (a + b)
        } else {
            k * (a + b) * (b - a) / (y - x)
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    /// Extensions of hand, ruler and detector from the moving foot.
    pub y: [f64; 3],
    /// Velocities of hand, ruler, detector and remaining foot.
    pub v: [f64; 4],
}
impl State {
    pub fn split(old: Site) -> Self {
        Self {
            y: [old.y[0], old.y[1], 0.],
            v: [old.v[0], old.v[1], old.v[2], old.v[2]],
        }
    }
    pub fn gap(self) -> f64 {
        self.y[0] - self.y[1]
    }
    pub fn stuck(self) -> bool {
        self.v[..3].iter().all(|v| *v == self.v[3])
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Instrument {
    pub mount: Mount,
    pub reader: Reader,
}
impl Instrument {
    pub fn masses(self) -> [f64; 4] {
        let a = self.mount.pair.mass;
        let m = self.reader.mass;
        [a[0], a[1], m, self.mount.foot - m]
    }
    pub fn drag(self) -> [f64; 3] {
        let [h, r] = self.mount.pair.drag;
        [h, r, self.reader.friction]
    }
    fn load(self, y: [f64; 3]) -> [f64; 3] {
        let [a, b] = self.mount.pair.strain([y[0], y[1]]);
        [a, b, self.reader.spring * y[2]]
    }
    pub fn core_speed(self, s: &State) -> f64 {
        let [a, b, _, p] = self.masses();
        let [h, r, _, v] = s.v;
        (a * h + b * r + p * v) / (a + b + p)
    }
    pub fn momentum(self, s: &State) -> f64 {
        self.masses().iter().zip(s.v).map(|(m, v)| m * v).sum()
    }
    pub fn elastic(self, s: &State) -> f64 {
        0.5 * dot(self.load(s.y), s.y) + self.reader.stop_energy(s)
    }
    pub fn energy(self, s: &State) -> f64 {
        0.5 * self
            .masses()
            .iter()
            .zip(s.v)
            .map(|(m, v)| m * v * v)
            .sum::<f64>()
            + self.elastic(s)
    }
    /// Energy of H, R and the reduced foot in their own centre of mass.
    pub fn core(self, s: &State) -> f64 {
        let u = self.core_speed(s);
        let [a, b, _, p] = self.masses();
        let [h, r, _, v] = s.v;
        let [x, y, _] = s.y;
        let [f, g] = self.mount.pair.strain([x, y]);
        0.5 * (a * (h - u).powi(2) + b * (r - u).powi(2) + p * (v - u).powi(2) + x * f + y * g)
    }
    /// Detector energy in the complementary relative mode plus springs.
    pub fn store(self, s: &State) -> f64 {
        let m = self.reader.mass;
        let mu = m * (1. - m / self.mount.mass());
        0.5 * (mu * (s.v[2] - self.core_speed(s)).powi(2) + self.reader.spring * s.y[2].powi(2))
            + self.reader.stop_energy(s)
    }
    /// Remaining dry force after balancing every local spring. This
    /// is a rest test only in the absence of later external forcing.
    pub fn slack(self, s: &State) -> f64 {
        let g = self.reader;
        let f = self.load(s.y);
        let tap = g.stiffness * g.compression(s);
        let n = g.tap.normal();
        (0..3)
            .map(|i| self.drag()[i] - (f[i] + n[i] * tap).abs())
            .fold(f64::INFINITY, f64::min)
    }
    pub fn holds(self, s: &State) -> bool {
        s.stuck() && self.slack(s) >= 0.
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Payment {
    /// Velocity components emitted at the hand and the foot.
    pub sent: [f64; 2],
    pub dry: [f64; 3],
    pub slip: f64,
    pub numerical: f64,
    pub flux: f64,
    pub impulse: f64,
    /// Impulse conjugate to the signed stop displacement.
    pub touch: f64,
    /// Stop work on H and R in the core frame, and work done on the
    /// foot by the detector spring and friction in the same frame.
    pub tip: f64,
    pub heel: f64,
    pub port_work: f64,
    pub core_loss: f64,
    pub core_error: f64,
    pub error: f64,
    pub force_error: f64,
}
impl Payment {
    pub fn heat(self) -> f64 {
        self.dry.iter().sum::<f64>() + self.slip
    }
}

#[derive(Debug, Clone)]
pub struct Joint {
    hardware: Instrument,
    h: f64,
    z: [f64; 4],
    d: [f64; 4],
    total: f64,
    free: Dry,
    touching: Dry,
    n: [f64; 3],
    pair_z: f64,
}
impl Joint {
    /// Hand and foot resistances equal the impedances at those ports.
    /// A zero resistance means there is no line at that contact.
    pub fn new(hardware: Instrument, rate: usize, ports: [f64; 2]) -> Result<Self> {
        Self::build(hardware, rate, ports, 0.)
    }
    // Only Wire constructs the differential port and supplies both
    // travelling components. A disconnected Joint keeps pair_z zero.
    fn build(hardware: Instrument, rate: usize, ports: [f64; 2], pair_z: f64) -> Result<Self> {
        let g = hardware.reader;
        let b = hardware.mount.pair;
        let masses = hardware.masses();
        let spring = [b.spring[0], b.spring[1], g.spring];
        if !(64..=16384).contains(&rate)
            || masses.iter().any(|x| !(1. / 65536. ..=65536.).contains(x))
            || spring.iter().any(|x| !(0. ..=65536.).contains(x))
            || hardware.drag().iter().any(|x| !(0. ..=1.).contains(x))
            || [b.link, g.stiffness]
                .iter()
                .any(|x| !(0. ..=65536.).contains(x))
            || !(0. ..=1.).contains(&g.play)
            || g.offset.abs() > 1.
            || !g.offset.is_finite()
            || !(0. ..=256.).contains(&pair_z)
            || ports.iter().any(|z| !(0. ..=256.).contains(z))
        {
            return Err("invalid joint material");
        }
        let h = 1. / rate as f64;
        let z = [ports[0], 0., 0., ports[1]];
        let n = g.tap.normal();
        let d: [f64; 4] = std::array::from_fn(|i| masses[i] + 0.5 * h * z[i]);
        let total = d.iter().sum::<f64>();
        let link = [1., -1., 0.];
        let cap = hardware.drag().map(|f| h * f);
        let system = |k: f64| {
            Dry::new(
                std::array::from_fn(|i| {
                    std::array::from_fn(|j| {
                        let diag = if i == j { spring[i] } else { 0. };
                        let a = if i == j {
                            d[i] * ((0..4).filter(|l| *l != i).map(|l| d[l]).sum::<f64>() / total)
                        } else {
                            -d[i] * d[j] / total
                        };
                        let base = if i == 2 && j == 2 {
                            a + 0.5 * h * pair_z
                        } else {
                            a
                        };
                        base + 0.5 * h * h * (diag + b.link * link[i] * link[j] + k * n[i] * n[j])
                    })
                }),
                cap,
            )
        };
        Ok(Self {
            hardware,
            h,
            z,
            d,
            total,
            free: system(0.),
            touching: system(g.stiffness),
            n,
            pair_z,
        })
    }
    pub fn instrument(&self) -> Instrument {
        self.hardware
    }
    /// Open a slack sensing contact on a laboratory copy. The detector
    /// remains mobile and still acts on the foot. No work is removed.
    pub fn open(&mut self, s: &State) -> Result<()> {
        if self.hardware.reader.compression(s) != 0. {
            return Err("loaded stop");
        }
        self.hardware.reader.stiffness = 0.;
        Ok(())
    }
    fn impulse(&self, p: [f64; 3], x: f64) -> ([f64; 3], f64) {
        let g = self.hardware.reader;
        if g.stiffness == 0. {
            return (self.free.solve(p), 0.);
        }
        let shifted = |j: f64| [p[0] - self.n[0] * j, p[1] - self.n[1] * j, p[2] + j];
        let end = |w| x + self.h * dot(self.n, w);
        let a = g.excess(x);
        if a != 0. {
            let w = self.touching.solve(shifted(self.h * g.stiffness * a));
            let b = g.excess(end(w));
            if a * b > 0. {
                return (w, 0.5 * self.h * g.stiffness * (a + b));
            }
        }
        let free = self.free.solve(p);
        let outside = self.h * g.force(x, end(free));
        if outside == 0. {
            return (free, 0.);
        }
        // The unconstrained secant impulse and zero bracket the unique
        // solution. Relative reach decreases monotonically with impulse.
        let (mut low, mut high) = (outside.min(0.), outside.max(0.));
        for _ in 0..64 {
            let j = 0.5 * (low + high);
            if j == low || j == high {
                break;
            }
            let w = self.free.solve(shifted(j));
            let actual = self.h * g.force(x, end(w));
            if actual == j {
                return (w, j);
            }
            if j < actual {
                low = j
            } else {
                high = j
            }
        }
        let j = 0.5 * (low + high);
        (self.free.solve(shifted(j)), j)
    }
}

impl Joint {
    pub fn advance(&self, s: &mut State, incoming: [f64; 2]) -> Result<Payment> {
        self.paid(s, incoming, 0.).map(|x| x.0)
    }
    fn paid(&self, s: &mut State, incoming: [f64; 2], a_pair: f64) -> Result<(Payment, f64)> {
        let m = self.hardware;
        let old = *s;
        let mass = m.masses();
        let h = self.h;
        let a = [incoming[0], 0., 0., incoming[1]];
        let u = old.v[3];
        let p: [f64; 4] =
            std::array::from_fn(|i| mass[i] * (old.v[i] - u) + h * self.z[i] * (a[i] - 0.5 * u));
        let sum = p.iter().sum::<f64>();
        let load = m.load(old.y);
        let mut rhs = std::array::from_fn(|i| p[i] - self.d[i] * (sum / self.total) - h * load[i]);
        rhs[2] += 2. * h * self.pair_z * a_pair;
        let (w, j) = self.impulse(rhs, m.reader.reach(old.y));
        let v = u + (sum - dot([self.d[0], self.d[1], self.d[2]], w)) / self.total;
        let next = State {
            v: [v + w[0], v + w[1], v + w[2], v],
            y: std::array::from_fn(|i| old.y[i] + h * w[i]),
        };
        let spring = m.load(std::array::from_fn(|i| old.y[i] + 0.5 * h * w[i]));
        let centre = m.core_speed(&next);
        let dc = centre - m.core_speed(&old);
        let mut bill = Payment {
            touch: j,
            ..Payment::default()
        };
        // A pair of opposite line components. Its impulses on D and P
        // cancel. The difference of the two velocities pays its power.
        let out_pair = 0.5 * w[2] - a_pair;
        let read = h * self.pair_z * (a_pair - out_pair);
        bill.flux += 2. * h * self.pair_z * (a_pair * a_pair - out_pair * out_pair);
        let mut support = 0.;
        let cap = m.drag();
        for i in 0..4 {
            let speed = next.v[i];
            let dv = speed - old.v[i];
            let z = self.z[i];
            let out = if z == 0. { 0. } else { 0.5 * speed };
            if i == 0 {
                bill.sent[0] = out
            }
            if i == 3 {
                bill.sent[1] = out
            }
            let push = h * z * (a[i] - out);
            bill.impulse += push;
            bill.flux += h * z * (a[i] * a[i] - out * out);
            bill.slip += h * z * (a[i] - out).powi(2);
            bill.numerical += 0.5 * mass[i] * dv * dv;
            bill.port_work += push * (speed - centre);
            if i != 2 {
                bill.core_loss += 0.5 * mass[i] * (dv - dc).powi(2)
            }
            let residual = if i < 3 {
                let mut need = push - mass[i] * dv - j * self.n[i] - h * spring[i];
                if i == 2 {
                    need += read
                }
                let bound = h * cap[i];
                let dry = if w[i] == 0. {
                    need.clamp(-bound, bound)
                } else {
                    bound.copysign(w[i])
                };
                let reaction = dry + h * spring[i];
                support += reaction;
                bill.dry[i] = dry * w[i];
                if i == 2 {
                    support -= read;
                    bill.heel = (reaction - read) * (v - centre)
                } else {
                    bill.tip -= j * self.n[i] * (speed - centre);
                    bill.core_loss += bill.dry[i]
                }
                need - dry
            } else {
                push + support - mass[3] * dv
            };
            bill.force_error = bill.force_error.max(residual.abs())
        }
        bill.error = m.energy(&next) - m.energy(&old) + bill.heat() + bill.numerical - bill.flux;
        bill.core_error =
            m.core(&next) - m.core(&old) + bill.core_loss - bill.tip - bill.heel - bill.port_work;
        if !(bill.force_error < 1e-12
            && bill.error.abs() < 1e-12
            && bill.core_error.abs() < 1e-12
            && bill.dry.iter().all(|q| *q >= 0.))
        {
            return Err("unbalanced sensing contact");
        }
        *s = next;
        Ok((bill, out_pair))
    }
}
