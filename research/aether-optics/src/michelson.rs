//! Equal-arm interferometer in a uniformly translating, homogeneous aether.
//! The instrument is fixed in laboratory coordinates at each orientation.
//! The two optical paths share one source clock and ideal return optics.

use crate::{Flight, Material, Wind, C};
use std::f64::consts::FRAC_PI_2;

/// Distinct hypotheses about the effective positions of the mirrors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmLaw {
    /// The original classical wind prediction.
    Rigid,
    /// Scale the component parallel to the wind by √(1 − |w/c₀|²).
    /// This changes geometry only and does not implement relativity.
    Contracted,
}

/// Both legs are solved separately, to a stationary reflection point
/// and back. The return normal can differ from −normal_out.
#[derive(Clone, Copy, Debug)]
pub struct Echo {
    /// Actual reflection point relative to the splitter, in metres.
    pub mirror_m: [f64; 2],
    pub outward: Flight,
    pub inward: Flight,
}

impl Echo {
    pub fn seconds(self) -> f64 {
        self.outward.seconds + self.inward.seconds
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Observation {
    /// Nominal arm direction θ and its counterclockwise perpendicular.
    pub a: Echo,
    pub b: Echo,
    /// A minus B. This retains small delays lost in subtracting two
    /// nearly equal round-trip times in floating point.
    pub delay_s: f64,
    /// Signed phase difference in cycles, before any phase bias.
    pub fringes: f64,
}

/// Quasi-static rotation. Lengths are physical metres. The source
/// frequency in the instrument frame is c₀ / wavelength₀.
///
/// ```
/// use aether_optics::{ArmLaw, Material, Michelson, Wind};
/// let wind = Wind::new(1e-4, 0.)?;
/// let mm = Michelson::new(Material::REFERENCE, wind, 11., 550e-9, ArmLaw::Rigid)?;
/// let start = mm.observe(0.)?;
/// assert!(start.a.outward.seconds < start.a.inward.seconds);
/// assert!((mm.quarter_turn(0.)? - 0.4).abs() < 1e-7);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Michelson {
    medium: Material,
    wind: Wind,
    arm_m: f64,
    wavelength_m: f64,
    law: ArmLaw,
}

impl Michelson {
    pub fn new(
        medium: Material,
        wind: Wind,
        arm_m: f64,
        wavelength_m: f64,
        law: ArmLaw,
    ) -> Result<Self, &'static str> {
        if !(arm_m > 0. && arm_m.is_finite() && wavelength_m > 0. && wavelength_m.is_finite()) {
            return Err("arm and reference wavelength must be finite positive lengths");
        }
        if wind.speed() >= medium.speed() {
            return Err("wind must be slower than waves in the chosen medium");
        }
        if law == ArmLaw::Contracted && wind.speed() >= 1. {
            return Err("longitudinal contraction requires |wind| < c₀");
        }
        Ok(Self {
            medium,
            wind,
            arm_m,
            wavelength_m,
            law,
        })
    }

    /// Aim at the centres of two ideal return optics. Angle of arm A
    /// from lab +x in radians. Arm B lies at θ + π/2.
    pub fn observe(self, radians: f64) -> Result<Observation, &'static str> {
        self.reading(radians, false)
    }

    /// Infinite plane end mirrors, initially perpendicular to each arm.
    /// Find the specular point that returns light to the splitter. Any
    /// contraction applies to the complete mirror as well as its centre.
    pub fn observe_planes(self, radians: f64) -> Result<Observation, &'static str> {
        self.reading(radians, true)
    }

    fn reading(self, radians: f64, planes: bool) -> Result<Observation, &'static str> {
        if !radians.is_finite() {
            return Err("expected a finite instrument angle");
        }
        let speed = self.medium.speed();
        let w = self.wind.components();
        let u = self.wind.speed();
        let beta = u / speed;
        let s = (1. - beta) * (1. + beta);
        let stretch2 = match self.law {
            ArmLaw::Rigid => 1.,
            ArmLaw::Contracted => (1. - u) * (1. + u),
        };
        let dot = |v: [f64; 2]| w[0] * v[0] + w[1] * v[1];
        let arm = |e: [f64; 2]| -> Result<_, &'static str> {
            // For a nominal unit direction e the round trip is
            // 2L sqrt(s + Q)/(a c₀ s). Factor Q before evaluation to
            // preserve the near-null limit even when a ≈ 1.
            let p = dot(e) / speed;
            let bilinear = |p: f64, v: f64| match self.law {
                ArmLaw::Rigid => p * v,
                ArmLaw::Contracted => (p * (1. - speed)) * (v * (1. + speed)),
            };
            let mut correction = bilinear(p, p);
            let mut d = e;
            if planes {
                // In nominal coordinates points on the mirror are e + z t.
                // Minimize squared travel time along its tangent t. This
                // stationary path is precisely the phase-matched reflection.
                let tangent = [-e[1], e[0]];
                let r = dot(tangent) / speed;
                // Both expressions give s + Q(t). Choose the sum of
                // positive terms even near the propagation speed.
                let denom = if correction > 0. {
                    s + bilinear(r, r)
                } else {
                    stretch2 - correction
                };
                let z = -bilinear(p, r) / denom;
                d = [e[0] + z * tangent[0], e[1] + z * tangent[1]];
                correction *= s / denom;
            }
            if self.law == ArmLaw::Contracted {
                let shift = dot(d) / (1. + stretch2.sqrt());
                d = [d[0] - shift * w[0], d[1] - shift * w[1]];
            }
            let [x, y] = d.map(|v| v * self.arm_m);
            let echo = Echo {
                mirror_m: [x, y],
                outward: self.wind.flight(self.medium, [x, y])?,
                inward: self.wind.flight(self.medium, [-x, -y])?,
            };
            Ok((echo, correction))
        };
        let (sin, cos) = radians.sin_cos();
        let (a, ca) = arm([cos, sin])?;
        let (b, cb) = arm([-sin, cos])?;
        // Rationalise the difference *before* multiplying by the optical
        // frequency. At 10⁻⁹ the two rounded times can already be equal.
        let difference = (ca - cb) / ((s + ca).sqrt() + (s + cb).sqrt());
        let delay_s = (self.arm_m / C / speed) * (2. * difference / s);
        let fringes = delay_s * (C / self.wavelength_m);
        if !delay_s.is_finite() || !fringes.is_finite() {
            return Err("unrepresentable optical delay");
        }
        Ok(Observation {
            a,
            b,
            delay_s,
            fringes,
        })
    }

    /// Signed shift in fringe spacings, initial order minus final order.
    pub fn quarter_turn(self, radians: f64) -> Result<f64, &'static str> {
        Ok(self.observe(radians)?.fringes - self.observe(radians + FRAC_PI_2)?.fringes)
    }
}
