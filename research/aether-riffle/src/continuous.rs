//! Continuous control. Every signed value trades direction at the same
//! local rate. The equation acts on the population of each value, so its
//! second moment travels too. Damping the signed flux loses no excitation.
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct Streams {
    rate: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Wave {
    /// U = light cos(x), J = flux sin(x).
    pub light: f64,
    pub flux: f64,
    /// E = [1 + ripple cos(2x)]/4, G = transport sin(2x)/4.
    pub ripple: f64,
    pub transport: f64,
}

impl Streams {
    /// The rate of relaxing the difference of the two signs of travel.
    pub fn new(rate: f64) -> Result<Self, &'static str> {
        if !(0. ..=128.).contains(&rate) {
            return Err("rate outside 0..128");
        }
        Ok(Self { rate })
    }
    /// First dark age and first subsequent extremum of the cold light.
    pub fn crossing(self) -> Option<(f64, f64)> {
        if self.rate >= 2. {
            return None;
        }
        let a = self.rate / 2.;
        let omega = ((1. - a) * (1. + a)).sqrt();
        Some(((PI - omega.atan2(a)) / omega, PI / omega))
    }
    // Exponential of [[0,-k],[k,-rate]]. Evaluate both decays directly
    // above criticality. Subtracting close roots would lose the slow rate.
    fn evolve(self, k: f64, t: f64, u: f64, j: f64) -> (f64, f64) {
        let a = self.rate / 2.;
        let (c, s) = if a < k {
            let w = ((k - a) * (k + a)).sqrt();
            let z = w * t;
            let d = (-a * t).exp();
            (d * z.cos(), d * z.sin() / w)
        } else if a == k {
            let d = (-a * t).exp();
            (d, d * t)
        } else {
            let w = ((a - k) * (a + k)).sqrt();
            let d = (-k * k * t / (a + w)).exp();
            let diff = -(-2. * w * t).exp_m1();
            (d * (1. - 0.5 * diff), d * 0.5 * diff / w)
        };
        (c * u + s * (a * u - k * j), c * j + s * (k * u - a * j))
    }

    /// Cold preparation cos(x) in both directions. The same collisions
    /// act from launch, without a switch at the first minimum.
    pub fn cold(self, t: f64) -> Result<Wave, &'static str> {
        self.mode(t, 1., 0., 1.)
    }
    /// A separate preparation at free-flight age pi/2. Both directions
    /// see opposite sin(x). Redistribute a fraction 1-r locally without
    /// changing the histogram, then evolve with this material.
    pub fn dark(self, t: f64, r: f64) -> Result<Wave, &'static str> {
        if !(0. ..=1.).contains(&r) {
            return Err("retained fraction outside 0..1");
        }
        self.mode(t, 0., r, -1.)
    }
    fn mode(self, t: f64, u: f64, j: f64, g: f64) -> Result<Wave, &'static str> {
        if !(0. ..=1e10).contains(&t) {
            return Err("time outside 0..1e10");
        }
        let (light, flux) = self.evolve(1., t, u, j);
        let (ripple, transport) = self.evolve(2., t, g, 0.);
        Ok(Wave {
            light,
            flux,
            ripple,
            transport,
        })
    }
}

impl Wave {
    /// Optical, internal, total. No clipping of roundoff.
    pub fn densities(self, x: f64) -> [f64; 3] {
        let k = (self.light * x.cos()).powi(2) / 2.;
        let e = (1. + self.ripple * (2. * x).cos()) / 4.;
        [k, e - k, e]
    }
}

/// Continuous angular cosine in [-1,1], as in Undertow. One harmonic.
/// First moment under repeated local partial reorientation at spacing h.
/// Start from a cold launch or an incoming field of free age pi.
pub fn turns(aged: bool, r: f64, h: f64, n: usize) -> Result<Vec<f64>, &'static str> {
    if !(0. ..=1.).contains(&r) || !(0. ..=32.).contains(&h) || n > 1024 {
        return Err("need fraction 0..1, spacing 0..32 and <=1024 flights");
    }
    let sinc = |x: f64| if x == 0. { 1. } else { x.sin() / x };
    let mut out = vec![if aged { 0. } else { 1. }];
    let a = if aged { PI } else { 0. };
    for i in 1..=n {
        let mut power = 1.;
        let mut v = 0.;
        for k in 1..=i {
            v += (1. - r) * power * out[i - k] * sinc(k as f64 * h);
            power *= r;
        }
        v += power * sinc(a + i as f64 * h);
        out.push(v)
    }
    Ok(out)
}
