//! Incoming flux through a point. The speed distribution seen by a crossing
//! is weighted by |c|. A uniform-in-direction component can be exchanged
//! independently of its complement in this inner product.

use crate::{
    field::{crossings, sections},
    Profile,
};

#[derive(Default, Debug, Clone, Copy)]
pub struct Current {
    /// Integral of |c| f over [-1,1]. The weight integrates to one.
    pub amplitude: f64,
    /// Energy per unit time crossing in either direction.
    pub power: f64,
}

impl Current {
    pub fn coherent(self) -> f64 {
        self.amplitude.powi(2) / 4.
    }

    /// The incoming motion before any redirected ray has come back.
    pub fn at(p: &Profile, x: f64, t: f64) -> Self {
        let mut cuts = vec![-1., 0., 1.];
        crossings(&mut cuts, x, t);
        let mut r = Self::default();
        sections(&mut cuts, |l, h| {
            for (c, d) in [(l, 1.), ((l + h) / 2., 4.), (h, 1.)] {
                let w = (h - l) * c.abs() * d / 6.;
                let u = p.at(x - t * c);
                r.amplitude += w * u;
                r.power += w * u * u / 4.;
            }
        });
        r
    }

    /// Integrate through a first isolated opening. A second instrument
    /// swaps only the constant angular component, leaving all residuals.
    pub fn pulse(
        p: &Profile,
        x: f64,
        start: f64,
        end: f64,
        n: usize,
    ) -> Result<(f64, f64), &'static str> {
        if !(x.abs() <= 4096.
            && start >= 0.
            && start < end
            && end < 4096.
            && end - start < p.length()
            && (1..=16384).contains(&n))
        {
            return Err("invalid first-pulse integration");
        }
        let mut cuts = vec![start, end];
        for i in (x - end).ceil() as i64..=(x + end).floor() as i64 {
            let t = (x - i as f64).abs();
            if start < t && t < end {
                cuts.push(t)
            }
        }
        let mut full = 0.;
        let mut coherent = 0.;
        sections(&mut cuts, |l, h| {
            let delta = (h - l) / (2. * n as f64);
            for i in 0..=2 * n {
                let a = Self::at(p, x, l + delta * i as f64);
                let w = delta / 3.
                    * if i == 0 || i == 2 * n {
                        1.
                    } else if i % 2 == 0 {
                        2.
                    } else {
                        4.
                    };
                full += w * a.power;
                coherent += w * a.coherent();
            }
        });
        Ok((full, coherent))
    }
}
