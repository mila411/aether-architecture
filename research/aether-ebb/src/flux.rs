use crate::Result;

/// An entropy shock between two affine traces. Only valid until the
/// first change in the adjacent pieces. No load feeds time into the law.
#[derive(Clone, Copy, Debug)]
pub struct Flux {
    pub(crate) jump: f64,
    pub(crate) left: f64,
    pub(crate) right: f64,
    pub(crate) tail: Option<f64>,
}

impl Flux {
    pub fn jump(self) -> f64 {
        self.jump
    }
    pub fn slopes(self) -> [f64; 2] {
        [self.left, self.right]
    }

    pub fn gap(self, t: f64) -> f64 {
        if self.jump == 0. {
            return 0.;
        }
        if self.left == self.right {
            return self.jump / (1. + self.left * t);
        }
        self.jump / ((1. + self.left * t).sqrt() * (1. + self.right * t).sqrt())
    }

    pub fn power(self, t: f64) -> f64 {
        self.gap(t).powi(3) / 12.
    }

    /// Integral of jump(t)^3 / 12. The symmetric form is regular at
    /// equal slopes. The caller must stay inside the current flight.
    pub fn loss(self, t: f64) -> f64 {
        if self.jump == 0. || t == 0. {
            return 0.;
        }
        let a = (1. + self.left * t).sqrt();
        let b = (1. + self.right * t).sqrt();
        if self.left == self.right && self.left > 0. && self.left * t >= 1. {
            return self.limit() * (1. - (1. + self.left * t).recip().powi(2));
        }
        self.jump.powi(3) / 6. * (t / (a + b).powi(2)) * (1. + 1. / (a * b))
    }

    pub(crate) fn limit(self) -> f64 {
        if self.jump == 0. {
            return 0.;
        }
        if self.left == self.right && self.left > 0. {
            return self
                .tail
                .unwrap_or_else(|| self.jump.powi(3) / (24. * self.left));
        }
        self.tail.unwrap_or_else(|| {
            self.jump.powi(3) / (6. * (self.left.sqrt() + self.right.sqrt()).powi(2))
        })
    }

    /// On an unbounded flight integrate from t forward to infinity.
    /// Solving for the small residual directly keeps a one-step price
    /// difference from disappearing in a large accumulated sum.
    pub(crate) fn tail_time(self, remaining: f64) -> Result<Option<f64>> {
        if remaining <= 0. {
            return Ok(None);
        }
        let top = self.limit();
        if remaining >= top || !top.is_finite() || !remaining.is_finite() {
            return Err("unresolved tail crossing");
        }
        if self.left == self.right && self.left > 0. {
            let t = ((top / remaining).sqrt() - 1.) / self.left;
            if t > 0. && t.is_finite() {
                return Ok(Some(t));
            }
            return Err("tail time out of range");
        }
        root(None, |t| {
            let a = (1. + self.left * t).sqrt();
            let b = (1. + self.right * t).sqrt();
            let denom = 6. * a * b * (b * self.left.sqrt() + a * self.right.sqrt()).powi(2);
            self.jump.powi(3) / denom <= remaining
        })
        .map(Some)
    }

    /// A finite endpoint can be reached. A positive asymptotic limit
    /// approached from below cannot. Do not compare with a time cutoff.
    pub(crate) fn hit(self, amount: f64, end: Option<f64>) -> Result<Option<f64>> {
        if !amount.is_finite() || amount <= 0. {
            return Err("positive finite price required");
        }
        if self.jump == 0. {
            return Ok(None);
        }
        let top = end.map_or_else(|| self.limit(), |t| self.loss(t));
        if !(top > 0. && top.is_finite()) {
            return Err("unresolved loss");
        }
        if self.left == self.right && self.left > 0. {
            // This expression is independent of the length of the
            // current flight. In particular two identical clocks give
            // identical dates before a merger in just one world.
            let limit = self.limit();
            if amount >= limit {
                return Ok(None);
            }
            if amount == top {
                return Ok(end);
            }
            // Invert 1 - (1 + m t)^-2 without subtracting two roots.
            let a = limit.sqrt();
            let b = (limit - amount).sqrt();
            let t = (amount / (b * (a + b))) / self.left;
            if !t.is_finite() || t <= 0. {
                return Err("time out of range");
            }
            return Ok(Some(t).filter(|&t| end.is_none_or(|e| t <= e)));
        }
        if amount > top || (amount == top && end.is_none()) {
            return Ok(None);
        }
        if amount == top {
            return Ok(end);
        }
        Ok(Some(root(end, |t| self.loss(t) >= amount)?))
    }
}

/// Invert an increasing continuous quantity. Iteration is numerical
/// precision work on one root. It introduces no intervening meetings.
pub(crate) fn root(end: Option<f64>, reached: impl Fn(f64) -> bool) -> Result<f64> {
    let (mut lo, mut hi) = (0., end.unwrap_or(1.));
    if end.is_none() {
        while !reached(hi) {
            lo = hi;
            hi *= 2.;
            if !hi.is_finite() {
                return Err("no finite bracket");
            }
        }
    }
    if hi <= 0. || !hi.is_finite() || !reached(hi) {
        return Err("invalid bracket");
    }
    loop {
        let mid = lo + (hi - lo) * 0.5;
        if mid == lo || mid == hi {
            return Ok(hi);
        }
        if reached(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
}
