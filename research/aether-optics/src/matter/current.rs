use super::{neighbours, Lattice};

/// Signals available at one point of the lattice. A positive spin label
/// can be followed by advecting it along the local spin current.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    /// Internal displacement in the rotation plane.
    pub dial: [f64; 2],
    /// Velocity of the transverse mode.
    pub signal: f64,
    /// Internal angular momentum per area.
    pub spin: f64,
    /// Spin crossing a unit line per unit time, centred on the sample.
    pub current: [f64; 2],
}

impl Reading {
    /// Transport velocity for a label of positive spin. Returns `None`
    /// where the material supporting the mark becomes too dilute.
    pub fn transport(self, floor: f64) -> Option<[f64; 2]> {
        if !(floor >= 0. && self.spin > floor) {
            return None;
        }
        let v = self.current.map(|j| j / self.spin);
        v.iter().all(|x| x.is_finite()).then_some(v)
    }
}

impl Lattice {
    // J_ij = -b² (x_i y_j − y_i x_j)/h. Terms from the local potential
    // and mixed strain cancel because both are radial in (x,y).
    fn current_at(&self, i: usize) -> [f64; 2] {
        let [left, right, down, up] = neighbours(i, self.n);
        let site = self.sites[i];
        let flux = |j: usize| {
            let other = self.sites[j];
            site.q[1] * other.q[0] - site.q[0] * other.q[1]
        };
        let k = 0.5 * self.law.bond_speed.powi(2) / self.h;
        [k * (flux(right) - flux(left)), k * (flux(up) - flux(down))]
    }

    /// Bilinear interpolation of local readings. Points stay within the
    /// represented square, so a tracker cannot silently jump across a seam.
    /// Interpolate the conserved density and current *before* taking a ratio.
    pub fn read(&self, position: [f64; 2]) -> Option<Reading> {
        let edge = 0.5 * (self.n - 1) as f64 * self.h;
        if position.iter().any(|x| x.abs() > edge) {
            return None;
        }
        self.read_periodic(position)
    }

    /// Like [Self::read], with the field repeated across both seams.
    /// Positions of transported labels may remain unwrapped.
    pub fn read_periodic(&self, position: [f64; 2]) -> Option<Reading> {
        let axis = |x: f64| {
            let last = (self.n - 1) as f64;
            let grid = x / self.h + 0.5 * last;
            if !grid.is_finite() {
                return None;
            }
            let grid = grid.rem_euclid(self.n as f64);
            let i = (grid as usize).min(self.n - 1);
            Some((i, grid - i as f64))
        };
        let (x, fx) = axis(position[0])?;
        let (y, fy) = axis(position[1])?;
        let mut sample = Reading::default();
        for (row, wy) in [(y, 1. - fy), (y + 1, fy)] {
            for (col, wx) in [(x, 1. - fx), (x + 1, fx)] {
                let weight = wx * wy;
                let i = (row % self.n) * self.n + col % self.n;
                let s = self.sites[i];
                let current = self.current_at(i);
                sample.signal += weight * s.rate;
                sample.spin += weight * s.spin();
                for (k, j) in current.into_iter().enumerate() {
                    sample.dial[k] += weight * s.q[k];
                    sample.current[k] += weight * j;
                }
            }
        }
        Some(sample)
    }
}
