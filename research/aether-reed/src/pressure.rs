//! Fit a constitutive law using a reflected half and a transmitted
//! half. Both the fit and its hypotheses can be challenged separately.
use crate::{
    reader::{elapsed, Strip},
    Pair, Run,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    /// Local Y and X between the stroke and its own reflected mark.
    pub own: Vec<Pair>,
    pub reports: Strip,
}

#[derive(Clone, Copy, Debug)]
pub struct Fit {
    pub extension: f64,
    pub drift: f64,
    pub leverage: f64,
    pub mismatch: f64,
}
#[derive(Clone, Copy)]
struct Segment {
    width: f64,
    gain: f64,
    pressure: f64,
}

impl Record {
    /// Assume that only the measured reports push the surface, the
    /// power split is equal, and the resistance is B v. The two
    /// coefficients and the unit round trip are material calibrations.
    pub fn fit(&self, side: usize, k: f64, drag: f64) -> Option<Fit> {
        if self.own.len() < 2 || self.reports.samples.len() < 9 || !(k > 0. && drag > 0.) {
            return None;
        }
        let mut extension = -1.;
        for p in self.own.windows(2) {
            extension += elapsed(p[0], p[1], side)?;
        }
        let measures = self.reports.read(side)?;
        let echo = if self.reports.other_first {
            self.reports.samples.last()?
        } else {
            self.reports.samples.first()?
        };
        let anchor = *self.own.last()?;
        if !(extension >= 0.
            && (echo.guide - anchor.0).abs() < 1e-10
            && (echo.mass - anchor.1).abs() < 1e-10)
        {
            return None;
        }
        let mut z = extension;
        if self.reports.other_first {
            z -= measures.apparent.abs() - measures.incident.abs();
        }
        let mut parts = vec![];
        for p in self.reports.samples.windows(2) {
            let [a, b] = [p[0], p[1]];
            let width = elapsed(Pair(a.guide, a.mass), Pair(b.guide, b.mass), side)?;
            let area = b.area - a.area;
            let gain = (b.dose - a.dose) / area;
            let dz = width * (1. - gain);
            // At a half split J I = 2 d(area)/dr.
            let pressure = 2. * area / width - k * (z + 0.5 * dz);
            parts.push(Segment {
                width,
                gain,
                pressure,
            });
            z += dz;
            if z < 0. {
                return None;
            }
        }
        let residual = |alpha: f64, absolute: bool| {
            let mut integral = 0.;
            for s in &parts {
                let v = (1. - s.gain) / (s.gain + alpha * (1. - s.gain));
                let err = s.pressure - drag * v;
                integral += s.width * if absolute { err.abs() } else { err };
            }
            integral
        };
        let (mut lo, mut hi) = (0.25, 0.75);
        let a = residual(lo, false);
        let b = residual(hi, false);
        let leverage = b - a;
        if !(a <= 0. && b >= 0. && leverage > 1e-10) {
            return None;
        }
        for _ in 0..40 {
            let m = 0.5 * (lo + hi);
            if residual(m, false) < 0. {
                lo = m
            } else {
                hi = m
            }
        }
        let mismatch = residual((lo + hi) * 0.5, true);
        Some(Fit {
            extension,
            drift: lo + hi - 1.,
            leverage,
            mismatch,
        })
    }
}
impl Run {
    pub fn pressure(&self, side: usize, marks: usize) -> Option<Record> {
        if self.bench.meter.reflect != 0.5 {
            return None;
        }
        let p = self.catches.get(side)?;
        let lo = self.at(side, p.own?)?;
        let hi = self.at(side, p.echo?)?;
        let own = self
            .positions(side, lo, hi, marks)?
            .iter()
            .map(|s| Pair(s.dials.here, s.mass))
            .collect();
        Some(Record {
            own,
            reports: self.strip(side, marks)?,
        })
    }
}

/// A post-only pressure experiment. The nonlinear copy is fitted
/// before launch, without observing any trajectory.
pub fn specimen(drift: f64, skew: f64, n: usize) -> crate::Bench {
    let mut b = crate::Bench {
        drift,
        n,
        mount: crate::Mount::Split,
        extra: true,
        ..crate::Bench::default()
    };
    b.post = crate::fold::Slide {
        stiffness: 0.1,
        drag: 0.5,
        skew,
    };
    b.clock.skew = skew;
    b.meter.reflect = 0.5;
    b.meter.outlet = crate::contact::Return::Hold;
    b
}
