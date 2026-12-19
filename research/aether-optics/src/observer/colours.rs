//! Optional second optical mode. Both speeds, the ruler shape and the
//! laboratory velocity are unknown. The four exposures must use the same
//! instrument, motion and clock, with an instantaneous change at the mirror.

use super::Counts;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// Complete round trips labelled by outgoing and returning mode.
#[derive(Clone, Copy, Debug)]
pub struct ColourScan {
    pub aa: Counts,
    pub ab: Counts,
    pub ba: Counts,
    pub bb: Counts,
}

#[derive(Clone, Copy, Debug)]
pub struct ColourFit {
    /// Inferred slow/fast propagation speed ratio.
    pub ratio: f64,
    /// Inferred drift as a fraction of the faster wave speed.
    pub beta: f64,
    /// Outer bounds due to finite counters under the two-mode model.
    pub bounds: [f64; 2],
    /// Direction of the signed projections on the carried X and Y marks.
    /// It equals the motion angle for rigid or freely equilibrated supports.
    pub projection_rad: Option<f64>,
    /// Maximum angular error from count bins, if a direction is resolved.
    pub projection_error_rad: Option<f64>,
}

/// Centre and conservative radius of a positive time-ratio bin.
#[derive(Clone, Copy)]
struct Bin {
    value: f64,
    error: f64,
}

fn bins(c: Counts) -> [Bin; 4] {
    c.returns.map(|n| {
        let half = f64::from(c.ticks) * 0.5;
        let lo = half / (f64::from(n) + 1.);
        let hi = half / f64::from(n);
        Bin {
            value: (hi + lo) * 0.5,
            error: (hi - lo) * 0.5 + hi * 1e-12,
        }
    })
}

/// Squared round-trip ratios on nominal unit directions form a quadratic
/// form. Its entries are recovered from the four local marks.
struct Metric {
    x: f64,
    y: f64,
    xy: f64,
    error: f64,
}

impl Metric {
    fn read(times: [Bin; 4]) -> Result<Self, &'static str> {
        let [x, d, y, a] = times.map(|t| t.value * t.value);
        let e = times.map(|t| t.error * (2. * t.value + t.error));
        if (x + y - d - a).abs() > e.iter().sum::<f64>() {
            return Err("four marks disagree with an affine instrument");
        }
        Ok(Self {
            x,
            y,
            xy: 0.5 * (d - a),
            // Row-sum bound on the spectral norm of any perturbation.
            error: e[0].max(e[2]) + 0.5 * (e[1] + e[3]),
        })
    }

    fn det(&self) -> f64 {
        self.x * self.y - self.xy * self.xy
    }

    fn min_eigenvalue(&self) -> f64 {
        2. * self.det() / (self.x + self.y + (self.x - self.y).hypot(2. * self.xy))
    }

    // Smaller root of det(slow − r fast) = 0. Use the symmetric
    // form of the discriminant after whitening the fast metric.
    fn relative_min(&self, slow: &Self) -> f64 {
        let k = self.xy / self.x;
        let m = self.det() / self.x;
        let a = slow.x / self.x;
        let b = (slow.xy - k * slow.x) / self.det().sqrt();
        let d = (slow.y - 2. * k * slow.xy + k * k * slow.x) / m;
        2. * (slow.det() / self.det()) / (a + d + (a - d).hypot(2. * b))
    }
}

impl ColourScan {
    /// Self-calibrated two-mode fit. `None` includes indistinguishable
    /// modes and bins too wide for a stable inversion. A zero speed and
    /// an unresolved direction are possible even for distinct modes.
    pub fn fit(self) -> Result<Option<ColourFit>, &'static str> {
        let all = [self.aa, self.ab, self.ba, self.bb];
        if self.aa.ticks == 0
            || all
                .iter()
                .any(|c| c.ticks != self.aa.ticks || c.returns.contains(&0))
        {
            return Err("need four complete exposures with equal tick counts");
        }
        let total = |c: Counts| c.returns.map(u32::from).iter().sum::<u32>();
        let [fast, fs, sf, slow] = if total(self.aa) >= total(self.bb) {
            all
        } else {
            [self.bb, self.ba, self.ab, self.aa]
        };
        let [f, ab, ba, s] = [fast, fs, sf, slow].map(bins);
        let mut p = [0.; 4];
        let mut err = [0.; 4];
        for i in 0..4 {
            // Swapping modes between legs must leave the four-leg sum
            // unchanged. Positive delay at a converter would violate it.
            if fast.returns[i] < slow.returns[i]
                || (ab[i].value + ba[i].value - f[i].value - s[i].value).abs()
                    > ab[i].error + ba[i].error + f[i].error + s[i].error
            {
                return Err("incompatible two-mode paths");
            }
            p[i] = ba[i].value - ab[i].value;
            err[i] = ba[i].error + ab[i].error;
        }
        // The diagonal mixed paths must independently reproduce the
        // signed projections read on the other two marks.
        for (i, sign) in [(1, 1.), (3, -1.)] {
            if (p[i] - (sign * p[0] + p[2]) * FRAC_1_SQRT_2).abs()
                > err[i] + (err[0] + err[2]) * FRAC_1_SQRT_2
            {
                return Err("mixed echoes disagree on their projections");
            }
        }
        let a = Metric::read(f)?;
        let b = Metric::read(s)?;
        let m = a.min_eigenvalue();
        if m <= a.error || b.min_eigenvalue() <= b.error {
            return Ok(None);
        }
        // R is the smallest generalized eigenvalue. It is independent
        // of the common affine deformation and the clock period.
        let r = a.relative_min(&b);
        let dr = (b.error + r * a.error) / (m - a.error);
        if r - dr <= 1. {
            return Ok(None);
        }
        // A common rest frame implies B = r A + r ppᵀ/(r-1).
        // Reject a detectable inconsistency even if both metrics alone
        // would describe plausible anisotropic rulers.
        let (rmin, rmax) = (r - dr, r + dr);
        for i in 0..4 {
            let min = rmin * (f[i].value - f[i].error).powi(2)
                + rmax / (rmax - 1.) * (p[i].abs() - err[i]).max(0.).powi(2);
            let max = rmax * (f[i].value + f[i].error).powi(2)
                + rmin / (rmin - 1.) * (p[i].abs() + err[i]).powi(2);
            if (s[i].value + s[i].error).powi(2) < min || (s[i].value - s[i].error).powi(2) > max {
                return Err("echoes violate the common-frame constraint");
            }
        }
        let [x, _, y, _] = p;
        let dp = err[0].hypot(err[2]);
        let z = ((a.y * x * x - 2. * a.xy * x * y + a.x * y * y) / a.det()).sqrt();
        let alpha = a.error / m;
        let dz = dp / m.sqrt();
        let lo = (z - dz).max(0.) / (1. + alpha).sqrt() / (r + dr - 1.);
        let hi = (z + dz) / (1. - alpha).sqrt() / (r - dr - 1.);
        if lo >= 1. {
            return Err("mixed echoes exceed the propagation limit");
        }
        let beta = z / (r - 1.);
        if beta >= 1. || (lo == 0. && hi >= 1.) {
            return Ok(None);
        }
        let ratio = ((1. + (r - 1.) * beta * beta) / r).sqrt();
        let resolved = x.hypot(y) > dp;
        Ok(Some(ColourFit {
            beta,
            ratio,
            bounds: [lo, hi.min(1.)],
            projection_rad: resolved.then(|| y.atan2(x).rem_euclid(TAU)),
            projection_error_rad: resolved.then(|| (dp / x.hypot(y)).asin()),
        }))
    }
}
