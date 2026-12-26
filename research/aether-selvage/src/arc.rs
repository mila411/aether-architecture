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

fn row(w: &[View]) -> Option<[f64; 4]> {
    let [a, b, c, d, alpha, beta, x, y] = tangent(w)?;
    if x < 1e-11 || y < 1e-11 {
        return None;
    }
    let mid = w[4].pose;
    let angle = mid.angle.1;
    let [left, right] = mid.x;
    let db = right.rotate(angle) * (alpha * 0.5);
    let dc = (right.turn() * beta - left.rotate(-angle) * alpha) * 0.5;
    let (p, q) = (Pair(a, b), Pair(c, d));
    // A small incident velocity on BOTH arms is necessary.
    if (p + db).norm2() > 1e-10 * p.norm2() || (q + dc).norm2() > 1e-10 * q.norm2() {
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
    for (i, &[f, g, y, x]) in rows.iter().enumerate() {
        // The inferred time increment must be positive and the
        // two ends must remain slower than their incoming waves.
        let h = (left * f - x) / (1. + drift);
        let k = (-right * g / gamma - y) / (1. - drift);
        if x >= h * (1. - drift) || y >= k * (1. + drift) {
            return None;
        }
        if i % 2 == 1 {
            let e = (left * f + right * g + gamma * y - x).abs() / (x + gamma * y);
            residual = residual.max(e)
        }
    }
    let mobility = Pair(left, right / gamma);
    (residual.is_finite() && mobility.finite()).then_some(Wind {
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
/// Returns diagnostics even if validation later rejects the fit.
pub fn trial(curve: &[View]) -> Option<Wind> {
    let mut rows: Vec<_> = curve.windows(9).filter_map(row).collect();
    let peak = rows.iter().map(|r| r[2].min(r[3])).fold(0., f64::max);
    rows.retain(|r| r[2].min(r[3]) >= peak * 0.02);
    fit(&rows)
}

impl Wind {
    pub fn accepted(self) -> bool {
        self.residual <= 0.01
    }
}

/// Only a fit that also predicts the withheld rows is a reading.
pub fn wind(curve: &[View]) -> Option<Wind> {
    trial(curve).filter(|fit| fit.accepted())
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
