//! The far observer. A partially returning mirror can terminate its
//! transverse motion in a matched shaft. Its work replaces absorption.
//! No launch setting, remote energy, arrival date or drag law is known.
#[derive(Clone, Copy, Debug, Default)]
pub struct TipReading {
    pub along: f64,
    pub across: f64,
    pub drag_work: f64,
    pub absorbed: f64,
}
impl TipReading {
    /// Constant velocity on a flat pulse, calibrated displacement
    /// scales, separate work meters and known amplitude reflectance.
    /// Both quadratic roots have to be considered.
    pub fn candidates(self, r: f64) -> Vec<f64> {
        if !(r > 0.
            && r < 1.
            && [self.along, self.across, self.drag_work, self.absorbed]
                .iter()
                .all(|v| v.is_finite() && *v > 0.))
        {
            return vec![];
        }
        let a = self.absorbed / ((1. + r) * self.across);
        let speed = self.along * (1. - r) * a / self.across;
        let c = self.drag_work / (self.along * a * a);
        let b = 1. - r * r;
        let disc = b * b - 4. * c * (1. + r * r - c);
        // Unresolved near a double root.
        if !(c > 0. && disc.is_finite() && disc > 1e-12 * c * c && speed > 0.) {
            return vec![];
        }
        [-1., 1.]
            .into_iter()
            .filter_map(|sign| {
                let v = (-b + sign * disc.sqrt()) / (2. * c);
                let u = v - speed;
                (v.abs() < 1. - 1e-9 && u.abs() < 1. - 1e-9).then_some(u)
            })
            .collect()
    }
}

/// Keep one speed only when all the available local readings allow it.
pub fn far_speed(rows: &[(TipReading, f64)]) -> Option<f64> {
    let (first, r) = rows.first()?;
    let mut allowed = first.candidates(*r);
    for (v, r) in &rows[1..] {
        let possible = v.candidates(*r);
        allowed.retain(|x| possible.iter().any(|y| (x - y).abs() < 1e-8));
    }
    match allowed.as_slice() {
        [u] => Some(*u),
        _ => None,
    }
}
