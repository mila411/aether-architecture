//! A uniform translation of the entire elastic medium. Lab emitters and
//! probes remain at their specified coordinates as the material passes.

use crate::{Material, Motion, Plane, PointForce, C};

/// Lab velocity of the aether in units of the reference speed c₀. A
/// positive x component carries a disturbance towards increasing x.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind {
    x: f64,
    y: f64,
}

impl Wind {
    pub const STILL: Self = Self { x: 0., y: 0. };

    pub fn new(x: f64, y: f64) -> Result<Self, &'static str> {
        if !x.hypot(y).is_finite() {
            return Err("expected finite wind components in units of c₀");
        }
        Ok(Self { x, y })
    }

    pub fn components(self) -> [f64; 2] {
        [self.x, self.y]
    }

    pub fn speed(self) -> f64 {
        self.x.hypot(self.y)
    }

    /// Trace a wavefront between two fixed lab points in a homogeneous
    /// medium. Displacement is in metres. Require a return path as well.
    pub fn flight(self, medium: Material, delta_m: [f64; 2]) -> Result<Flight, &'static str> {
        let [dx, dy] = delta_m;
        let length = dx.hypot(dy);
        let c = medium.speed();
        let beta = self.speed() / c;
        if length == 0. || !length.is_finite() || beta >= 1. {
            return Err("need a finite, nonzero path and a wind slower than the wave");
        }
        let e = [dx / length, dy / length];
        let along = (self.x * e[0] + self.y * e[1]) / c;
        let s = (1. - beta) * (1. + beta);
        let root = (s + along * along).sqrt();
        // |delta - wind t| = c t. Use the conjugate root in a headwind.
        let speed = c * if along < 0. {
            s / (root - along)
        } else {
            root + along
        };
        let seconds = length / (C * speed);
        let normal = [(speed * e[0] - self.x) / c, (speed * e[1] - self.y) / c];
        let phase_speed = speed * root;
        if !seconds.is_finite() || seconds <= 0. || !phase_speed.is_finite() || phase_speed <= 0. {
            return Err("unrepresentable flight");
        }
        Ok(Flight {
            seconds,
            normal,
            phase_speed,
        })
    }
    /// Specular reflection at a flat mirror fixed in the lab. Pass the
    /// incident wave normal (not the lab ray) and a mirror normal. Both
    /// vectors are normalized here. Either orientation of the mirror works.
    pub fn reflect(
        self,
        medium: Material,
        incident: [f64; 2],
        mirror: [f64; 2],
    ) -> Result<Reflection, &'static str> {
        let unit = |[x, y]: [f64; 2]| {
            let length = x.hypot(y);
            if length > 0. && length.is_finite() {
                Ok([x / length, y / length])
            } else {
                Err("expected a finite nonzero normal")
            }
        };
        let [x, y] = unit(incident)?;
        let [mx, my] = unit(mirror)?;
        let a = medium.speed();
        if self.speed() >= a {
            return Err("wind must be slower than the wave");
        }
        // Relative to the aether the mirror moves at −wind. Only its
        // normal component h contributes to the frequency change.
        let h = -(self.x * mx + self.y * my) / a;
        let q = x * mx + y * my;
        let t = y * mx - x * my;
        if h.abs() >= 1. {
            return Err("unrepresentable relative mirror velocity");
        }
        if (q - h).abs() <= 8. * f64::EPSILON {
            return Err("a grazing ray does not cross the mirror");
        }
        // Tangential k and lab frequency are continuous. In the material
        // frame the frequency ratio also equals |k_out| / |k_in|.
        let ratio = ((q - h).powi(2) + t * t) / ((1. - h) * (1. + h));
        let along = t / ratio;
        let across = h - (q - h) / ratio;
        Ok(Reflection {
            normal: [across * mx - along * my, across * my + along * mx],
            medium_frequency_ratio: ratio,
        })
    }
}

/// A stationary mirror preserves frequency in the laboratory. Observers
/// at rest in the translating material generally measure a Doppler shift.
#[derive(Clone, Copy, Debug)]
pub struct Reflection {
    /// Reflected unit wave normal in laboratory axes.
    pub normal: [f64; 2],
    /// Reflected frequency divided by incident frequency in the aether.
    pub medium_frequency_ratio: f64,
}

/// The direction of k need not be the direction of the ray in the lab.
/// The group velocity divided by c₀ is wind + medium.speed() * normal.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub seconds: f64,
    /// Unit wave normal in laboratory axes.
    pub normal: [f64; 2],
    /// Lab phase velocity along the wave normal divided by c₀. Also
    /// λ/λ₀ at fixed laboratory frequency, from ω = w·k + c |k|.
    pub phase_speed: f64,
}

/// An instantaneous point force at a laboratory position in grid cells.
#[derive(Clone, Copy, Debug)]
pub struct LabForce {
    pub x: f64,
    pub y: f64,
    pub value: f64,
}

/// A translating [Plane]. Masses, face springs and outer edges travel
/// together. Samples outside the finite moving patch are unavailable.
///
/// ```
/// use aether_optics::{LabForce, Material, MovingPlane, Plane, Wind};
/// let m = Material::new(2.25, 1.)?;
/// let plane = Plane::from_fn(61, 31, |x, _| if x < 30 { m } else { Material::REFERENCE })?;
/// let mut lab = MovingPlane::new(plane, Wind::new(0.25, 0.)?);
/// lab.advance(&[LabForce { x: 20., y: 15., value: 1. }])?;
/// for _ in 1..12 { lab.advance(&[])?; }
/// assert_eq!(lab.at(31., 15.).unwrap().material, m);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Debug)]
pub struct MovingPlane {
    plane: Plane,
    wind: Wind,
    forces: Vec<PointForce>,
}

impl MovingPlane {
    /// Lab and material coordinates coincide at tick zero of the given plane.
    pub fn new(plane: Plane, wind: Wind) -> Self {
        Self {
            plane,
            wind,
            forces: Vec::new(),
        }
    }

    /// The material frame, including its clock, time step and internal energy.
    pub fn comoving(&self) -> &Plane {
        &self.plane
    }

    /// Translation in cells since tick zero.
    pub fn offset(&self) -> [f64; 2] {
        let t = self.plane.tick() as f64 * self.plane.time_step();
        [self.wind.x * t, self.wind.y * t]
    }

    // X = x − w t. Use adjoint weights for injecting and observing. The
    // field itself is never resampled, so there is no per-step remap loss.
    fn stencil(&self, x: f64, y: f64) -> Option<[(usize, usize, f64); 4]> {
        let [dx, dy] = self.offset();
        let (x, y) = (x - dx, y - dy);
        if !(x >= 0. && y >= 0.) {
            return None;
        }
        let (i, j) = (x as usize, y as usize);
        self.plane.row(j)?.get(i)?;
        let (a, b) = (x - i as f64, y - j as f64);
        Some([
            (i, j, (1. - a) * (1. - b)),
            (i + 1, j, a * (1. - b)),
            (i, j + 1, (1. - a) * b),
            (i + 1, j + 1, a * b),
        ])
    }

    /// Read at a fixed lab position. Material is taken from the nearest
    /// cell. Displacement and material velocity D_t u are interpolated.
    pub fn at(&self, x: f64, y: f64) -> Option<Motion> {
        let mut displacement = 0.;
        let mut velocity = 0.;
        let mut nearest = 0.;
        let mut material = Material::REFERENCE;
        for (i, j, w) in self.stencil(x, y)? {
            if w == 0. {
                continue;
            }
            let s = self.plane.at(i, j)?;
            if w > nearest {
                nearest = w;
                material = s.material;
            }
            displacement += w * s.displacement;
            velocity += w * s.velocity;
        }
        Some(Motion {
            material,
            displacement,
            velocity,
        })
    }

    /// Apply forces at the current lab time, then advance by one step.
    /// All nonzero interpolation weights must land on interior cells.
    pub fn advance(&mut self, sources: &[LabForce]) -> Result<(), &'static str> {
        self.forces.clear();
        for source in sources {
            let stencil = self
                .stencil(source.x, source.y)
                .ok_or("source outside the translating medium")?;
            for (x, y, weight) in stencil {
                if weight > 0. {
                    self.forces.push(PointForce {
                        x,
                        y,
                        value: weight * source.value,
                    });
                }
            }
        }
        self.plane.advance(&self.forces)
    }
}
