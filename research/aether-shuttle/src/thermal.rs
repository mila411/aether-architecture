//! Motion and heat at the divider. The reader never receives a date,
//! the scale of the slide, the lamp setting or a reference velocity.
use crate::{
    bridge::Place,
    shuttle::{experiment, Trial, FEE, STROKE},
    Pair, Result,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Sample {
    pub x: Pair,
    pub z: Pair,
    pub angle: f64,
    pub slide: f64,
    pub heat: f64,
    pub work: f64,
}
impl Sample {
    pub fn values(self) -> [f64; 8] {
        [
            self.x.0, self.x.1, self.z.0, self.z.1, self.angle, self.slide, self.heat, self.work,
        ]
    }
    pub fn new(v: [f64; 8]) -> Self {
        let [x, y, z, t, angle, slide, heat, work] = v;
        Self {
            x: Pair(x, y),
            z: Pair(z, t),
            angle,
            slide,
            heat,
            work,
        }
    }
    fn here(s: Place) -> Self {
        Self {
            x: s.bearing.plane,
            z: s.bearing.near,
            angle: s.bearing.angle,
            slide: s.bearing.slide,
            heat: s.ledger.slide,
            work: s.shaft.work,
        }
    }
    fn between(self, b: Self, f: f64) -> Self {
        let (x, y) = (self.values(), b.values());
        Self::new(std::array::from_fn(|i| x[i] + (y[i] - x[i]) * f))
    }
    fn terminal(self) -> Pair {
        let (s, c) = self.angle.sin_cos();
        self.x * c + self.z * s
    }
}

/// Stop at 7/16 radians of local motion or 13/16 with a second lamp. A turn back
/// contributes positive travel. No external cadence appears on the pipe.
pub fn sample(u: f64, n: usize, marks: usize, extra: bool) -> Result<Vec<Sample>> {
    Ok(observe(u, n, marks, extra)?.1)
}
/// Both the clock marks and the thermal strip belong to the same run.
pub fn observe(u: f64, n: usize, marks: usize, extra: bool) -> Result<(Trial, Vec<Sample>)> {
    observe_at(u, n, marks, extra, FEE)
}
/// The split between the matched shaft and report is known at the divider.
pub fn observe_at(
    u: f64,
    n: usize,
    marks: usize,
    extra: bool,
    fee: f64,
) -> Result<(Trial, Vec<Sample>)> {
    if !(64..=8192).contains(&marks) || marks % 16 != 0 || !(64..=8192).contains(&n) {
        return Err("unsupported local exposure");
    }
    let mut out = vec![];
    let mut prev = Sample::default();
    let mut arc = 0.;
    let total = marks * (if extra { 13 } else { 7 }) / 16;
    let trial = experiment(u, STROKE, fee, 3, n, extra, |p| {
        if out.len() >= total {
            return;
        }
        let x = Sample::here(p);
        let turn = (x.angle - prev.angle).abs();
        while turn > 0. && out.len() < total {
            let next = (out.len() + 1) as f64 / marks as f64;
            if next > arc + turn {
                break;
            }
            out.push(prev.between(x, ((next - arc) / turn).clamp(0., 1.)));
        }
        arc += turn;
        prev = x;
    })?;
    if out.len() != total {
        return Err("last local mark was not reached");
    }
    Ok((trial, out))
}

#[derive(Clone, Copy, Debug)]
pub struct Interval {
    pub motion: f64,
    pub received: f64,
    pub reflected: f64,
    pub heat: f64,
}
impl Interval {
    pub fn read(a: Sample, b: Sample, kept: f64) -> Option<Self> {
        let de = (b.work - a.work) / kept;
        let q = b.heat - a.heat;
        let ds = b.slide - a.slide;
        if !(de > 1e-11 && q > 1e-12 && ds > 0. && kept > 0. && kept <= 1.) {
            return None;
        }
        let dt = (b.terminal() - a.terminal()).norm2() / de;
        let d = (b.z + a.z) * ((b.angle - a.angle) / 4.);
        let z = ds / dt;
        let i = (b.x - a.x + d).norm2() / dt;
        let r = d.norm2() / dt;
        [z, i, r, q].iter().all(|v| v.is_finite()).then_some(Self {
            motion: z,
            received: i,
            reflected: r,
            heat: q,
        })
    }
    pub fn dark(self) -> Option<f64> {
        if self.received > 1e-5 * self.reflected {
            return None;
        }
        let b = self.motion * (self.reflected / self.heat - 1.);
        (b > 0. && b.is_finite()).then_some(b)
    }
    pub fn lit(self, b: f64) -> Option<f64> {
        if self.received < self.reflected * 0.1 {
            return None;
        }
        let left = self.heat - self.reflected * self.motion / (b + self.motion);
        let l = self.motion * (1. + self.received / left);
        (l > self.motion && l.is_finite()).then_some(l)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Fit {
    pub lit: usize,
    pub dark: usize,
    pub forward: f64,
    pub backward: f64,
    pub drift: f64,
    pub spread: f64,
}
impl Fit {
    pub fn accepted(self) -> bool {
        self.spread < 0.02
    }
}
fn center(xs: &mut [f64]) -> Option<(f64, f64)> {
    if xs.len() < 8 {
        return None;
    }
    xs.sort_by(f64::total_cmp);
    let mid = xs[xs.len() / 2];
    let spread = (xs[xs.len() * 9 / 10] - xs[xs.len() / 10]) / mid;
    Some((mid, spread))
}

fn increments(samples: &[Sample], kept: f64) -> Option<Vec<Interval>> {
    if !samples
        .iter()
        .all(|s| s.values().iter().all(|v| v.is_finite()))
        || samples
            .windows(2)
            .any(|p| p[1].slide < p[0].slide || p[1].work < p[0].work || p[1].heat < p[0].heat)
    {
        return None;
    }
    let intervals = samples
        .windows(2)
        .filter_map(|v| Interval::read(v[0], v[1], kept))
        .collect::<Vec<_>>();
    Some(intervals)
}
pub fn infer(samples: &[Sample], kept: f64) -> Option<Fit> {
    solve(&increments(samples, kept)?)
}
fn solve(intervals: &[Interval]) -> Option<Fit> {
    let mut dark = intervals
        .iter()
        .filter_map(|r| r.dark())
        .collect::<Vec<_>>();
    let (backward, x) = center(&mut dark)?;
    let mut lit = intervals
        .iter()
        .filter_map(|r| r.lit(backward))
        .collect::<Vec<_>>();
    let (forward, y) = center(&mut lit)?;
    let drift = (backward - forward) / (backward + forward);
    (drift.abs() < 1.).then_some(Fit {
        lit: lit.len(),
        dark: dark.len(),
        forward,
        backward,
        drift,
        spread: x.max(y),
    })
}

/// A second brightness can identify a single unknown thermal efficiency.
/// The group assignment uses slide rates inferred from local motion.
/// There is no indication of which lamp is lit, or when.
#[derive(Clone, Copy, Debug)]
pub struct Calibration {
    pub captured: f64,
    pub fit: Fit,
}
pub fn calibrate(samples: &[Sample], kept: f64) -> Option<Calibration> {
    let parts = increments(samples, kept)?;
    let mut lit = parts
        .iter()
        .copied()
        .filter(|v| v.received > v.reflected * 0.1)
        .collect::<Vec<_>>();
    lit.sort_by(|a, b| a.motion.total_cmp(&b.motion));
    if lit.len() < 32 {
        return None;
    }
    let low = lit[lit.len() / 4].motion;
    let high = lit[3 * lit.len() / 4].motion;
    if high < low * 1.03 {
        return None;
    }
    let gap = |f: f64| {
        let corrected = |v: Interval| Interval {
            heat: v.heat / f,
            ..v
        };
        let mut dark = parts
            .iter()
            .filter_map(|&x| corrected(x).dark())
            .collect::<Vec<_>>();
        let (b, _) = center(&mut dark)?;
        let mut speeds = [Vec::new(), Vec::new()];
        for &v in &lit {
            if let Some(l) = corrected(v).lit(b) {
                speeds[usize::from(2. * v.motion > low + high)].push(l);
            }
        }
        Some(center(&mut speeds[1])?.0 - center(&mut speeds[0])?.0)
    };
    // A small margin beyond unity permits checking a nominally complete
    // meter. An extrapolation outside the physical range is rejected.
    let (mut lo, mut hi) = (0.5, 1.05);
    let s = gap(lo)?;
    if s * gap(hi)? > 0. {
        return None;
    }
    for _ in 0..28 {
        let mid = 0.5 * (lo + hi);
        if gap(mid)? * s > 0. {
            lo = mid
        } else {
            hi = mid
        }
    }
    let f = (lo + hi) / 2.;
    // A change of admissible rows could also change the sign.
    // Demand agreement at the candidate itself.
    if f > 1.002 || gap(f)?.abs() > 1e-7 * high {
        return None;
    }
    let corrected = parts
        .iter()
        .map(|&v| Interval {
            heat: v.heat / f,
            ..v
        })
        .collect::<Vec<_>>();
    let fit = solve(&corrected)?;
    Some(Calibration { captured: f, fit })
}

// Independent check on capture efficiency. Differentiate a smooth
// piece of the undated trace on a symmetric five-mark stencil.
// Dark intervals should lie on z D/Q = (B+z)/f. Small changes of z
// make a slope estimate very sensitive to curvature and roundoff.
pub fn dark_check(samples: &[Sample], kept: f64) -> Option<f64> {
    if !(kept > 0. && kept <= 1.) || samples.len() > 8192 {
        return None;
    }
    let mut cloud = Vec::new();
    for v in samples.windows(5) {
        let slope = |f: fn(Sample) -> f64| (8. * (f(v[3]) - f(v[1])) - (f(v[4]) - f(v[0]))) / 12.;
        let dx = Pair(slope(|s| s.x.0), slope(|s| s.x.1));
        let dy = Pair(slope(|s| s.terminal().0), slope(|s| s.terminal().1));
        let d = v[2].z * (0.5 * slope(|s| s.angle));
        let ds = slope(|s| s.slide);
        let heat = slope(|s| s.heat);
        let work = slope(|s| s.work) / kept;
        if heat <= 1e-12 || ds <= 0. || work <= 1e-11 || (dx + d).norm2() > 1e-5 * d.norm2() {
            continue;
        }
        let t = dy.norm2() / work;
        let z = ds / t;
        let y = z * d.norm2() / (t * heat);
        if z.is_finite() && y.is_finite() {
            cloud.push((z, y))
        }
    }
    if cloud.len() < 32 {
        return None;
    }
    cloud.sort_by(|l, r| l.0.total_cmp(&r.0));
    let k = cloud.len() / 4;
    let mut slopes = vec![];
    // Bound storage on long traces, independent of their values.
    let stride = k.div_ceil(192);
    for &(z, y) in cloud[..k].iter().step_by(stride) {
        for &(a, b) in cloud[cloud.len() - k..].iter().step_by(stride) {
            if a > z * 1.01 {
                slopes.push((b - y) / (a - z))
            }
        }
    }
    let m = center(&mut slopes)?.0;
    (m.is_finite() && m > 0.).then_some(m.recip())
}
