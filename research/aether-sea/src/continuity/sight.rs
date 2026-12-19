//! A diagnostic section through the field. All objects in this module are
//! discarded between observations. There are no stable array positions.
use super::Motion;
use crate::Result;
use std::f64::consts::TAU;

/// One connected interval above an intensity floor. It can straddle
/// phase zero and it can contain more than one unresolved crest.
#[derive(Clone, Debug)]
pub struct Island {
    start: f64,
    end: f64,
    peaks: Vec<f64>,
}

impl Island {
    pub fn width(&self) -> f64 {
        self.end - self.start
    }
    pub fn midpoint(&self) -> f64 {
        (self.start + self.end) * 0.5
    }
    /// Unwrapped phases. Provided to the laboratory, never to the reader.
    pub fn peaks(&self) -> &[f64] {
        &self.peaks
    }
    /// Refuse to assign one eye to a merged profile with two maxima.
    pub fn crest(&self) -> Option<f64> {
        match self.peaks.as_slice() {
            [x] => Some(*x),
            _ => None,
        }
    }
}

/// Simultaneous relative light intensities of a phase-sensitive aperture.
/// The transducer is assumed. It senses a bright motion and its two
/// shoulders. It receives no truth labels or other observation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub early: f64,
    pub crest: f64,
    pub late: f64,
}

impl Light {
    /// Contrast in the two wings. Loss of both wings is not zero skew.
    pub fn contrast(self) -> Result<f64> {
        let sum = self.early + self.late;
        if !(self.early >= 0.
            && self.late >= 0.
            && self.crest > 0.
            && self.crest.is_finite()
            && sum > 0.
            && sum.is_finite())
        {
            return Err("invalid optical exposure");
        }
        Ok((self.late - self.early) / sum)
    }
}

fn crossing(mut a: f64, mut b: f64, before: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..44 {
        let mid = (a + b) * 0.5;
        if before(mid) {
            a = mid;
        } else {
            b = mid;
        }
    }
    (a + b) * 0.5
}

impl Motion {
    fn spacing(&self, samples: usize) -> Result<f64> {
        if !(2 * self.order() + 1..=65536).contains(&samples) {
            return Err("unresolved or oversized phase scan");
        }
        Ok(TAU / samples as f64)
    }

    /// Smallest sampled intensity. Not a certified lower bound.
    pub fn minimum(&self, samples: usize) -> Result<f64> {
        let step = self.spacing(samples)?;
        Ok((0..samples)
            .map(|i| self.intensity(step * i as f64))
            .fold(f64::INFINITY, f64::min))
    }

    /// Find bright arcs, then find positive-to-negative derivative
    /// crossings inside each. Angular samples only bracket roots. Very
    /// narrow extrema can be missed, so vary the sampling count as well
    /// as the number of harmonics and the step size.
    pub fn islands(&self, floor: f64, samples: usize) -> Result<Vec<Island>> {
        let h = self.spacing(samples)?;
        if !floor.is_finite() || floor <= 1. {
            return Err("floor must exceed the mean");
        }
        let above = |x| self.intensity(x) > floor;
        let Some(dark) = (0..samples).find(|i| !above(*i as f64 * h)) else {
            return Err("unresolved dark interval");
        };
        let mut out = Vec::new();
        let mut start = None;
        for i in dark + 1..=dark + samples {
            let b = i as f64 * h;
            let a = (i - 1) as f64 * h;
            match (start, i < dark + samples && above(b)) {
                (None, true) => start = Some(crossing(a, b, |x| !above(x))),
                (Some(left), false) => {
                    let right = crossing(a, b, above);
                    let mut peaks = Vec::new();
                    let rising = |x| self.density.derivative(x) > 0.;
                    let mut u = left;
                    let mut up = rising(u);
                    while u < right {
                        let v = (u + h).min(right);
                        let next = rising(v);
                        if up && !next {
                            peaks.push(crossing(u, v, rising));
                        }
                        u = v;
                        up = next;
                    }
                    out.push(Island {
                        start: left,
                        end: right,
                        peaks,
                    });
                    start = None;
                }
                _ => {}
            }
        }
        Ok(out)
    }

    /// Read a single resolved bright crest. The shoulders use a common
    /// handedness. Reversing that convention exchanges early and late.
    pub fn light(&self, arc: &Island, aperture: f64) -> Result<Light> {
        if !(aperture > 0. && aperture < 0.5 * TAU) {
            return Err("invalid aperture");
        }
        let x = arc.crest().ok_or("unresolved light")?;
        let light = Light {
            early: self.intensity(x - aperture),
            crest: self.intensity(x),
            late: self.intensity(x + aperture),
        };
        light.contrast()?;
        Ok(light)
    }
}

/// Two weak outgoing bands. These are powers per unit readout coupling,
/// in a passive measurement limit. No stored photons or battery.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glow {
    pub early: f64,
    pub late: f64,
}

impl Glow {
    pub fn contrast(self) -> Option<f64> {
        let sum = self.early + self.late;
        (self.early >= 0. && self.late >= 0. && sum > 0. && sum.is_finite())
            .then(|| (self.late - self.early) / sum)
    }
}

impl Motion {
    /// Local response of the motion itself, with no finding or naming of
    /// peaks. The excess intensity is divided between two side bands in
    /// proportion to the two illuminated shoulders.
    pub fn glow(&self, phase: f64, floor: f64, aperture: f64) -> Result<Glow> {
        if !(phase.is_finite()
            && floor.is_finite()
            && floor > 1.
            && aperture > 0.
            && aperture < 0.5 * TAU)
        {
            return Err("invalid radiative aperture");
        }
        let power = self.intensity(phase) - floor;
        if power <= 0. {
            return Ok(Glow::default());
        }
        let early = self.intensity(phase - aperture);
        let late = self.intensity(phase + aperture);
        if !(early >= 0. && late >= 0. && early + late > 0.) {
            return Err("unresolved side bands");
        }
        Ok(Glow {
            early: power * early / (early + late),
            late: power * late / (early + late),
        })
    }

    fn quadrature(aperture: f64, panels: usize) -> Result {
        if !(aperture > 0. && aperture < 0.5 * TAU) {
            return Err("invalid aperture");
        }
        if !(2..=4096).contains(&panels) || !panels.is_multiple_of(2) {
            return Err("use an even number of integration panels");
        }
        Ok(())
    }

    /// Radiation collected over one arc. Splitting the quadrature at gate
    /// crossings avoids spurious odd signals from a fixed sampling grid.
    /// The integral includes all phases of the arc, even for two maxima.
    pub fn radiance(&self, arc: &Island, floor: f64, aperture: f64, panels: usize) -> Result<Glow> {
        Self::quadrature(aperture, panels)?;
        let h = arc.width() / panels as f64;
        let mut total = Glow::default();
        for k in 0..=panels {
            let weight = if k == 0 || k == panels {
                1.
            } else if k % 2 == 1 {
                4.
            } else {
                2.
            };
            let local = self.glow(arc.start + h * k as f64, floor, aperture)?;
            total.early += weight * local.early;
            total.late += weight * local.late;
        }
        let scale = h / (3. * TAU);
        Ok(Glow {
            early: total.early * scale,
            late: total.late * scale,
        })
    }

    /// Weak, unaddressed common reception in the limit of instantaneous
    /// uniform mixing. No counting, separate peak weights, or labels.
    pub fn ambient(
        &self,
        floor: f64,
        aperture: f64,
        samples: usize,
        panels: usize,
    ) -> Result<Glow> {
        Self::quadrature(aperture, panels)?;
        let mut total = Glow::default();
        for arc in self.islands(floor, samples)? {
            let x = self.radiance(&arc, floor, aperture, panels)?;
            total.early += x.early;
            total.late += x.late;
        }
        Ok(total)
    }
}
