//! A fixed, finite transducer. Energy taken at one launch funds local
//! rates, then the line evolves without any travelling instruction.
use super::*;
/// Fill a taper of radius four. Its squared gains sum to one. In the
/// illuminated interior the face also selects the sign of the final rate.
pub fn inject(a: &mut Line, x: f64, work: f64, sign: f64) -> f64 {
    taper(a, x, work, sign, 4.)
}
/// A different physical width for a geometrically rescaled apparatus.
pub fn taper(a: &mut Line, x: f64, work: f64, sign: f64, radius: f64) -> f64 {
    assert!(radius.is_finite() && radius > 0.);
    assert!(work.is_finite() && work >= 0. && sign.abs() == 1.);
    assert!(x.abs() + radius <= a.x(a.sites.len() - 1));
    if work == 0. {
        return 0.;
    }
    let h = a.law().h;
    let drive = Kick {
        radius,
        rate: 1.,
        tilt: 0.,
    };
    let gain = |y: f64| drive.at(y - x).p.powi(2);
    let weights: f64 = (0..a.sites.len()).map(|i| gain(a.x(i))).sum();
    assert!(weights > 0.);
    let mut inc = 0.;
    for i in 1..a.sites.len() - 1 {
        let w = work * gain(a.x(i)) / weights;
        if w > 0. {
            inc -= a.set_rate(i, sign * (a.sites[i].p.powi(2) + 2. * w / h).sqrt());
        }
    }
    assert!((inc - work).abs() < 1e-10);
    inc
}

#[derive(Clone, Copy, Debug)]
pub struct Source {
    /// Each flash has this much mechanical energy.
    pub work: f64,
    pub offset: f64,
    pub delay: f64,
}
impl Source {
    pub fn new(work: f64, offset: f64, delay: f64) -> Self {
        assert!(
            work.is_finite() && work > 0. && offset.is_finite() && delay >= 0. && delay.is_finite()
        );
        Self {
            work,
            offset,
            delay,
        }
    }
    /// Use only on a resting guide for a new exposure. The source
    /// supplies a local delay. Receivers need no copy of this clock.
    pub fn start(self, law: Law, half: usize) -> (Line, usize, f64) {
        let mut line = Line::new(law, half);
        let delay = (self.delay / law.dt).round() as usize;
        inject(&mut line, 0., self.work, 1.);
        let heat = (0..delay).map(|_| line.step()).sum();
        inject(&mut line, self.offset, self.work, 1.);
        (line, delay, heat)
    }
}

/// A local sample. The optional neighbouring readings are simultaneous.
/// Neither an index nor an absolute time is included.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub q: f64,
    pub rate: f64,
    pub difference: f64,
}
impl Sample {
    pub fn at(a: &Line, i: usize) -> Self {
        let v = a.sites[i];
        Self {
            q: v.q,
            rate: v.p,
            difference: (a.sites[i + 1].q - a.sites[i - 1].q) / 2.,
        }
    }
    pub fn entered(self, prior: Self) -> bool {
        prior.q.abs() < PI && self.q.abs() >= PI
    }
    /// Interpolate between just two local readings.
    pub fn threshold(self, prior: Self) -> Self {
        assert!(self.entered(prior));
        let q = self.q.signum() * PI;
        let r = (q - prior.q) / (self.q - prior.q);
        Self {
            q,
            rate: prior.rate + r * (self.rate - prior.rate),
            difference: prior.difference + r * (self.difference - prior.difference),
        }
    }
}
