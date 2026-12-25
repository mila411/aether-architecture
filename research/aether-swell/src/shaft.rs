//! A return wave driven by useful motion itself. At the first
//! contact the ordinary reflection leaves on a different guide.
//! Behind the work port a massless shaft turns against unit torque
//! and radiates into an impedance Z. Power in = speed + Z speed².
//! No completion event is generated. The second load has unit torque.
use crate::{
    crossing::{mix, Balance, Crossing},
    source::{motion, second, valid_age},
    Result,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Coupled,
    /// Same radiative impedance, wave sent down another line.
    Diverted,
    /// The shaft cannot move. A matched sink takes its input.
    Locked,
}
#[derive(Debug, Clone, Copy)]
pub struct Motor {
    impedance: f64,
    length: f64,
    overlap: f64,
    share: f64,
    route: Route,
}

#[derive(Debug, Clone, Copy)]
pub struct Now {
    pub supplied: f64,
    pub speed: f64,
    pub emitted: f64,
    pub diverted: f64,
    pub arrived: f64,
    pub b: f64,
    pub drive_b: [f64; 2],
    pub other: [f64; 2],
}
#[derive(Debug, Clone, Copy)]
pub struct Estimate {
    pub first: f64,
    pub second: f64,
    pub travelling: f64,
    pub escaped: f64,
    pub diverted: f64,
    pub remaining: f64,
    pub held: f64,
}
impl Estimate {
    pub fn total(self) -> f64 {
        self.first
            + self.second
            + self.travelling
            + self.escaped
            + self.diverted
            + self.remaining
            + self.held
    }
}
#[derive(Debug, Default, Clone, Copy)]
pub struct Range {
    pub low: f64,
    pub high: f64,
}
impl Range {
    fn add(&mut self, rhs: Self, k: f64) {
        let a = k * rhs.low;
        let b = k * rhs.high;
        self.low += a.min(b);
        self.high += a.max(b);
    }
    fn panel(left: f64, right: f64, peak: Option<f64>) -> Self {
        Self {
            low: left.min(right),
            high: left.max(right).max(peak.unwrap_or(0.)),
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub first_at_front: Range,
    pub first: Range,
    pub second: Range,
}

fn supplied(t: f64) -> f64 {
    motion().advanced(t).amplitude().powi(2) / 2.
}
fn b(t: f64) -> f64 {
    second().advanced(t).amplitude()
}
impl Motor {
    pub fn new(
        impedance: f64,
        length: f64,
        overlap: f64,
        share: f64,
        route: Route,
    ) -> Result<Self> {
        Crossing::new(0.5, length, overlap, share)?;
        if !(0.0..=4.).contains(&impedance) || length > 16. {
            return Err("invalid impedance or distance");
        }
        Ok(Self {
            impedance,
            length,
            overlap,
            share,
            route,
        })
    }
    pub fn standard(route: Route) -> Self {
        Self {
            impedance: 1.,
            length: 4.,
            overlap: 0.9,
            share: 0.45,
            route,
        }
    }
    fn speed(self, t: f64) -> f64 {
        if self.route == Route::Locked {
            return 0.;
        }
        let z = supplied(t);
        2. * z / (1. + (1. + 4. * self.impedance * z).sqrt())
    }
    fn return_factor(self) -> f64 {
        if self.route == Route::Coupled {
            self.impedance.sqrt()
        } else {
            0.
        }
    }
    pub fn at(self, t: f64) -> Result<Now> {
        valid_age(t)?;
        let speed = self.speed(t);
        let g = self.return_factor();
        let emitted = -g * speed;
        let arrived = -g * self.speed((t - self.length).max(0.));
        let (drive_b, other) = mix(b(t), arrived, self.share, self.overlap);
        let diverted = match self.route {
            Route::Coupled => 0.,
            Route::Diverted => self.impedance * speed * speed,
            Route::Locked => supplied(t),
        };
        Ok(Now {
            supplied: supplied(t),
            speed,
            emitted,
            diverted,
            arrived,
            b: b(t),
            drive_b,
            other,
        })
    }

    // Integrate in emission coordinates. This keeps the leading edge
    // of the guide out of every quadrature panel.
    fn integrals(self, start: f64, end: f64, panels: usize) -> [f64; 3] {
        let step = (end - start) / (2 * panels) as f64;
        let mut sums = [0.; 3];
        for i in 0..=2 * panels {
            let t = start + i as f64 * step;
            let v = self.speed(t);
            let w = if i == 0 || i == 2 * panels {
                1.
            } else if i % 2 == 0 {
                2.
            } else {
                4.
            };
            for (sum, value) in sums.iter_mut().zip([v, v * v, v * b(t + self.length)]) {
                *sum += step * w * value / 3.;
            }
        }
        sums
    }
    /// Independent optical ports and stored motion in the first
    /// contact are retained even when they cannot reach the second load.
    pub fn measure(self, t: f64, panels: usize) -> Result<Estimate> {
        if !(1..=65536).contains(&panels) || !(0.0..=64.).contains(&t) {
            return Err("invalid quadrature");
        }
        let [first, vv, _] = self.integrals(0., t, panels);
        let seam = (t - self.length).max(0.);
        let [_, back, cross] = self.integrals(0., seam, panels);
        let [_, flight, _] = self.integrals(seam, t, panels);
        // At k=1/2 the ordinary reflection goes elsewhere. Recover it
        // without doing any subtraction at the second worker.
        let Balance {
            remaining,
            held,
            through,
            a,
            ..
        } = Crossing::standard().balance(t)?;
        let incident = second().radiated(t)?;
        let g = self.return_factor();
        let s = self.share;
        let m = 2. * g * self.overlap * (s * (1. - s)).sqrt() * cross;
        let second = s * incident + (1. - s) * g * g * back - m;
        let other = (1. - s) * incident + s * g * g * back + m;
        let diverted = match self.route {
            Route::Coupled => 0.,
            Route::Diverted => self.impedance * vv,
            Route::Locked => a,
        };
        Ok(Estimate {
            first,
            second,
            travelling: g * g * flight,
            escaped: through + a / 2. + other,
            diverted,
            remaining,
            held,
        })
    }

    /// Lower and upper sums on monotone pieces, plus analytic bounds
    /// beyond 32. No Simpson values enter this calculation. Endpoints
    /// are rounded f64 evaluations, not directed interval arithmetic.
    pub fn limits(self, panels: usize) -> Result<Limits> {
        if !(8..=65536).contains(&panels) {
            return Err("invalid enclosure resolution");
        }
        let mut first_at_front = Range::default();
        let mut first = Range::default();
        let mut vv = Range::default();
        let mut cross = Range::default();
        let d = self.length;
        let step = 32. / panels as f64;
        for j in 0..panels {
            let l = step * j as f64;
            let r = step * (j + 1) as f64;
            let v = Range::panel(
                self.speed(l),
                self.speed(r),
                (l <= 2. && 2. <= r).then(|| self.speed(2.)),
            );
            let u = Range::panel(
                b(l + d),
                b(r + d),
                (l + d <= 4.5 && 4.5 <= r + d).then(|| b(4.5)),
            );
            first_at_front.add(v, (d - l).clamp(0., step));
            first.add(v, step);
            vv.add(
                Range {
                    low: v.low * v.low,
                    high: v.high * v.high,
                },
                step,
            );
            cross.add(
                Range {
                    low: v.low * u.low,
                    high: v.high * u.high,
                },
                step,
            );
        }
        // v <= z, z and the optical amplitude b both decrease on this tail.
        let tail = motion().advanced(32.).stored() / 2.;
        first.high += tail;
        vv.high += tail * supplied(32.);
        cross.high += tail * b(32. + d);
        let g = self.return_factor();
        let s = self.share;
        let base = s * second().stored();
        let mut second = Range {
            low: base,
            high: base,
        };
        second.add(vv, (1. - s) * g * g);
        second.add(cross, -2. * g * self.overlap * (s * (1. - s)).sqrt());
        Ok(Limits {
            first_at_front,
            first,
            second,
        })
    }
}
