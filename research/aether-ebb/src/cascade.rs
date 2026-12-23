//! A single Lipschitz launch function on a unit circle. The analytic
//! branch integrates over every productive scale, even when the set of
//! all physical events has no least member.
use crate::{Arc, Field, Result, Yield};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cascade {
    Slow,
    Together,
    Before,
    After,
}
impl Cascade {
    pub const ALL: [Self; 4] = [Self::Slow, Self::Together, Self::Before, Self::After];

    fn factors(self) -> (f64, f64) {
        match self {
            Self::Slow => (0., 1.),
            Self::Together => (1., 0.),
            Self::Before => (1., 1.),
            Self::After => (1., -1.),
        }
    }
    fn scale(self, w: f64) -> f64 {
        let (a, b) = self.factors();
        a + b * w
    }
    fn amplitude(self, w: f64) -> f64 {
        w / 4. * self.scale(w)
    }

    /// Evaluate the initial function, with arbitrarily chosen cut at 0.
    pub fn velocity(self, x: f64) -> Result<f64> {
        if !(0. ..=1.).contains(&x) {
            return Err("outside unit period");
        }
        if x == 0. || x == 1. {
            return Ok(0.);
        }
        let mut w = 0.5;
        while w > x {
            w *= 0.5;
        }
        let y = x / w - 1.;
        let shape = if y < 0.25 {
            4. * y
        } else if y < 0.75 {
            2. - 4. * y
        } else {
            4. * (y - 1.)
        };
        Ok(self.amplitude(w) * shape)
    }

    /// A comparison with the general solver. The unresolved tail is
    /// made flat. Resolving more does not move a previously drawn knot.
    pub fn truncate(self, levels: u32) -> Result<Field> {
        if levels > 52 {
            return Err("truncation outside precision");
        }
        let last = 2f64.powi(-(levels as i32));
        let mut arcs = vec![Arc {
            width: last,
            start: 0.,
            finish: 0.,
        }];
        let mut w = last;
        while w < 1. {
            let up = self.velocity(w * 1.25)?;
            let down = self.velocity(w * 1.75)?;
            arcs.extend([
                Arc {
                    width: w / 4.,
                    start: 0.,
                    finish: up,
                },
                Arc {
                    width: w / 2.,
                    start: up,
                    finish: down,
                },
                Arc {
                    width: w / 4.,
                    start: down,
                    finish: 0.,
                },
            ]);
            w *= 2.;
        }
        Field::new(arcs)
    }

    /// Energy in all scales of width strictly below w. Use 1 for
    /// the whole field, 2^-n for the remainder after n octaves.
    pub fn remainder(self, w: f64) -> f64 {
        let (a, b) = self.factors();
        w.powi(3) / 96. * (a * a / 7. + 2. * a * b * w / 15. + (b * w).powi(2) / 31.)
    }

    /// The physical threshold determines when the sum is complete.
    /// Summation order by width is a laboratory convenience. No space
    /// or time coordinate need be observable by a working shock.
    pub fn response(self, g: f64) -> Result<Yield> {
        if !(g > 0. && g.is_finite() && g.powi(3) > 0. && g.powi(3).is_finite()) {
            return Err("positive resolvable yield threshold required");
        }
        let mut y = Yield {
            peak: 2. * self.amplitude(0.5),
            ..Yield::default()
        };
        let mut w = 0.5;
        loop {
            let a = self.amplitude(w);
            if 2. * a <= g {
                break;
            }
            let fold = 1. / self.scale(w);
            let stop = w / g - fold;
            let z = g / (2. * a);
            let earned = w * a.powi(2) / 6. * (1. - z).powi(2) * (1. + 2. * z);
            if stop <= fold || earned <= 0. || !stop.is_finite() {
                return Err("unresolved work at a scale");
            }
            y.work += earned;
            y.first = Some(y.first.unwrap_or(fold).min(fold));
            y.last = Some(y.last.unwrap_or(stop).max(stop));
            w *= 0.5;
        }
        y.heat = (self.remainder(1.) - y.work).max(0.);
        Ok(y)
    }
}
