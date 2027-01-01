//! Instantaneous conditional stability. Hold the endpoints on a common
//! translation, vary just the height of their middle point, and subtract
//! a constant. The resulting polynomial is z^4/4 + a z^2/2 + b z.
use crate::Line;

#[derive(Clone, Copy, Debug)]
pub struct Bend {
    pub z: f64,
    pub v: f64,
    pub a: f64,
    pub b: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub low: f64,
    pub high: f64,
    pub saddle: f64,
    /// Height still left to climb after subtracting kinetic energy in
    /// the frame of the neighbouring midpoint.
    pub reserve: f64,
    pub side: i8,
}
impl Bend {
    pub fn potential(self, z: f64) -> f64 {
        z * ((0.25 * z * z + 0.5 * self.a) * z + self.b)
    }
    pub fn discriminant(self) -> f64 {
        -4. * self.a.powi(3) - 27. * self.b * self.b
    }
    pub fn shape(self) -> Option<Shape> {
        if self.a >= 0. || self.discriminant() <= 0. {
            return None;
        }
        let r = (-self.a / 3.).sqrt();
        let s = 2. * r * ((self.b / (2. * r * r * r)).clamp(-1., 1.).asin() / 3.).sin();
        let d = (-4. * self.a - 3. * s * s).sqrt();
        let h = self.z - s;
        // Taylor expansion at a stationary point avoids two nearly equal
        // absolute energies when the saddle approaches a minimum.
        let reserve =
            -h * h * ((0.25 * h + s) * h + 0.5 * (3. * s * s + self.a)) - 0.5 * self.v * self.v;
        Some(Shape {
            low: (-s - d) * 0.5,
            high: (-s + d) * 0.5,
            saddle: s,
            reserve,
            side: if reserve > 0. {
                if h < 0. {
                    -1
                } else {
                    1
                }
            } else {
                0
            },
        })
    }
    /// A second height in the other well at the same energy. Preserve
    /// both velocities and the choice of inward or outward flank.
    pub fn partner(self) -> Option<f64> {
        let s = self.shape()?;
        if s.side == 0 {
            return None;
        }
        let (here, there) = if s.side > 0 {
            (s.high, s.low)
        } else {
            (s.low, s.high)
        };
        let e = self.potential(self.z);
        if self.potential(there) > e || e >= self.potential(s.saddle) {
            return None;
        }
        let outer = (self.z - here) * f64::from(s.side) > 0.;
        let mut lo = there;
        let mut hi = s.saddle;
        if outer {
            hi = 2. * there - s.saddle;
            while self.potential(hi) < e {
                hi = 2. * hi - there;
            }
        }
        for _ in 0..64 {
            let mid = 0.5 * (lo + hi);
            if self.potential(mid) <= e {
                lo = mid
            } else {
                hi = mid
            }
        }
        Some(lo)
    }
}
impl<const N: usize> Line<N> {
    pub fn bend(&self, i: usize) -> Bend {
        let (l, c, r) = (self.0[(i + N - 1) % N], self.0[i], self.0[(i + 1) % N]);
        let d = 0.5 * (l.y + c.y);
        Bend {
            a: 2. + l.x + c.x + 3. * d * d,
            b: d * (l.x - c.x),
            z: 0.5 * (l.y - c.y),
            v: c.b - 0.5 * (l.b + r.b),
        }
    }
    /// Laboratory counterhistory. All mass velocities, all longitudinal
    /// coordinates and both exterior supports are kept.
    pub fn partner(&self, i: usize) -> Option<Self> {
        let b = self.bend(i);
        let dz = b.partner()? - b.z;
        let mut other = *self;
        other.0[(i + N - 1) % N].y += dz;
        other.0[i].y -= dz;
        if other.bend(i).shape()?.side != -b.shape()?.side {
            return None;
        }
        Some(other)
    }
    pub fn places(&self) -> usize {
        (0..N).filter(|&i| self.bend(i).discriminant() > 0.).count()
    }
    pub fn lower_curvature(&self) -> f64 {
        (0..N).map(|i| self.bend(i).a).fold(f64::INFINITY, f64::min)
    }
    /// Lower bound on a during a drift from one snapshot to another.
    /// Positive everywhere implies a strictly convex conditional energy,
    /// including between integrator stages.
    pub fn drift_bound(&self, end: &Self) -> f64 {
        let mut floor = f64::INFINITY;
        for i in 0..N {
            let j = (i + N - 1) % N;
            let chord = |w: &Self| 0.5 * (w.0[i].y + w.0[j].y);
            let sum = |w: &Self| w.0[i].x + w.0[j].x;
            let (d, e) = (chord(self), chord(end));
            let low = if d * e <= 0. {
                0.
            } else {
                d.abs().min(e.abs())
            };
            floor = floor.min(2. + sum(self).min(sum(end)) + 3. * low * low);
        }
        floor
    }
}
