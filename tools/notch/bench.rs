//! Validation in physical coordinates. There are no strain rotations,
//! half-angle roots or imports from either experiment here. The old
//! position-space checker supplies the road and the two buried joints.
use super::{
    near,
    physical::{Body, Rig},
};
use std::f64::consts::FRAC_1_SQRT_2 as C;

#[derive(Clone, Copy)]
pub struct Apparatus {
    pub g: f64,
    pub b: f64,
    pub m: f64,
    pub ratio: f64,
    pub output_mass: f64,
    pub plain: bool,
}

pub struct Bench {
    rig: Rig,
    d: Apparatus,
    line: Body,
    // Local coordinates when the road is held still. Midpoint,
    // receiving tip, recorder and last body, all relative to the bench.
    q: [f64; 4],
    v: [f64; 4],
    start: f64,
    pub peak: f64,
    pub swept: f64,
    pub highest: f64,
    pub ridges: usize,
    pub first_ridge: i64,
    pub first: i64,
    pub time: usize,
}
impl Bench {
    pub fn new(d: Apparatus, state: &[f64]) -> Self {
        assert_eq!(state.len(), 474);
        let rig = Rig::new(0.5);
        let mut data = state[..470].to_vec();
        for j in rig.joints() {
            // The reference initializer assumes springs of stiffness 4.
            let k: f64 = if (data[2 * j] > 0.) == (j == 14) {
                8.
            } else {
                2.
            };
            data[2 * j] *= 2. / k.sqrt();
        }
        let line = rig.state(&data);
        let f = state[24];
        let energy = 0.5 * (f * f + state[25] * state[25]);
        let mut a = Self {
            q: [
                (line.q[10] + line.q[11]) / 2.,
                line.q[12],
                state[470] + d.g * f,
                state[472] + d.ratio * state[470],
            ],
            v: [
                (line.v[10] + line.v[11]) / 2.,
                line.v[12],
                state[471] / d.m.sqrt(),
                state[473] / d.output_mass.sqrt(),
            ],
            d,
            rig,
            line,
            start: energy,
            peak: f.abs(),
            swept: f.abs(),
            highest: energy,
            ridges: 0,
            first_ridge: -1,
            first: if f.abs() >= 1. { 0 } else { -1 },
            time: 0,
        };
        for (u, v) in state.iter().zip(a.vector()) {
            near(*u, v);
        }
        a.sample();
        a
    }
    pub fn vector(&self) -> Vec<f64> {
        let mut z = self.rig.vector(&self.line);
        for j in self.rig.joints() {
            let k: f64 = if (z[2 * j] > 0.) == (j == 14) { 8. } else { 2. };
            z[2 * j] *= k.sqrt() / 2.;
        }
        z.extend([
            self.x(),
            self.p(),
            self.s(),
            self.v[3] * self.d.output_mass.sqrt(),
        ]);
        z
    }
    pub fn f(&self) -> f64 {
        C * (self.q[1] - self.q[0])
    }
    pub fn speed(&self) -> f64 {
        self.v[1]
    }
    pub fn x(&self) -> f64 {
        self.q[2] - self.d.g * self.f()
    }
    pub fn p(&self) -> f64 {
        self.v[2] * self.d.m.sqrt()
    }
    pub fn s(&self) -> f64 {
        self.q[3] - self.d.ratio * self.x()
    }
    pub fn z(&self) -> f64 {
        self.q[3]
    }
    pub fn output(&self) -> f64 {
        0.5 * (self.s().powi(2) + self.d.output_mass * self.v[3].powi(2))
    }
    pub fn work(&self) -> f64 {
        self.tip() - self.start
    }
    pub fn max_work(&self) -> f64 {
        self.highest - self.start
    }
    fn tip(&self) -> f64 {
        0.5 * (self.f().powi(2) + self.v[1].powi(2))
    }
    fn sample(&mut self) {
        self.swept = self.swept.max(self.f().abs());
        self.highest = self.highest.max(self.tip());
    }
    fn well(&self) -> i8 {
        if self.d.plain || self.x().abs() <= self.d.b {
            0
        } else {
            self.x().signum() as i8
        }
    }
    pub fn ink(&self) -> f64 {
        0.5 * ((self.x() - 2. * self.d.b * f64::from(self.well())).powi(2)
            + self.d.m * self.v[2].powi(2))
    }
    // A physical acceleration and a stiffness at the moving coordinate.
    fn force(&self, i: usize, well: i8) -> (f64, f64) {
        let d = self.d;
        let pull = self.x() - 2. * d.b * f64::from(well) - d.ratio * self.s();
        let reaction = C * (self.f() - d.g * pull);
        let k = 1. + d.ratio * d.ratio;
        let neck = 0.5 * (1. + d.g * d.g * k);
        match i {
            0 => (
                -8. * (self.q[0] - self.line.q[9] + self.line.q[4]) + reaction,
                8. + neck,
            ),
            1 => (-reaction, neck),
            2 => (-pull, k),
            _ => (-self.s(), 1.),
        }
    }
    fn shift(&mut self, i: usize, mut left: f64) {
        let d = self.d;
        let m = [2., 1., d.m, d.output_mass][i];
        let slope = [C * d.g, -C * d.g, 1., 0.][i];
        let mut region = self.well();
        if !d.plain && self.x().abs() == d.b && self.x() * self.v[i] * slope > 0. {
            region = self.x().signum() as i8;
        }
        for _ in 0..10 {
            if left <= 0. {
                return;
            }
            let start = self.q[i];
            let speed = self.v[i];
            let x = self.x();
            let (force, k) = self.force(i, region);
            let rate = (k / m).sqrt();
            let at = |t: f64| {
                let (s, c) = (rate * t).sin_cos();
                (
                    force / k * (1. - c) + speed / rate * s,
                    speed * c + force * s / (rate * m),
                )
            };
            // Split into monotone sections at a velocity zero before
            // searching either ridge. Work maxima need the turning point
            // even on a turn that returns to the same well.
            let mut limit = left;
            if speed * at(limit).1 < 0. {
                limit = bisect(limit, |t| speed * at(t).1 <= 0.);
            }
            let mut edge = None;
            let end = x + slope * at(limit).0;
            let sign = if end > x { 1_i8 } else { -1_i8 };
            if !d.plain && region != sign {
                let boundary = if region == 0 {
                    f64::from(sign) * d.b
                } else {
                    f64::from(region) * d.b
                };
                if f64::from(sign) * (end - boundary) > 0. {
                    limit = bisect(limit, |t| {
                        f64::from(sign) * (x + slope * at(t).0 - boundary) >= 0.
                    });
                    edge = Some(region + sign);
                }
            }
            let (delta, end_speed) = at(limit);
            if i == 1 && d.g > 0. {
                // dE_F/dq_F vanishes where the net force of the two
                // downstream springs vanishes. Bracket it independently.
                let tension = |t: f64| {
                    let dx = slope * at(t).0;
                    x + dx - 2. * d.b * f64::from(region) - d.ratio * (self.s() - d.ratio * dx)
                };
                let old = tension(0.);
                if old * tension(limit) < 0. {
                    let (u, v) = at(bisect(limit, |t| old * tension(t) <= 0.));
                    let e = 0.5 * ((self.f() + C * u).powi(2) + v * v);
                    self.highest = self.highest.max(e);
                }
            }
            self.q[i] = start + delta;
            self.v[i] = end_speed;
            self.sample();
            if let Some(side) = edge {
                self.ridges += 1;
                if self.first_ridge < 0 {
                    self.first_ridge = self.time as i64;
                }
                region = side;
            } else if limit < left {
                self.v[i] = 0.;
            }
            left -= limit;
        }
        panic!("too many monotone sections")
    }
    fn half(&mut self) {
        // The antisymmetric degree of freedom is a separate harmonic
        // oscillator. Rebuild U and V from physical half-differences.
        let dq = 0.5 * (self.line.q[10] - self.line.q[11]);
        let dv = 0.5 * (self.line.v[10] - self.line.v[11]);
        let (sin, cos) = (1.0_f64 / 32.).sin_cos();
        let u = dq * cos + dv * sin * 0.5;
        let p = dv * cos - 2. * dq * sin;
        for i in [3, 2, 1, 0, 1, 2, 3] {
            if i == 3 && self.d.ratio == 0. {
                continue;
            }
            self.shift(i, if i == 0 { 1. / 64. } else { 1. / 128. });
        }
        self.line.q[10] = self.q[0] + u;
        self.line.q[11] = self.q[0] - u;
        self.line.q[12] = self.q[1];
        self.line.v[10] = self.v[0] + p;
        self.line.v[11] = self.v[0] - p;
        self.line.v[12] = self.v[1];
    }
    pub fn step(&mut self) {
        self.time += 1;
        self.half();
        self.rig.between(&mut self.line, Some(true));
        self.half();
        self.peak = self.peak.max(self.f().abs());
        if self.first < 0 && self.peak >= 1. {
            self.first = self.time as i64;
        }
    }
}

fn bisect(mut limit: f64, test: impl Fn(f64) -> bool) -> f64 {
    let mut lo = 0.;
    for _ in 0..56 {
        let mid = 0.5 * (lo + limit);
        if test(mid) {
            limit = mid;
        } else {
            lo = mid;
        }
    }
    limit
}
