//! Two spring-slider impulses. Eliminate the three velocities, solve a
//! strictly convex quadratic on a rectangle, then recover the velocities.
//! In this module the two contacts belong to coordinates 0 and 2.
use super::{dot, V};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Step {
    pub w: V,
    pub j: [f64; 2],
    pub sliding: [bool; 2],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Map {
    inverse: [V; 3],
    g: V,
    cap: [f64; 2],
    rigid: bool,
}

impl Map {
    pub fn new(m: [V; 3], compliance: [f64; 2], limit: [f64; 2], h: f64) -> Self {
        let [[a, b, c], [_, d, e], [_, _, f]] = m;
        let (x, y, z) = (d * f - e * e, c * e - b * f, b * e - c * d);
        let det = a * x + b * y + c * z;
        let inverse = [
            [x, y, z],
            [y, a * f - c * c, b * c - a * e],
            [z, b * c - a * e, a * d - b * b],
        ]
        .map(|r| r.map(|v| v / det));
        let g = [
            inverse[0][0] + compliance[0] / (h * h),
            inverse[0][2],
            inverse[2][2] + compliance[1] / (h * h),
        ];
        Self {
            inverse,
            g,
            cap: limit.map(|f| f * h),
            rigid: compliance[0] == 0.,
        }
    }
    pub fn solve(&self, p: V, old_rate: [f64; 2]) -> Step {
        let [a, b, d] = self.g;
        let [x, y] = self.cap;
        let free = self.inverse.map(|row| dot(row, p));
        let t = free[0] + old_rate[0];
        let u = free[2] + old_rate[1];
        // Leave the hand unbounded first. If its optimum is outside
        // the strip, convexity puts it on the nearer face. Minimise
        // along that face, including both corners.
        let v = (u - b * t / a) / (d - b * b / a);
        let trial = (t - b * v.clamp(-y, y)) / a;
        let j0 = trial.clamp(-x, x);
        let s = trial.abs() > x;
        let r = if s { (u - b * j0) / d } else { v };
        let j2 = r.clamp(-y, y);
        let mut w =
            std::array::from_fn(|i| free[i] - self.inverse[i][0] * j0 - self.inverse[i][2] * j2);
        if self.rigid && !s {
            w[0] = 0.
        }
        Step {
            w,
            j: [j0, j2],
            sliding: [s, r.abs() > y],
        }
    }
}
