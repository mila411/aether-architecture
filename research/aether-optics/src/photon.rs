//! Modern extension to the classical experiment. One quantum occupies a
//! superposition of the two arms. A trial has exactly one detector record.
//! This model does not assign the photon a path before recombination.

use crate::Observation;
use std::f64::consts::{PI, TAU};

/// Input to a lossless, balanced interferometer. Both returning modes
/// have the same polarization, spatial profile and total weight.
#[derive(Clone, Copy, Debug)]
pub struct Photon {
    width: Option<f64>,
    marked: bool,
}

/// A single outcome. Labels refer to equal arms with zero phase bias.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    Bright,
    Dark,
}

/// One detection. Time is relative to the midpoint between the two
/// nominal returns, in periods of the source in the laboratory.
#[derive(Clone, Copy, Debug)]
pub struct Click {
    pub time_periods: f64,
    pub port: Port,
}

/// Integrated probability per input photon for two ideal output ports.
#[derive(Clone, Copy, Debug)]
pub struct Probabilities {
    pub bright: f64,
    pub dark: f64,
}

impl Probabilities {
    /// Supply one uniform variate in [0,1). No global random state.
    pub fn detect(self, quantile: f64) -> Result<Port, &'static str> {
        if !(0. ..1.).contains(&quantile) {
            return Err("photon quantile must be in [0, 1)");
        }
        if !(self.bright >= 0.
            && self.dark >= 0.
            && (self.bright + self.dark - 1.).abs() <= 8. * f64::EPSILON)
        {
            return Err("expected normalized port probabilities");
        }
        Ok(if quantile < self.bright {
            Port::Bright
        } else {
            Port::Dark
        })
    }

    /// Reconstruct fringe order modulo one from two port differences.
    /// The second exposure uses a −1/4-cycle phase plate relative to the
    /// first. Without contrast there is no usable phase.
    pub fn phase_with(self, quadrature: Self) -> Option<f64> {
        let x = self.bright - self.dark;
        let y = quadrature.bright - quadrature.dark;
        (x.hypot(y) > 32. * f64::EPSILON).then(|| y.atan2(x) / TAU)
    }
}

// Constructive and destructive weights from the two indistinguishable
// return amplitudes. Reduce integer cycles before adding the phase plate.
fn weights(order: f64, bias: f64) -> Result<[f64; 2], &'static str> {
    if !bias.is_finite() || !order.is_finite() {
        return Err("expected finite fringe order and phase bias");
    }
    let cycles = order.fract() + bias.fract();
    let x = (cycles - cycles.round()).abs();
    // Exact extinction at both integer and half-integer orders.
    let (s, c) = (PI * x.min(0.5 - x)).sin_cos();
    Ok(if x <= 0.25 {
        [c * c, s * s]
    } else {
        [s * s, c * c]
    })
}

impl Photon {
    /// Perfect temporal overlap at any delay (monochromatic limit).
    pub const MONOCHROMATIC: Self = Self {
        width: None,
        marked: false,
    };

    /// A transform-limited Gaussian packet. Width is the standard deviation
    /// of the arrival *probability density* in source periods.
    pub fn gaussian(rms_periods: f64) -> Result<Self, &'static str> {
        if !(rms_periods > 0. && rms_periods.is_finite() && rms_periods.recip().is_finite()) {
            return Err("expected a finite positive packet width");
        }
        Ok(Self {
            width: Some(rms_periods),
            marked: false,
        })
    }

    /// Perfectly distinguish the paths with orthogonal, lossless markers.
    /// The detectors do not resolve the marker state.
    pub fn marked(mut self) -> Self {
        self.marked = true;
        self
    }

    /// Integrated probability. `bias` is in cycles and changes phase only.
    /// The packet overlap is exp(−Δt²/(8σ²)); the marker overlap is 0 or 1.
    pub fn ports(
        self,
        observation: &Observation,
        bias: f64,
    ) -> Result<Probabilities, &'static str> {
        let order = observation.fringes;
        let [plus, minus] = weights(order, bias)?;
        let exponent = self
            .width
            .map_or(0., |sigma| -0.125 * (order / sigma).powi(2));
        let (contrast, floor) = if self.marked {
            (0., 0.5)
        } else {
            (exponent.exp(), -0.5 * exponent.exp_m1())
        };
        Ok(Probabilities {
            bright: floor + contrast * plus,
            dark: floor + contrast * minus,
        })
    }

    /// Draw one joint (arrival time, output port) sample for a Gaussian
    /// packet from four independent uniform variates in [0,1). Time is
    /// sampled from the sum of both port densities. The two amplitudes
    /// still interfere when conditioning the port on the sampled time.
    pub fn click(
        self,
        observation: &Observation,
        bias: f64,
        uniform: [f64; 4],
    ) -> Result<Click, &'static str> {
        let sigma = self
            .width
            .ok_or("a monochromatic state has no finite envelope")?;
        if !uniform.iter().all(|u| (0. ..1.).contains(u)) {
            return Err("expected uniform variates in [0, 1)");
        }
        let [mix, radius, angle, u] = uniform;
        // The marginal is an equal mixture of two Gaussians. This
        // auxiliary draw is not a measurement of which path was taken.
        let center = if mix < 0.5 { -0.5 } else { 0.5 } * observation.fringes;
        let z = (-2. * (-radius).ln_1p()).sqrt() * (TAU * angle).cos();
        let time_periods = center + sigma * z;
        let [b, d] = self.densities(observation, bias, time_periods)?;
        let port = Probabilities {
            bright: b / (b + d),
            dark: d / (b + d),
        }
        .detect(u)?;
        Ok(Click { time_periods, port })
    }

    /// Time-resolved densities [bright, dark] in inverse source periods.
    /// Time zero is the midpoint of the two returns. Integrating over all
    /// times gives [Photon::ports]. An infinite tone has no arrival envelope.
    pub fn densities(
        self,
        observation: &Observation,
        bias: f64,
        time: f64,
    ) -> Result<[f64; 2], &'static str> {
        let sigma = self
            .width
            .ok_or("a monochromatic state has no finite envelope")?;
        let order = observation.fringes;
        if !time.is_finite() {
            return Err("expected a finite arrival time");
        }
        let split = weights(order, bias)?;
        let amplitude = |offset: f64| (-0.25 * ((time - offset) / sigma).powi(2)).exp();
        let (a, b) = (amplitude(order / 2.), amplitude(-order / 2.));
        let norm = sigma.recip() / TAU.sqrt();
        if self.marked {
            return Ok([0.25 * norm * (a * a + b * b); 2]);
        }
        // |a exp(iφ) ± b|² / 4, avoiding subtractive cancellation.
        Ok(split.map(|fraction| norm * (0.25 * (a - b).powi(2) + a * b * fraction)))
    }
}
