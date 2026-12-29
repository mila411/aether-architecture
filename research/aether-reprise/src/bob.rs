//! A symmetric spring with dry friction. Only the present displacement
//! and velocity survive an interval. There is no impact date or sign bit.
use aether_harp::Result;
use aether_witness::Motion;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub mass: f64,
    pub linear: f64,
    pub cubic: f64,
    pub friction: f64,
    pub restitution: f64,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            mass: 1.,
            linear: 0.45,
            cubic: 3200.,
            friction: 0.,
            restitution: 1.,
        }
    }
}

/// Velocities in the common, signed contact coordinate. The observer has
/// unit mass. Exactly the same collision acts in the opposite direction.
#[derive(Clone, Copy, Debug)]
pub struct Exchange {
    pub arm: f64,
    pub bob: f64,
    pub heat: f64,
    pub residual: f64,
}
#[derive(Default, Clone, Copy, Debug)]
pub(crate) struct Segment {
    pub time: f64,
    pub heat: f64,
    pub crossing: bool,
}
impl Material {
    pub fn validate(self) -> Result<()> {
        if (0.5..=2.).contains(&self.mass)
            && (0.1..=2.).contains(&self.linear)
            && (0. ..=10000.).contains(&self.cubic)
            && (0. ..=0.1).contains(&self.friction)
            && (0. ..=1.).contains(&self.restitution)
        {
            Ok(())
        } else {
            Err("material outside the tested domain")
        }
    }
    pub fn strain(self, x: f64) -> f64 {
        x * x * (0.5 * self.linear + 0.25 * self.cubic * x * x)
    }
    pub fn energy(self, y: Motion) -> f64 {
        self.strain(y.x) + 0.5 * self.mass * y.v * y.v
    }
    pub fn slope(self, x: f64) -> f64 {
        x * (self.linear + self.cubic * x * x)
    }
    pub fn rests(self, y: Motion) -> bool {
        y.v == 0. && self.slope(y.x).abs() <= self.friction
    }
    pub fn exchange(self, u: f64, v: f64) -> Exchange {
        let m = self.mass;
        let e = self.restitution;
        let (arm, bob) = if m == 1. && e == 1. {
            (v, u)
        } else {
            (
                ((1. - e * m) * u + (1. + e) * m * v) / (1. + m),
                ((m - e) * v + (1. + e) * u) / (1. + m),
            )
        };
        let heat = 0.5 * m / (1. + m) * (1. - e * e) * (u - v) * (u - v);
        Exchange {
            arm,
            bob,
            heat,
            residual: ((arm - u) + m * (bob - v)).abs(),
        }
    }
    // Solve the discrete gradient equation for *travel*, even near a turn.
    // The derivative of the scalar residual is at least one.
    fn arc(self, y: Motion, h: f64, drag: f64) -> Motion {
        let a = 0.5 * h * h / self.mass;
        let x = y.x;
        let mut d = h * y.v;
        for _ in 0..8 {
            let z = x + d;
            let g = 0.5 * self.linear + 0.25 * self.cubic * (x * x + z * z);
            let slope = g + 0.5 * self.cubic * z * (x + z);
            let r = d - h * y.v + a * ((x + z) * g + drag);
            let next = d - r / (1. + a * slope);
            if next == d {
                break;
            }
            d = next;
        }
        let z = x + d;
        let force = (x + z) * (0.5 * self.linear + 0.25 * self.cubic * (x * x + z * z)) + drag;
        Motion {
            x: z,
            v: y.v - h * force / self.mass,
        }
    }
    // Stop at a turn or at the centre, before changing friction or
    // exchanging momentum. Never round a small speed down to rest.
    pub(crate) fn segment(self, y: &mut Motion, h: f64) -> Result<Segment> {
        if self.rests(*y) {
            return Ok(Segment {
                time: h,
                ..Default::default()
            });
        }
        let start = *y;
        let direction = if y.v == 0. {
            -y.x.signum()
        } else {
            y.v.signum()
        };
        let drag = direction * self.friction;
        let next = self.arc(start, h, drag);
        let mut time = h;
        let mut crossing = false;
        // A long trial can cross and double back. Decide the first
        // passage from the kinetic energy available at the centre.
        let kinetic = self.energy(start) - self.friction * start.x.abs();
        let centre = if direction * start.x < 0. && kinetic >= 0. && (kinetic > 0. || start.v != 0.)
        {
            let speed = direction * (2. * kinetic / self.mass).sqrt();
            Some((-2. * start.x / (start.v + speed), speed))
        } else {
            None
        };
        if let Some((dt, v)) = centre.filter(|&(dt, _)| dt <= h) {
            time = dt;
            *y = Motion { x: 0., v };
            crossing = v != 0.;
        } else if start.v != 0. && direction * next.v <= 0. {
            let mut lo = 0.;
            let mut hi = h;
            for _ in 0..54 {
                let mid = (lo + hi) * 0.5;
                if direction * self.arc(start, mid, drag).v > 0. {
                    lo = mid
                } else {
                    hi = mid
                }
            }
            time = hi;
            *y = Motion {
                x: start.x + 0.5 * start.v * time,
                v: 0.,
            };
        } else {
            *y = next
        }
        let heat = self.friction * (y.x - start.x).abs();
        if !(time > 0. && time <= h && y.x.is_finite() && y.v.is_finite())
            || (self.energy(*y) + heat - self.energy(start)).abs() > 1e-14
        {
            return Err("unresolved recipient segment");
        }
        Ok(Segment {
            time,
            heat,
            crossing,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // One binary-exact boundary where the last available motion is
    // spent on the way to zero. On either side it passes or sticks.
    #[test]
    fn a_pass_before_a_turn_is_a_real_contact() {
        let critical = 2f64.powi(-5) + 2f64.powi(-18);
        for side in [1., -1.] {
            for level in [-1., 0., 1.] {
                let m = Material {
                    linear: 0.5,
                    cubic: 0.,
                    friction: critical + level * 2f64.powi(-9),
                    ..Material::default()
                };
                let mut y = Motion {
                    x: side * 2f64.powi(-16),
                    v: -side * 2f64.powi(-10),
                };
                let before = m.energy(y);
                let step = m.segment(&mut y, 0.125).unwrap();
                assert_eq!(step.crossing, level < 0.);
                if level < 0. {
                    assert_eq!(y.x, 0.);
                    assert_eq!(y.v, -side * 2f64.powi(-12));
                    assert!(step.time < 0.03125);
                } else if level == 0. {
                    assert_eq!(step.time, 0.03125);
                    assert_eq!(y, Motion::default());
                } else {
                    assert!(side * y.x > 0. && m.rests(y));
                }
                assert!((before - m.energy(y) - step.heat).abs() < 1e-19);
            }
        }
    }

    #[test]
    fn passing_and_turning_inside_a_step_survives_refinement() {
        let m = Material {
            friction: 0.02,
            ..Material::default()
        };
        for side in [1., -1.] {
            for parts in [1, 4, 16, 64] {
                let mut y = Motion {
                    x: side * 2e-5,
                    v: -side * 1e-3,
                };
                let energy = m.energy(y);
                let mut time = 0.;
                let mut crossed = false;
                for _ in 0..parts {
                    let step = m.segment(&mut y, 0.125 / parts as f64).unwrap();
                    time += step.time;
                    if step.crossing {
                        assert!((0.027..0.028).contains(&time));
                        assert!(side * y.v < 0.);
                        assert!((m.energy(y) + 2e-5 * m.friction - energy).abs() < 1e-18);
                        crossed = true;
                        break;
                    }
                }
                assert!(crossed)
            }
        }
    }
}
