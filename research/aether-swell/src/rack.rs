//! A single massive runner. The guide is filled at birth, the load is
//! a function of position and velocity. Crossing a pitch has no effect
//! on either the integrator or the material. Ports carry real powers.
use crate::Result;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beam {
    Early,
    Late,
    Sum,
    RootSumSquares,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rack {
    Teeth,
    Gap,
    Linear,
    Uniform,
    Free,
}
#[derive(Debug, Clone, Copy)]
pub struct Track {
    beam: Beam,
    rack: Rack,
    mass: f64,
    amplitude: f64,
    separation: f64,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct State {
    pub time: f64,
    pub travel: f64,
    pub speed: f64,
    pub input: f64,
    pub reflected: f64,
    pub delivered: f64,
}
#[derive(Debug, Clone, Copy)]
pub struct Audit {
    pub last: State,
    pub rest: f64,
    pub error: f64,
    pub first: Option<f64>,
    pub second: Option<f64>,
}

pub(crate) fn sech2(x: f64) -> f64 {
    let y = (-2. * x.abs()).exp();
    4. * y / (1. + y).powi(2)
}
fn tail(x: f64) -> f64 {
    2. / (1. + (2. * x).exp())
}

impl Track {
    pub fn new(beam: Beam, rack: Rack, mass: f64, amplitude: f64, separation: f64) -> Result<Self> {
        if !(0.15..=1.).contains(&mass)
            || !(0.1..=0.8).contains(&amplitude)
            || !(0.0..=12.).contains(&separation)
        {
            return Err("invalid rack or initial condition");
        }
        Ok(Self {
            beam,
            rack,
            mass,
            amplitude,
            separation,
        })
    }
    pub fn standard(beam: Beam, rack: Rack) -> Self {
        Self {
            beam,
            rack,
            mass: 0.3,
            amplitude: 0.54,
            separation: 1.5,
        }
    }
    /// Initial wave velocity at distance x from the contact, evaluated
    /// there when it arrives at unit speed. Both tails are already here.
    pub fn profile(self, x: f64) -> f64 {
        let a = sech2(x - 4.);
        let b = sech2(x - 4. - self.separation);
        self.amplitude
            * match self.beam {
                Beam::Early => a,
                Beam::Late => b,
                Beam::Sum => a + b,
                Beam::RootSumSquares => a.hypot(b),
            }
    }
    fn remaining(self, t: f64) -> f64 {
        let a = tail(t - 4.);
        let b = tail(t - 4. - self.separation);
        self.amplitude
            * match self.beam {
                Beam::Early => a,
                Beam::Late => b,
                _ => a + b,
            }
    }

    /// The gap is a static missing piece of the track around q=0.
    /// Its edges have zero friction and zero friction gradient.
    fn force(self, q: f64, v: f64) -> f64 {
        let teeth = (PI * q).sin().powi(2);
        match self.rack {
            Rack::Free => 0.,
            Rack::Linear => 2. * teeth * v,
            Rack::Uniform => 10. * v.powi(3),
            Rack::Gap if q.abs() < 1. => 0.,
            Rack::Teeth | Rack::Gap => 20. * teeth * v.powi(3),
        }
    }
    fn slope(self, t: f64, q: f64, v: f64) -> [f64; 5] {
        let f = self.profile(t);
        let load = self.force(q, v);
        [
            v,
            (2. * f - v - load) / self.mass,
            f * f,
            (v - f).powi(2),
            load * v,
        ]
    }
    fn advance(self, s: State, h: f64) -> State {
        let State {
            time: t,
            travel: q,
            speed: v,
            ..
        } = s;
        let a = self.slope(t, q, v);
        let b = self.slope(t + h / 2., q + a[0] * h / 2., v + a[1] * h / 2.);
        let c = self.slope(t + h / 2., q + b[0] * h / 2., v + b[1] * h / 2.);
        let d = self.slope(t + h, q + c[0] * h, v + c[1] * h);
        let delta = |i: usize| h * (a[i] + 2. * b[i] + 2. * c[i] + d[i]) / 6.;
        State {
            time: t + h,
            travel: q + delta(0),
            speed: v + delta(1),
            input: s.input + delta(2),
            reflected: s.reflected + delta(3),
            delivered: s.delivered + delta(4),
        }
    }

    /// Run a bounded RK4 experiment. Samples are a write-only
    /// laboratory tap. Passage times use bisection on one saved step.
    pub fn run(
        self,
        end: f64,
        steps: usize,
        mut record: impl FnMut(usize, State),
    ) -> Result<Audit> {
        if !(1..=200_000).contains(&steps) || !(0.0..=40.).contains(&end) || end == 0. {
            return Err("invalid observation interval");
        }
        let h = end / steps as f64;
        if h > 0.02 {
            return Err("step too large");
        }
        let mut s = State::default();
        let mut passage = [None, None];
        let mut error = 0.0_f64;
        record(0, s);
        for i in 1..=steps {
            let prev = s;
            s = self.advance(prev, h);
            s.time = h * i as f64;
            if !s.speed.is_finite()
                || s.speed < 0.
                || s.travel < prev.travel
                || !s.delivered.is_finite()
                || s.travel > 16.
            {
                return Err("unresolved motion, refine step");
            }
            for (j, slot) in passage.iter_mut().enumerate() {
                let target = (j + 1) as f64;
                if prev.travel < target && s.travel >= target {
                    let (mut lo, mut hi) = (0., h);
                    for _ in 0..38 {
                        let m = (lo + hi) * 0.5;
                        if self.advance(prev, m).travel < target {
                            lo = m
                        } else {
                            hi = m
                        }
                    }
                    *slot = Some(prev.time + hi);
                }
            }
            let residual = s.input - s.reflected - s.delivered - self.mass * s.speed * s.speed / 2.;
            error = error.max(residual.abs());
            record(i, s);
        }
        let rest = self.mass * s.speed + 2. * self.remaining(s.time);
        Ok(Audit {
            last: s,
            rest,
            error,
            first: passage[0],
            second: passage[1],
        })
    }
}
