//! An observer of an ordered curve in eight coordinates. There are no
//! dates, gaps, incident fields, mechanical rates or source labels here.
use crate::{eye::Pose, Pair, Result};

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub pose: Pose,
    pub stretch: Pair,
}

impl View {
    pub fn values(self) -> [f64; 8] {
        let [a, b, c, d, e, f] = self.pose.values();
        [a, b, c, d, e, f, self.stretch.0, self.stretch.1]
    }

    /// A control with a scale change at a fixed mark. The input
    /// positions are already rounded. The observer does not know the
    /// mark or either gain. Only the first longitudinal channel changes.
    pub fn graduated(mut self, gain: f64, knee: f64) -> Result<Self> {
        if !(0.125..=8.).contains(&gain) || !(0.0..=32.).contains(&knee) {
            return Err("invalid ruler");
        }
        self.stretch.0 += (gain - 1.) * self.stretch.0.min(knee);
        Self::from_values(self.values())
    }

    pub fn from_values([a, b, c, d, e, f, x, y]: [f64; 8]) -> Result<Self> {
        if !(x.abs() <= 1024. && y.abs() <= 1024.) {
            return Err("invalid extension");
        }
        Ok(Self {
            pose: Pose::from_values([a, b, c, d, e, f])?,
            stretch: Pair(x, y),
        })
    }
}

/// Differentiate against one varying coordinate, locally rescaled to
/// run from zero to one. Never treat the frame number as elapsed time.
fn tangent(w: &[View]) -> Option<[f64; 8]> {
    let p: [_; 9] = std::array::from_fn(|i| w[i].values());
    let range = |j: usize| p[8][j] - p[0][j];
    let k = (0..6).max_by(|&i, &j| range(i).abs().total_cmp(&range(j).abs()))?;
    if range(k).abs() < 1e-8 {
        return None;
    }
    let s = p.map(|q| (q[k] - p[0][k]) / range(k));
    if s.windows(2).any(|z| z[1] - z[0] < 0.01) {
        return None;
    }
    let mut v = [0.; 8];
    // The derivative of each off-centre Lagrange basis at s[4].
    // Subtract the centre value first to avoid a large constant term.
    const OTHERS: [usize; 8] = [0, 1, 2, 3, 5, 6, 7, 8];
    for i in OTHERS {
        let mut a = 1. / (s[i] - s[4]);
        for j in OTHERS {
            if i != j {
                a *= (s[4] - s[j]) / (s[i] - s[j])
            }
        }
        for (j, x) in v.iter_mut().enumerate() {
            *x += a * (p[i][j] - p[4][j]);
        }
    }
    Some(v)
}

#[derive(Clone, Copy)]
struct Slope {
    r: f64,
    v: Pair,
    d: Pair,
}
impl Slope {
    fn incoming(self) -> f64 {
        (self.v + self.d).norm2()
    }
}
fn slopes(w: &[View]) -> Option<[Slope; 2]> {
    let [a, b, c, d, alpha, beta, x, y] = tangent(w)?;
    if x < 1e-11 || y < 1e-11 {
        return None;
    }
    let mid = w[4].pose;
    let angle = mid.angle.1;
    let [left, right] = mid.x;
    let db = right.rotate(angle) * (alpha * 0.5);
    let dc = (right.turn() * beta - left.rotate(-angle) * alpha) * 0.5;
    Some([
        Slope {
            r: x,
            v: Pair(a, b),
            d: db,
        },
        Slope {
            r: y,
            v: Pair(c, d),
            d: dc,
        },
    ])
}

fn row(w: &[View]) -> Option<[f64; 4]> {
    let [b, c] = slopes(w)?;
    let (x, y) = (b.r, c.r);
    let (p, q) = (b.v, c.v);
    // A small incident velocity on BOTH arms is necessary.
    if b.incoming() > 1e-10 * p.norm2() || c.incoming() > 1e-10 * q.norm2() {
        return None;
    }
    let (f, g) = (p.norm2() / x, q.norm2() / y);
    // m_B F_B - gamma m_C F_C + gamma r_C = r_B. Divide
    // through by F_B+F_C to remove the size of this local step.
    let unit = f + g;
    let r = [f / unit, -g / unit, y / unit, x / unit];
    r.iter().all(|v| v.is_finite()).then_some(r)
}

#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub drift: f64,
    pub mobility: Pair,
    pub used: usize,
    /// Smallest fraction of a column left after projection.
    pub independence: f64,
    /// Largest relative equation residual on the withheld rows.
    pub residual: f64,
    /// Open interval for the physical (1+U)/(1-U). The fitted
    /// ratio can lie outside this interval when the rulers differ.
    admissible: Pair,
}

fn norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

// Thin QR, using the first three columns of every other row.
// Reorthogonalize because two almost parallel columns are common.
fn fit(rows: &[[f64; 4]]) -> Option<Wind> {
    if rows.len() < 24 {
        return None;
    }
    let mut a: [[f64; 4]; 3] = [[0.; 4]; 3];
    let mut basis: Vec<Vec<f64>> = vec![];
    let mut independence = 1.0_f64;
    for k in 0..4 {
        let mut col: Vec<_> = rows.iter().step_by(2).map(|r| r[k]).collect();
        let size = norm(&col);
        if size <= 0. {
            return None;
        }
        for _ in 0..2 {
            for (j, u) in basis.iter().enumerate() {
                let dot: f64 = col.iter().zip(u).map(|(x, y)| x * y).sum();
                a[j][k] += dot;
                for (x, y) in col.iter_mut().zip(u) {
                    *x -= dot * y
                }
            }
        }
        if k == 3 {
            break;
        }
        let length = norm(&col);
        independence = independence.min(length / size);
        if independence < 1e-9 {
            return None;
        }
        a[k][k] = length;
        basis.push(col.iter().map(|x| x / length).collect());
    }
    let gamma = a[2][3] / a[2][2];
    let right = (a[1][3] - gamma * a[1][2]) / a[1][1];
    let left = (a[0][3] - gamma * a[0][2] - right * a[0][1]) / a[0][0];
    if ![gamma, left, right]
        .iter()
        .all(|x| x.is_finite() && *x > 0.)
    {
        return None;
    }
    let drift = (gamma - 1.) / (gamma + 1.);
    if drift.abs() >= 1. {
        return None;
    }
    let mut residual = 0.0_f64;
    let mut admissible = Pair(0., f64::INFINITY);
    for (i, &[f, g, y, x]) in rows.iter().enumerate() {
        // Observed in each ruler, these are s_B (1+U) H and
        // s_C (1-U) H. The physical velocity is still unknown.
        let b = left * f - x;
        let c = -right * g / gamma - y;
        if !(b > 0. && c > 0.) {
            return None;
        }
        admissible.0 = admissible.0.max(y / c);
        admissible.1 = admissible.1.min(b / x);
        if i % 2 == 1 {
            let e = (left * f + right * g + gamma * y - x).abs() / (x + gamma * y);
            residual = residual.max(e)
        }
    }
    let mobility = Pair(left, right / gamma);
    (residual.is_finite() && mobility.finite() && admissible.0 < admissible.1).then_some(Wind {
        admissible,
        drift,
        mobility,
        used: rows.len(),
        independence,
        residual,
    })
}

/// Use the same local tests on the illuminated and quiet parts of
/// the record. Exclude the faintest tail of the response
/// using the weaker of the two normalized longitudinal increments.
fn coefficients(curve: &[View]) -> Option<Wind> {
    let mut rows: Vec<_> = curve.windows(9).filter_map(row).collect();
    let peak = rows.iter().map(|r| r[2].min(r[3])).fold(0., f64::max);
    rows.retain(|r| r[2].min(r[3]) >= peak * 0.02);
    fit(&rows)
}

impl Wind {
    fn subsonic(self, u: f64) -> bool {
        let ratio = (1. + u) / (1. - u);
        self.admissible.0 < ratio && ratio < self.admissible.1
    }

    pub fn accepted(self) -> bool {
        self.residual <= 0.01
    }
}

/// Under the shared-scale hypothesis the apparent velocity must
/// itself be admissible. Retain diagnostics for large residuals.
pub fn trial(curve: &[View]) -> Option<Wind> {
    coefficients(curve).filter(|w| w.subsonic(w.drift))
}

/// Only a fit that also predicts the withheld rows is a reading.
pub fn wind(curve: &[View]) -> Option<Wind> {
    trial(curve).filter(|fit| fit.accepted())
}

// Use one simultaneously illuminated tangent with the coefficients
// from the dark arc. The shared local curve parameter cancels again.
fn illuminated([b, c]: [Slope; 2], dark: Wind) -> Option<f64> {
    let g = (1. + dark.drift) / (1. - dark.drift);
    let arms = [(b, dark.mobility.0, g), (c, dark.mobility.1, 1.)];
    let mut lo = 0f64;
    let mut hi = 0f64;
    let mut product = 1.;
    for (s, m, k) in arms {
        let r = s.r;
        let p = s.incoming();
        let d = s.d.norm2();
        // Both incoming components must be resolved well above the
        // estimated numerical floor at the same point.
        if p <= 1e-4 * (s.v.norm2() + d) {
            return None;
        }
        lo = lo.max((m * d / r - r) / k);
        hi = hi.max(2. * m * d / (r * k));
        product *= r + 2. * m * p / r;
    }
    // At hi, q_i >= r_i / (2 M_i), and the right side exceeds
    // the above product. lo is the last pole or zero.
    hi = hi.max(2. * (product / g).sqrt());
    if !hi.is_finite() || hi <= lo {
        return None;
    }
    let z = |j: usize, h: f64| {
        let (s, m, k) = arms[j];
        let q = s.r / m - s.d.norm2() / (k * h + s.r);
        if q <= 0. {
            f64::INFINITY
        } else {
            s.r + s.incoming() / q
        }
    };
    for _ in 0..56 {
        let mid = (hi + lo) / 2.;
        if z(0, mid) * z(1, mid) > g * mid * mid {
            lo = mid
        } else {
            hi = mid
        }
    }
    let gamma = z(1, hi) / hi;
    let drift = (gamma - 1.) / (gamma + 1.);
    (drift.abs() < 1.).then_some(drift)
}

#[derive(Clone, Copy, Debug)]
pub struct Overlap {
    pub samples: usize,
    pub low: f64,
    pub median: f64,
    pub high: f64,
    pub subsonic: bool,
}
impl Overlap {
    pub fn accepted(self) -> bool {
        self.subsonic && self.samples >= 24 && self.high - self.low <= 0.001
    }
}

/// The central 80% of single-tangent estimates. Never substitute a
/// velocity of zero for an absent dark fit or a missing overlap.
pub fn overlap(curve: &[View]) -> Option<Overlap> {
    // An apparent wind can violate the speed limit even when the
    // true wind respects it. Test the recovered ratio below.
    let dark = coefficients(curve).filter(|w| w.accepted())?;
    let mut values: Vec<_> = curve
        .windows(9)
        .filter_map(slopes)
        .filter_map(|s| illuminated(s, dark))
        .collect();
    let samples = values.len();
    if samples == 0 {
        return None;
    }
    values.sort_by(f64::total_cmp);
    Some(Overlap {
        samples,
        low: values[samples / 10],
        median: values[samples / 2],
        high: values[9 * samples / 10],
        subsonic: dark.subsonic(values[samples / 2]),
    })
}

// A constructed tangent with two independent marks, arbitrary optical
// polarization and a shared change of parameter. No curve fitting here.
#[test]
fn a_single_lit_tangent_breaks_the_constant_scale_ambiguity() {
    use crate::law::{Material, Motion};
    let state = Motion {
        x: [Pair(0.23, 0.43), Pair(-0.35, 0.19)],
        angle: Pair(0.36, 0.9),
        rate: Pair(-0.33, 0.62),
        ..Motion::default()
    };
    let input = [Pair(0.32, -0.15), Pair(0.18, 0.74)];
    for drift in [-0.5, -0.2, 0., 0.125, 0.5] {
        let m = Material {
            mobility: Pair(0.71, 0.13),
            drift,
            ..Material::FREE
        };
        let f = state.meet(m, input).unwrap();
        for (s, t, c, h) in [
            (0.25, 2., 0.4, 0.75),
            (7., 0.18, 2.1, 10.),
            (1., 1., 1., 1.),
        ] {
            let effective = s / t * (1. + drift) / (1. - drift);
            let fit = Wind {
                drift: (effective - 1.) / (effective + 1.),
                mobility: Pair(m.mobility.0 * s * s, m.mobility.1 * t * t) * (1. / (c * c)),
                used: 0,
                admissible: Pair(0., f64::INFINITY),
                independence: 1.,
                residual: 0.,
            };
            let slope = |i: usize, u: f64, w: f64, scale: f64| Slope {
                r: h * scale * w,
                v: f.change.x[i] * (c * h),
                d: f.return_wave[i] * (-(1. + u + w) * c * h),
            };
            let tangents = [
                slope(0, drift, f.change.stretch.0, s),
                slope(1, -drift, f.change.stretch.1, t),
            ];
            let reading = illuminated(tangents, fit).unwrap();
            assert!((reading - drift).abs() < 1e-12);
        }
    }
}

#[test]
fn unequal_scales_can_put_an_apparent_speed_outside_the_subsonic_interval() {
    // A stationary base. The B ruler reports four times the extension.
    // Unit mobilities therefore appear as 16 and 1. All true retreat
    // speeds are below 1, while B regularly exceeds 1/4.
    let rows: Vec<_> = (0..32)
        .map(|j| {
            let x = 4. * (0.32 + (j % 4) as f64 * 0.01);
            let y = 0.02 + (j % 3) as f64 * 0.01;
            [(x + 4.) / 16., -(y + 1.), y, x]
        })
        .collect();
    let w = fit(&rows).unwrap();
    assert!((w.drift - 0.6).abs() < 1e-10 && w.accepted());
    assert!(w.subsonic(0.) && !w.subsonic(w.drift));
    assert!(!w.subsonic(-0.99));
}

#[test]
fn proportional_rates_do_not_supply_three_independent_columns() {
    let rows: Vec<_> = (1..=32)
        .map(|k| {
            let r = k as f64 / 100.;
            [1. + r, -(1. + 2. * r), 2. * r, r]
        })
        .collect();
    assert!(fit(&rows).is_none());
}

// A laboratory control for the rank test. The position reader never
// receives these derivatives. Vary the local parameter on every row.
#[test]
fn exact_tangents_separate_a_bad_finite_difference_from_a_missing_signal() {
    use crate::{
        experiment::CARRIAGE,
        law::Material,
        solver::observe,
        source::{Source, Stroke},
    };
    let light = Source {
        stroke: Stroke::Closed,
        ..Source::LEVEL
    }
    .prepare(512)
    .unwrap();
    for drift in [-0.375, -0.25, -0.125, 0., 0.125, 0.25, 0.375] {
        let m = Material { drift, ..CARRIAGE };
        let mut data = vec![];
        observe(&light, m, 16., 512, |frame| {
            let t = frame.launch(m);
            if t.0.min(t.1) <= light.last() {
                return;
            }
            let f = frame.motion.meet(m, light.field(t).unwrap()).unwrap();
            let Pair(x, y) = f.change.stretch;
            if x.min(y) < 1e-9 {
                return;
            }
            let h = 1. + (data.len() % 7) as f64;
            data.push([
                h * f.change.x[0].norm2() / x,
                -h * f.change.x[1].norm2() / y,
                h * y,
                h * x,
            ]);
        })
        .unwrap();
        let known = fit(&data).unwrap();
        assert!((known.drift - drift).abs() < 1e-7, "{drift}: {known:?}");
    }
}
