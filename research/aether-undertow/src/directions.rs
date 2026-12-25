//! Change the measure on directions, keeping the cold profile fixed.
//! There is no bath in any of these controls.
use crate::{
    field::{crossings, sections},
    Profile,
};

// Six-point Gauss integrates polynomials through degree eleven.
fn gauss(l: f64, h: f64, f: impl Fn(f64) -> f64) -> f64 {
    const POINTS: [(f64, f64); 3] = [
        (0.2386191860831969, 0.46791393457269104),
        (0.6612093864662645, 0.3607615730481386),
        (0.932469514203152, 0.17132449237917036),
    ];
    let m = (l + h) / 2.;
    let w = (h - l) / 2.;
    w * POINTS
        .into_iter()
        .map(|(c, a)| a * (f(m + c * w) + f(m - c * w)))
        .sum::<f64>()
}

impl Profile {
    fn angular(&self, x: f64, t: f64, f: impl Fn(f64, f64) -> f64) -> f64 {
        let mut areas = vec![-1., 0., 1.];
        crossings(&mut areas, x, t);
        let mut value = 0.;
        sections(&mut areas, |a, b| {
            value += gauss(a, b, |c| f(c, self.at(x - t * c)))
        });
        value
    }

    /// A reference instrument. Unnormalised powers f, f², ... under
    /// the original uniform measure, with polynomial angular weighting.
    pub fn moment(&self, x: f64, t: f64, order: u32, power: u32) -> f64 {
        assert!(order <= 11 && power <= 11 - order);
        self.angular(x, t, |c, f| {
            0.5 * c.powi(order as i32) * f.powi(power as i32)
        })
    }

    /// A measure on the very same bounded speeds that has no optical null.
    pub fn central(&self, x: f64, t: f64) -> f64 {
        self.angular(x, t, |c, f| 1.5 * (1. - c.abs()).powi(2) * f)
    }

    /// On a span between a knot, a knot+t and a knot-t, the weighted
    /// average is a polynomial in position of degree at most four.
    pub fn central_optical(&self, t: f64) -> f64 {
        let mut cuts = vec![0., self.length()];
        for i in 0..self.knots().len() {
            for delta in [-t, 0., t] {
                cuts.push((i as f64 + delta).rem_euclid(self.length()))
            }
        }
        let mut sum = 0.;
        sections(&mut cuts, |l, h| {
            sum += 0.5 * gauss(l, h, |x| self.central(x, t).powi(2))
        });
        sum
    }
}

/// Response of a single cold cosine under 3(1-|c|)²/2. Use the even Taylor
/// series near zero so the subtraction of sin(q) from q retains precision.
pub fn central_wave(q: f64) -> f64 {
    if q.abs() < 0.1 {
        let z = q * q;
        1. + z * (-1. / 20. + z * (1. / 840. + z * (-1. / 60480. + z / 6652800.)))
    } else {
        6. * (q - q.sin()) / q.powi(3)
    }
}

/// Average m independent uniform axial velocities into one per direction.
/// Time is in half turns of the fundamental. Exact integer nodes are
/// evaluated before calling sin. Magnitudes of derivatives are separate.
pub fn compound_wave(turns: f64, harmonic: i32, m: u32) -> f64 {
    assert!((1..=64).contains(&m));
    let cycles = turns * harmonic as f64 / m as f64;
    if cycles == 0. {
        return 1.;
    }
    if cycles.fract() == 0. {
        return 0.;
    }
    let z = cycles * std::f64::consts::PI;
    (z.sin() / z).powi(m as i32)
}
