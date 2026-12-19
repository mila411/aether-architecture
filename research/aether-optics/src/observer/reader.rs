//! Carried counters and inference. This file can be compiled on its own.
//! The only inputs are the five return ports and the observer's gate length.

use std::cmp::Ordering;
use std::f64::consts::PI;

/// Local marks in order around the instrument. Their labels stay attached
/// to the material when it deforms. No compass is supplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    X,
    Diagonal,
    Y,
    AntiDiagonal,
    Clock,
}

/// A snapshot at the closing tick of the light clock. Each arm has twice
/// the nominal length of the clock. No phase or sub-tick time is recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub ticks: u16,
    /// X, diagonal, Y, anti-diagonal, nominal angles 0, 45, 90 and 135°.
    pub returns: [u16; 4],
}

/// All memory available to a co-moving observer during one exposure.
#[derive(Clone, Debug)]
pub struct Observer {
    gate: u16,
    counts: Counts,
}

impl Observer {
    /// Start all pulses together and close the counters after `gate` local
    /// clock returns. Odd gates put a static equal-arm test between clicks.
    pub fn new(gate: u16) -> Result<Self, &'static str> {
        if gate == 0 {
            return Err("a light clock gate must contain a tick");
        }
        Ok(Self {
            gate,
            counts: Counts {
                ticks: 0,
                returns: [0; 4],
            },
        })
    }

    /// Each return triggers the next pulse in its own path until the
    /// clock closes the gate. At coincidence, count the arms first.
    pub fn receive(&mut self, port: Port) -> Result<Option<Counts>, &'static str> {
        if self.counts.ticks == self.gate {
            return Err("exposure already finished");
        }
        if port == Port::Clock {
            self.counts.ticks += 1;
        } else {
            let n = &mut self.counts.returns[port as usize];
            *n = n.checked_add(1).ok_or("local counter overflow")?;
        }
        Ok((self.counts.ticks == self.gate).then_some(self.counts))
    }
}

/// A fit *conditional* on a rigid equal-arm instrument in one isotropic
/// mode. A deformed ruler can produce exactly the same counts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidFit {
    /// Magnitude of the second harmonic of squared ratios divided by its mean.
    pub contrast: f64,
    /// One compatible speed in units of the propagation speed. Zero is
    /// selected whenever the counters are compatible with isotropy.
    pub beta: f64,
    /// Conservative envelope from whole-cycle counting, not a statistical CI.
    pub bounds: [f64; 2],
    /// Slow axis relative to X, in [0, π). None if zero contrast is compatible.
    pub axis_rad: Option<f64>,
    /// Largest possible angular error about the fitted axis, modulo π.
    pub axis_error_rad: f64,
}

impl Counts {
    /// Compare reversed two-colour paths. Call on the *fast-out, slow-back*
    /// exposure, passing the slow-out, fast-back exposure. Greater means the
    /// former completed more cycles. Equal includes unresolved differences.
    pub fn compare(&self, reversed: &Self) -> Result<[Ordering; 4], &'static str> {
        if self.ticks == 0 || self.ticks != reversed.ticks {
            return Err("comparison needs two equal, nonzero gates");
        }
        Ok(std::array::from_fn(|i| {
            self.returns[i].cmp(&reversed.returns[i])
        }))
    }

    /// Estimate a speed and an unoriented axis from four round-trip counts.
    /// Uses no laboratory velocity, duration, scale, arm positions or clock rate.
    pub fn rigid_fit(self) -> Result<RigidFit, &'static str> {
        if self.ticks == 0 || self.returns.contains(&0) {
            return Err("need at least one return in each path");
        }
        let m = f64::from(self.ticks);
        // For q = (C,S), t(θ)² / (2 t_clock)² equals
        // (1 + C cos 2θ + S sin 2θ) / (1 − C). Each bin is a pair
        // of half-planes in q, so their intersection is convex.
        let mut region = vec![[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
        let mut isotropic = true;
        let axes = [[1., 0.], [0., 1.], [-1., 0.], [0., -1.]];
        for (n, [x, y]) in self.returns.into_iter().zip(axes) {
            let n = f64::from(n);
            // Include coincidences and a small roundoff margin.
            let lo = (m / (2. * (n + 1.))).powi(2) * (1. - 1e-12);
            let hi = (m / (2. * n)).powi(2) * (1. + 1e-12);
            isotropic &= lo <= 1. && hi >= 1.;
            region = clip(&region, [-x - lo, -y], 1. - lo);
            region = clip(&region, [x + hi, y], hi - 1.);
        }
        if region.is_empty() {
            return Err("counts inconsistent with a rigid instrument");
        }
        let mut nearest = region[0];
        let mut outer: f64 = 0.;
        let mut centre = [0.; 2];
        for (p, q) in edges(&region) {
            for i in 0..2 {
                centre[i] += p[i] / region.len() as f64;
            }
            let delta = [q[0] - p[0], q[1] - p[1]];
            let len2 = dot(delta, delta);
            if len2 > 0. {
                let t = (-dot(p, delta) / len2).clamp(0., 1.);
                let foot = [p[0] + t * delta[0], p[1] + t * delta[1]];
                if norm(foot) < norm(nearest) {
                    nearest = foot;
                }
            }
            outer = outer.max(norm(p));
        }
        // Physical points additionally lie in the open unit disk.
        if isotropic {
            nearest = [0., 0.];
            centre = nearest;
        } else if norm(nearest) >= 1. {
            return Err("no rigid solution below the propagation speed");
        } else if norm(centre) >= 1. {
            centre = nearest;
        }
        if self.returns[1] == self.returns[3] {
            // This region is symmetric about S = 0. Remove rounding
            // asymmetry when taking the mean of its vertices.
            centre[1] = 0.;
        }
        let contrast = norm(centre);
        let speed = |q: f64| (2. * q / (1. + q)).sqrt().min(1.);
        let axis_rad = (!isotropic).then(|| {
            let phi = (0.5 * centre[1].atan2(centre[0])).rem_euclid(PI);
            if phi >= PI {
                0.
            } else {
                phi
            }
        });
        // The disk may trim corners. Retaining them gives a conservative
        // angular bound even then. An unresolved axis spans a half-turn.
        let axis_error_rad = if isotropic {
            PI * 0.5
        } else {
            region
                .iter()
                .map(|&p| {
                    let cross = centre[0] * p[1] - centre[1] * p[0];
                    cross.atan2(dot(centre, p)).abs() * 0.5
                })
                .fold(0., f64::max)
        };
        Ok(RigidFit {
            contrast,
            beta: speed(contrast),
            bounds: [speed(norm(nearest)), speed(outer)],
            axis_rad,
            axis_error_rad,
        })
    }
}

type Point = [f64; 2];

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn norm(p: Point) -> f64 {
    p[0].hypot(p[1])
}

fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

// Keep the side normal·q ≤ limit, including points on the line.
fn clip(points: &[Point], normal: Point, limit: f64) -> Vec<Point> {
    let mut out = Vec::with_capacity(points.len() + 1);
    for (p, q) in edges(points) {
        let a = dot(p, normal) - limit;
        let b = dot(q, normal) - limit;
        if a <= 0. {
            out.push(p);
        }
        if (a < 0. && b > 0.) || (a > 0. && b < 0.) {
            let t = a / (a - b);
            out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
    }
    out
}
