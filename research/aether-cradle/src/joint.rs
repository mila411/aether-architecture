//! Two neighbouring internal masses can exchange motion through a
//! spring which is stiffer in tension. Its two sides meet at zero force.
//! This wrapper intentionally offers no superposition or adjoint API.
use crate::{
    lab::{boost, dot, Draw, Source},
    Cradle, Flow, Setting, State, A, C, U, V,
};

/// Stiffness on the compressed and extended side of a bond.
#[derive(Debug, Clone, Copy)]
pub struct Joint {
    pub compression: f64,
    pub tension: f64,
}
impl Joint {
    pub const STANDARD: Self = Self {
        compression: 4.,
        tension: 4.,
    };
    pub const UPRIGHT: Self = Self {
        compression: 2.,
        tension: 8.,
    };
    pub fn turned(self) -> Self {
        Self {
            tension: self.compression,
            compression: self.tension,
        }
    }
    pub fn positive_fraction(self) -> f64 {
        self.compression.sqrt() / (self.tension.sqrt() + self.compression.sqrt())
    }
    fn side(self, positive: bool) -> f64 {
        if positive {
            self.tension
        } else {
            self.compression
        }
    }
}

/// First positive zero before half a turn. With u=tan(angle/2) solve
/// (2*centre-r) u^2 + 2*(velocity/omega) u + r = 0.
/// A tangency leaves the material on the same side.
fn first_zero(r: f64, centre: f64, b: f64) -> Option<(f64, f64)> {
    let a = 2. * centre - r;
    let d = b * b - a * r;
    if d <= 0. {
        return None;
    }
    let root = d.sqrt();
    let q = -b - root.copysign(b);
    let mut u = f64::INFINITY;
    if a != 0. && q / a > 0. {
        u = q / a;
    }
    if q != 0. && r / q > 0. {
        u = u.min(r / q);
    }
    u.is_finite().then_some((u, root))
}
struct Rocker {
    link: usize,
    other: usize,
    mass: usize,
    sign: f64,
    dt: f64,
    material: Joint,
}
impl Rocker {
    fn apply(&self, x: &mut State) {
        // Only one mass moves. The total extension of the two incident
        // bonds is constant during this turn. Both masses have m=1/4.
        let old = x.spring(self.link);
        let mut r = old / self.material.side(old >= 0.).sqrt();
        let span = r + 0.5 * x.spring(self.other);
        let mut v = self.sign * 2. * x.speed(self.mass);
        let mut left = self.dt;
        for _ in 0..3 {
            let positive = r > 0. || r == 0. && (v > 0. || v == 0. && span >= 0.);
            let k = self.material.side(positive);
            let centre = 4. * span / (k + 4.);
            let omega = 2. * (k + 4.).sqrt();
            let theta = omega * left;
            if let Some((u, s)) = first_zero(r, centre, v / omega) {
                let angle = 2. * u.atan();
                if angle < theta {
                    left = (left - angle / omega).max(0.);
                    r = 0.;
                    v = if positive { -omega * s } else { omega * s };
                    continue;
                }
            }
            let a = centre - r;
            let (sn, cs) = theta.sin_cos();
            r += 2. * a * (0.5 * theta).sin().powi(2) + v * sn / omega;
            v = v * cs + omega * a * sn;
            x.0[2 * self.link] = r * k.sqrt();
            x.0[2 * self.other] = 2. * (span - r);
            x.0[2 * self.mass + 1] = self.sign * 0.5 * v;
            return;
        }
        // On the side containing the equilibrium point the next
        // return takes at least half a period. Each turn is shorter.
        unreachable!("more than two changes of stiffness in a turn");
    }
}

/// The two joints sit between internal sites depth-1 and depth, numbered
/// from one. Their immediate neighbours on each side stay linear.
pub struct Jointed {
    line: Cradle,
    moving: [Vec<Rocker>; 2],
    bonds: [(usize, Joint); 2],
}
impl Jointed {
    pub fn new(s: Setting, depth: usize, pair: [Joint; 2]) -> Result<Self, &'static str> {
        if depth < 2
            || depth >= s.depths[0].min(s.depths[2])
            || s.rate < 16
            || pair.iter().any(|j| {
                [j.tension, j.compression]
                    .iter()
                    .any(|k| !(1.0..=16.).contains(k))
            })
        {
            return Err("invalid internal joint or step");
        }
        let mut line = Cradle::new(s)?;
        let bonds =
            std::array::from_fn(|i| (line.branch([A, C][i]).start / 2 + depth - 1, pair[i]));
        let mut moving: [Vec<Rocker>; 2] = [vec![], vec![]];
        for (link, material) in bonds {
            for (mass, other, sign) in [(link - 1, link - 1, -1.), (link, link + 1, 1.)] {
                let phase = usize::from(((mass == link) == (depth % 2 == 1)) != s.swapped);
                let turns = &mut line.passes[phase];
                let n = turns.len();
                turns.retain(|t| t.momentum[0].0 != 2 * mass + 1);
                assert_eq!(turns.len() + 1, n);
                let dt = (if phase == 0 { 0.5 } else { 1. }) / s.rate as f64;
                moving[phase].push(Rocker {
                    link,
                    other,
                    mass,
                    sign,
                    dt,
                    material,
                });
            }
        }
        Ok(Self {
            line,
            moving,
            bonds,
        })
    }
    pub fn blank(&self) -> State {
        self.line.blank()
    }
    pub fn state(&self, z: Vec<f64>) -> Result<State, &'static str> {
        self.line.state(z)
    }
    pub fn received(&self, x: &State) -> f64 {
        self.line.received(x)
    }
    pub fn extensions(&self, x: &State) -> [f64; 2] {
        self.bonds.map(|(i, j)| {
            let r = x.spring(i);
            r / j.side(r >= 0.).sqrt()
        })
    }
    pub fn warm(&self, seed: u64, energy: f64) -> State {
        let mut rng = Draw::new(seed);
        let mut z = self.line.blank();
        rng.fill(&mut z.0);
        crate::lab::normalize(&mut z.0, energy);
        // The spring coordinate has Jacobian 1/sqrt(k). Draw signs
        // after the magnitudes, independently of all velocity signs.
        for (i, j) in self.bonds {
            if j.compression != j.tension {
                let plus = 0.5 * (rng.signed() + 1.) < j.positive_fraction();
                z.0[2 * i] = z.spring(i).abs() * if plus { 1. } else { -1. };
            }
        }
        z
    }
    pub fn write(&self, z: &State, s: Source, dose: f64) -> State {
        self.line.write(z, s, dose, true)
    }
    pub fn rock(&self, z: &State, dose: f64) -> State {
        let d = self
            .line
            .add_signal(&self.line.unit(2 * U + 1), &self.line.unit(2 * V + 1), -1.);
        let mut v = d;
        crate::lab::normalize(&mut v.0, 0.5);
        let a = boost(dot(v.values(), z.values()), dose, true);
        self.line.add_signal(z, &v, a)
    }
    pub fn step(&self, x: &mut State) {
        self.line
            .advance::<false>(x, 1., &mut Flow::default(), |p, z| {
                for r in &self.moving[p] {
                    r.apply(z);
                }
            });
    }
    /// Advance the original road and columns with a different local load.
    /// The callback receives the six scaled U, V and F coordinates for
    /// each receiver half pass, in spring/speed pairs. It owns the F cut.
    /// Only the original port transfers are booked here.
    ///
    /// # Panics
    /// The line must have a bridge and the state must match its size.
    pub fn with_load(&self, x: &mut State, flow: &mut Flow, mut half: impl FnMut(&mut [f64; 6])) {
        let range = self.line.receivers();
        assert_eq!(range.len(), 6, "a replacement load requires a bridge");
        self.line.split::<true>(
            x,
            1.,
            flow,
            |p, z| {
                for r in &self.moving[p] {
                    r.apply(z);
                }
            },
            |x, _| half((&mut x.0[range.clone()]).try_into().unwrap()),
        );
    }
    pub fn metered(&self, x: &mut State, flow: &mut Flow) {
        self.line.advance::<true>(x, 1., flow, |p, z| {
            for r in &self.moving[p] {
                r.apply(z);
            }
        });
    }
}
