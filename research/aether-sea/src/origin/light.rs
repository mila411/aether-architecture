//! Three weak complex optical modes on the same contacts. A reading
//! carries only emitted and absorbed light, in units of one flash.
use crate::Result;

/// Field amplitude of a source. Energy is the squared norm.
pub const PULSE: f64 = 1e-3;
const TAP: f64 = 0.06;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// Ignore the light, with the same passive absorption as a detector.
    Dark,
    /// Positive rotors sound once, negative rotors scatter. Both flash each turn.
    Natural,
    /// Flash a pilot on every completed turn and a probe on the first flash.
    Sound,
    /// A pilot accompanied by a probe even if this source has sounded before.
    Repeat,
    /// Convert a probe to the return band. No source power.
    Mirror,
    /// Emit a pilot once per turn and record all three incident bands.
    Dial,
    /// Emit directly into the return band once per turn.
    Beacon,
}

impl Device {
    pub(super) fn local(self, spin: f64) -> Self {
        if self == Self::Natural && spin > 0. {
            Self::Sound
        } else {
            self
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Mode(f64, f64);

impl Mode {
    fn energy(self) -> f64 {
        self.0 * self.0 + self.1 * self.1
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
pub(super) struct Optics {
    pub fuel: f64,
    pub heat: f64,
    field: [Mode; 3],
    absorbed: [f64; 3],
    sounded: bool,
}

/// Reciprocal unitary scattering, a' = cos(t) a + i sin(t) b, and conversely.
/// Neither side is read after being overwritten.
pub(super) fn exchange(a: &mut Optics, b: &mut Optics, load: f64) -> f64 {
    let (s, c) = (0.65 * load).atan().sin_cos();
    for (u, v) in a.field.iter_mut().zip(&mut b.field) {
        let (Mode(x, y), Mode(z, w)) = (*u, *v);
        *u = Mode(c * x - s * w, c * y + s * z);
        *v = Mode(c * z - s * y, c * w + s * x);
    }
    s * s
}

impl Optics {
    pub(super) fn same_signal(&self, other: &Self) -> bool {
        self.field == other.field
            && self.absorbed == other.absorbed
            && self.sounded == other.sounded
            && self.fuel == other.fuel
    }

    pub fn energy(&self) -> f64 {
        self.field.iter().map(|m| m.energy()).sum()
    }

    pub fn sample(&mut self, ready: bool, device: Device, spin: f64) -> f64 {
        let mut absorbed = 0.;
        let keep = (1. - TAP).sqrt();
        for (mode, meter) in self.field.iter_mut().zip(&mut self.absorbed) {
            let loss = TAP * mode.energy();
            self.heat += loss;
            absorbed += loss;
            if ready && device != Device::Dark {
                *meter += loss / (PULSE * PULSE);
            }
            mode.0 *= keep;
            mode.1 *= keep;
        }
        if ready && matches!(device, Device::Mirror | Device::Natural) {
            // Lossless local colour conversion. No information about the source.
            let (s, c) = spin.atan().sin_cos();
            let [_, Mode(a, b), Mode(x, y)] = self.field;
            self.field[1] = Mode(c * a - s * x, c * b - s * y);
            self.field[2] = Mode(c * x + s * a, c * y + s * b);
        }
        absorbed
    }

    pub fn emit(&mut self, device: Device) -> Option<Exposure> {
        let sent = match device {
            Device::Dark | Device::Mirror => return None,
            Device::Beacon => [0., 0., 1.],
            Device::Repeat => [1., 1., 0.],
            Device::Sound if !self.sounded => [1., 1., 0.],
            _ => [1., 0., 0.],
        };
        let before = self.energy();
        let mut after = self.field;
        for (mode, energy) in after.iter_mut().zip(sent) {
            mode.0 += PULSE * energy;
        }
        // Account for interference with the residual field, including
        // work returned to the emitter. No light on an empty reservoir.
        let cost = after.iter().map(|m| m.energy()).sum::<f64>() - before;
        if cost > self.fuel {
            return None;
        }
        self.fuel -= cost;
        self.field = after;
        self.sounded |= sent[1] > 0.;
        Some(Exposure {
            sent,
            received: std::mem::take(&mut self.absorbed),
        })
    }
}

/// One actual emission and the absorbed energies up to that emission.
/// The columns in both arrays are pilot, probe, return. No metadata.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exposure {
    pub sent: [f64; 3],
    pub received: [f64; 3],
}

/// Results in local intervals since the probe. A missing return has no range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub intervals: usize,
    pub first: Option<usize>,
    pub integrated: f64,
}

impl Reading {
    pub fn listen(record: &[Exposure], floor: f64) -> Result<Self> {
        if !floor.is_finite() || floor <= 0. {
            return Err("a positive finite detection floor is required");
        }
        let mut integrated = 0.;
        let mut first = None;
        if record.is_empty() {
            return Err("missing launch");
        }
        for (k, e) in record.iter().enumerate() {
            let expected = if k == 0 { [1., 1., 0.] } else { [1., 0., 0.] };
            if e.sent != expected || !e.received.iter().all(|x| x.is_finite() && *x >= 0.) {
                return Err(
                    "expected one probe and a sequence of pilot emissions with finite energies",
                );
            }
            if k > 0 {
                integrated += e.received[2];
                if !integrated.is_finite() {
                    return Err("energy overflow");
                }
                if first.is_none() && e.received[2] >= floor {
                    first = Some(k);
                }
            }
        }
        Ok(Self {
            intervals: record.len() - 1,
            first,
            integrated,
        })
    }

    /// Half the local round trip. No velocity, global simultaneity or
    /// equivalence of the two legs is assumed in extracting this interval.
    pub fn range(&self) -> Option<[f64; 2]> {
        self.first.map(|k| [0.5 * (k - 1) as f64, 0.5 * k as f64])
    }
}

/// A deliberately small failure detector. It has no input through which
/// to query another body, count offers or read a service's status.
#[derive(Clone, Debug, PartialEq)]
pub struct Watch {
    floor: f64,
    patience: usize,
    gaps: Option<usize>,
}

impl Watch {
    pub fn new(floor: f64, patience: usize) -> Result<Self> {
        if !floor.is_finite() || floor <= 0. || patience == 0 {
            return Err("expected a positive threshold and patience");
        }
        Ok(Self {
            floor,
            patience,
            gaps: None,
        })
    }

    pub fn see(&mut self, e: Exposure) -> Result<bool> {
        if e.sent != [1., 0., 0.] || !e.received.iter().all(|x| x.is_finite() && *x >= 0.) {
            return Err("expected a pilot emission with finite incident energies");
        }
        if e.received[2] >= self.floor {
            self.gaps = Some(0);
        } else if let Some(gap) = self.gaps.as_mut() {
            *gap = gap.saturating_add(1);
        }
        Ok(self.promoted())
    }

    pub fn armed(&self) -> bool {
        self.gaps.is_some()
    }

    pub fn promoted(&self) -> bool {
        self.gaps.is_some_and(|gap| gap >= self.patience)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phase_can_empty_one_end_without_deleting_the_energy() {
        let mut a = Optics::default();
        let mut b = a.clone();
        a.field[1] = Mode(0.65, 0.);
        b.field[1] = Mode(0., 1.);
        let start = a.energy() + b.energy();
        exchange(&mut a, &mut b, 1.);
        assert!(a.energy() < 1e-30);
        assert!((b.energy() - start).abs() < 1e-14);
        b.sample(true, Device::Mirror, -1.);
        assert!(b.field[2].energy() > 0.5);
        assert!((b.energy() + b.heat - start).abs() < 1e-14);
    }
}
