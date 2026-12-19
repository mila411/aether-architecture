//! Preparations are discarded before the first evolution. Nothing here
//! moves, holds, addresses or identifies an object after initialization.
use super::{Law, Result, Sea, Turn};
use std::f64::consts::FRAC_PI_2;

const DR: f64 = 0.005;

/// Resting radial solution of the conservative continuum equations,
/// used as a reproducible *initial condition*, never as a moving template.
pub struct Profile {
    f: Vec<f64>,
    omega: f64,
}

impl Profile {
    pub fn rest(law: Law, omega: f64) -> Result<Self> {
        law.validate()?;
        if !(omega > 0. && omega < 1. && omega * omega > 1. - law.depth) {
            return Err("no droplet band");
        }
        // Integrate (r f')' = r dV_eff/df / elastic² from the regular centre.
        // Select the central value which separates a zero from a turn.
        let mut lower = ((1. - omega * omega) / (2. * law.depth)).sqrt().asin();
        let mut upper = FRAC_PI_2;
        let mut f = Vec::with_capacity(5000);
        let mut best = Vec::new();
        for _ in 0..56 {
            f.clear();
            let mid = 0.5 * (lower + upper);
            f.push(mid);
            let mut p = 0.;
            let mut overshot = false;
            for j in 1..=4800 {
                let y = f[j - 1];
                let (s, c) = y.sin_cos();
                let g = s * c * (1. - omega * omega - 2. * law.depth * s * s) / law.elastic.powi(2);
                let i = j as f64;
                p = (p * (i - 1.) + DR * (i - 0.5) * g) / i;
                let next = y + DR * p;
                if next <= 0. {
                    overshot = true;
                    break;
                }
                if p > 0. {
                    break;
                }
                f.push(next);
            }
            if f.len() > best.len() {
                best.clone_from(&f);
            }
            if overshot {
                upper = mid;
            } else {
                lower = mid;
            }
        }
        if best.last().copied().unwrap_or(1.) > 1e-4 {
            return Err("unresolved rest profile");
        }
        Ok(Self { f: best, omega })
    }

    fn sample(&self, r: f64) -> f64 {
        let u = r / DR;
        let i = u as usize;
        if i + 1 >= self.f.len() {
            return 0.;
        }
        self.f[i] + (u - i as f64) * (self.f[i + 1] - self.f[i])
    }
}

/// Initial displacement in the circular plane and its derivative.
/// Superpositions are in the tangent plane at the empty orientation.
#[derive(Clone, Copy, Default)]
pub struct Seed {
    pub field: [f64; 2],
    pub rate: [f64; 2],
    pub tilt: f64,
}

pub fn wrap(x: f64, period: f64) -> f64 {
    x - period * (x / period).round()
}

impl Seed {
    /// A phase gradient supplies momentum. The resting shape and angular
    /// rate are left unchanged by the gradient.
    pub fn add(&mut self, profile: &Profile, offset: [f64; 2], gradient: [f64; 2], tilt: f64) {
        let [x, y] = offset;
        let f = profile.sample(x.hypot(y));
        let phi = -gradient[0] * x - gradient[1] * y;
        let (s, c) = phi.sin_cos();
        self.field[0] += f * c;
        self.field[1] += f * s;
        self.rate[0] -= f * profile.omega * s;
        self.rate[1] += f * profile.omega * c;
        self.tilt += tilt * f.sin();
    }

    pub fn turn(self) -> Turn {
        let [x, y] = self.field;
        let [vx, vy] = self.rate;
        let r = x.hypot(y);
        if r < 1e-14 {
            return Turn {
                p: [vx, vy, self.tilt, 0., 0.],
                ..Turn::default()
            };
        }
        let (s, c) = r.sin_cos();
        let a = x / r;
        let b = y / r;
        let radial = a * vx + b * vy;
        let angular = (a * vy - b * vx) * s / r;
        Turn {
            n: [s * a, s * b, 0., 0., c],
            p: [
                radial * c * a - angular * b,
                radial * c * b + angular * a,
                self.tilt,
                0.,
                -radial * s,
            ],
        }
    }
}

pub fn plane(
    shape: [usize; 2],
    h: f64,
    law: Law,
    mut sample: impl FnMut(f64, f64) -> Seed,
) -> Result<Sea> {
    Sea::new(shape, h, law, |i, j| {
        let x = (i as f64 - (shape[0] / 2) as f64) * h;
        let y = (j as f64 - (shape[1] / 2) as f64) * h;
        sample(x, y).turn()
    })
}

pub fn single(n: usize, width: f64, law: Law, omega: f64, gradient: f64, tilt: f64) -> Result<Sea> {
    let profile = Profile::rest(law, omega)?;
    plane([n, n], width / n as f64, law, |x, y| {
        let mut seed = Seed::default();
        seed.add(&profile, [x, y], [gradient, 0.], tilt);
        seed
    })
}

/// A smooth envelope whose maximum depletion is sin(0.8)^2, below the
/// barrier of the standard medium. No optical or tilt displacement or
/// velocity. Only the phase of the initial circular motion varies.
pub fn cloud(n: usize, law: Law, gradient: f64, rate: f64) -> Result<Sea> {
    cloud_in(n, 15., law, gradient, rate)
}

/// The same cloud in a wider frame for an incident optical wave.
pub fn cloud_in(n: usize, width: f64, law: Law, gradient: f64, rate: f64) -> Result<Sea> {
    plane([n, n], width / n as f64, law, |x, y| {
        swelling(x, y, -gradient * x, rate, 0.)
    })
}

fn swelling(x: f64, y: f64, phase: f64, rate: f64, tilt: f64) -> Seed {
    let radius = x.hypot(y);
    let u = ((7. - radius) / 1.5).clamp(0., 1.);
    let envelope = (-(x * x + y * y) / 12.).exp() * u * u * (3. - 2. * u);
    let (s, c) = phase.sin_cos();
    Seed {
        field: [0.8 * envelope * c, 0.8 * envelope * s],
        rate: [-rate * envelope * s, rate * envelope * c],
        tilt: tilt * envelope,
    }
}

/// Two separate clouds below the barrier. No clock has a readable
/// core yet. There is no luminous displacement or velocity. The
/// first cloud may have excess energy in the tilt direction.
pub fn embryos(n: usize, law: Law, gradient: f64, tilt: f64, other: bool) -> Result<Sea> {
    plane([n, n], 64. / n as f64, law, |x, y| {
        if !other && y >= 0. {
            return Seed::default();
        }
        let d = if y < 0. { y + 8.5 } else { y - 8.5 };
        swelling(x, d, -gradient * d, 0.85, if y < 0. { tilt } else { 0. })
    })
}

pub fn luminous() -> Law {
    Law {
        skew: 0.035,
        ..Law::default()
    }
}

/// An initially separated pair. Support is cut smoothly so the remote
/// clock starts with *exactly* zero tilt and optical velocity.
pub fn pair(
    shape: [usize; 2],
    h: f64,
    law: Law,
    separation: [f64; 2],
    ramp: [f64; 2],
    drive: f64,
    second: bool,
) -> Result<Sea> {
    let profile = Profile::rest(law, 0.69)?;
    plane(shape, h, law, |x, y| {
        profile.pair_seed([x, y], separation, ramp, drive, second)
    })
}

impl Profile {
    /// The same tapered pair at any physical point. Translating an
    /// apparatus can now be tested without interpolating a saved sea.
    pub fn pair_seed(
        &self,
        [x, y]: [f64; 2],
        separation: [f64; 2],
        ramp: [f64; 2],
        drive: f64,
        second: bool,
    ) -> Seed {
        let mut sum = Seed::default();
        for side in [-1., 1.] {
            if side > 0. && !second {
                continue;
            }
            let u = x - 0.5 * separation[0] * side;
            let v = y - 0.5 * separation[1] * side;
            let window = ((7.25 - u.hypot(v)) / 1.75).clamp(0., 1.);
            if window == 0. {
                continue;
            }
            let weight = window * window * (3. - 2. * window);
            let mut seed = Seed::default();
            seed.add(self, [u, v], ramp, if side < 0. { drive } else { 0. });
            for i in 0..2 {
                sum.field[i] += weight * seed.field[i];
                sum.rate[i] += weight * seed.rate[i];
            }
            sum.tilt += weight * seed.tilt;
        }
        sum
    }
}

pub fn clear() -> Law {
    Law {
        axial_loss: 1.2,
        ..Law::default()
    }
}

/// A homogeneous rotating polarization with a small, band-limited
/// perturbation of its angular speed. There are no centres or envelopes.
/// Wavelengths are specified in box units and survive grid refinement.
pub fn mist(n: usize, law: Law, amplitude: f64, epsilon: f64, mut seed: u64) -> Result<Sea> {
    use std::f64::consts::TAU;
    let frequency = (1. - 2. * law.depth * amplitude.sin().powi(2)).sqrt();
    if !(amplitude > 0.
        && amplitude < FRAC_PI_2
        && frequency.is_finite()
        && (0.0..=0.1).contains(&epsilon)
        && n > 10)
    {
        return Err("unresolved background rotation");
    }
    let mut modes = Vec::new();
    for a in 0i32..=5 {
        for b in -5i32..=5 {
            if a * a + b * b > 25 || (a == 0 && b <= 0) {
                continue;
            }
            modes.push((a as f64, b as f64, draw(&mut seed)));
        }
    }
    plane([n, n], 15. / n as f64, law, |x, y| {
        let perturbation = modes
            .iter()
            .map(|(a, b, c)| (TAU * ((x * a + y * b) / 15. + c)).cos())
            .sum::<f64>()
            / (modes.len() as f64).sqrt();
        Seed {
            field: [amplitude, 0.],
            rate: [0., amplitude * frequency * (1. + epsilon * perturbation)],
            tilt: 0.,
        }
    })
}

/// Deterministic initial conditions for repeatable laboratory comparisons.
pub fn draw(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*seed >> 11) as f64 / (1u64 << 53) as f64) - 0.5
}

/// Launch a perturbation after preparing the sea, without resetting its
/// stress memory. The caller supplies the angle and angular velocity in
/// the optical/background plane. The operation is atomic.
pub fn excite(sea: &mut Sea, mut wave: impl FnMut(usize, usize) -> (f64, f64)) -> Result {
    let mut next = sea.cells.clone();
    for (index, c) in next.iter_mut().enumerate() {
        let (angle, rate) = wave(index % sea.nx, index / sea.nx);
        illuminate(c, angle, rate)?;
    }
    sea.cells = next;
    Ok(())
}

pub(crate) fn illuminate(c: &mut Turn, angle: f64, rate: f64) -> Result {
    if !angle.is_finite() || !rate.is_finite() {
        return Err("invalid optical excitation");
    }
    let (s, q) = angle.sin_cos();
    for u in [&mut c.n, &mut c.p] {
        let (w, b) = (u[3], u[4]);
        u[3] = q * w + s * b;
        u[4] = q * b - s * w;
    }
    c.p[3] += rate * c.n[4];
    c.p[4] -= rate * c.n[3];
    c.validate()
}
