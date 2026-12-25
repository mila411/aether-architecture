//! A turns, and sends its radiation through the same moving end in
//! several independent transverse components. The only memory that
//! differentiates B and C at birth is a local lossless store.
use crate::{
    guide::{Ray, Slide, Trace},
    Result,
};
use std::f64::consts::FRAC_1_SQRT_2;

pub const FILTER: f64 = 0.4;
pub const HORIZON: f64 = 64.;
const B_ENERGY: f64 = 2797. / 640.;
pub fn prepared() -> f64 {
    4. + 2. * B_ENERGY * (-0.4_f64).exp()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Shared,
    Twins,
    Pinned,
    Matched,
    Diverted,
    Locked,
}
impl Route {
    pub const ALL: [Self; 6] = [
        Self::Shared,
        Self::Twins,
        Self::Pinned,
        Self::Matched,
        Self::Diverted,
        Self::Locked,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::Twins => "twins",
            Self::Pinned => "pinned",
            Self::Matched => "matched",
            Self::Diverted => "diverted",
            Self::Locked => "locked",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub route: Route,
    pub delay: f64,
    pub drag: f64,
    pub mass: f64,
    pub spring: f64,
    pub share: f64,
    pub overlap: f64,
    /// Fraction sent through the all-pass branch. Exchange the two
    /// values to exchange the physical roles of B and C.
    pub storage: [f64; 2],
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            route: Route::Shared,
            delay: 4.,
            drag: 0.15,
            spring: 0.,
            mass: 0.,
            share: 0.41,
            overlap: 0.9,
            storage: [0., 0.75],
        }
    }
}
impl Setup {
    pub fn on(route: Route) -> Self {
        Self {
            route,
            ..Self::default()
        }
    }
    pub fn named(name: &str) -> Result<Self> {
        let mut s = Self::default();
        match name {
            "positive" | "negative" | "neutral" => {
                s.delay = 7.;
                s.drag = 0.035;
                s.share = 0.33;
                if name == "negative" {
                    s.overlap = -s.overlap;
                } else if name == "neutral" {
                    s.overlap = 0.;
                }
            }
            "swap" => s.storage.reverse(),
            "direct" => s.storage = [0.; 2],
            "elastic" => s.spring = 0.04,
            "massive" => s.mass = 1.,
            "meter" => s.drag = 0.30,
            "soft" => s.drag = 0.05,
            "stiff" => s.drag = 0.5,
            _ => {
                s.route = Route::ALL
                    .into_iter()
                    .find(|x| x.label() == name)
                    .ok_or("unknown route")?
            }
        }
        Ok(s)
    }
    fn validate(self, n: u32) -> Result<Slide> {
        if !(0.02..=4.).contains(&self.drag)
            || !(0.25..=24.).contains(&self.delay)
            || !(0.0..=1.).contains(&self.share)
            || !(-1.0..=1.).contains(&self.overlap)
            || !self.storage.iter().all(|q| (0.0..=1.).contains(q))
            || !(16..=4096).contains(&n)
            || self.spring > self.drag * 2.
            || self.spring != 0. && self.route != Route::Shared
        {
            return Err("invalid installation or resolution");
        }
        if self.mass != 0.
            && (self.route != Route::Shared
                || self.spring != 0.
                || self.drag != 0.15
                || !(1. / 64. ..=4.).contains(&self.mass)
                || self.mass * (n as f64) < 8.)
        {
            return Err(
                "inertia control requires shared viscous line, drag .15 and sufficient resolution",
            );
        }
        Slide::new(self.drag, self.spring)
    }
    fn ports(self) -> bool {
        matches!(
            self.route,
            Route::Shared | Route::Twins | Route::Pinned | Route::Matched
        )
    }
    fn index(self, i: usize) -> usize {
        if self.route == Route::Twins {
            i
        } else {
            0
        }
    }
}

/// h'=a-h in the first contact, then v+v²=h²/2 on the shaft.
fn supply(t: f64) -> (f64, f64, f64) {
    let e = (-t).exp();
    let h = 2. * t * t * e;
    let p = h * h / 2.;
    (4. * t * e, h, 2. * p / (1. + (1. + 4. * p).sqrt()))
}
/// Exact response X to b for X'=λ(b-X), and the emitted H b=2X−b.
pub fn local(t: f64) -> [f64; 2] {
    let u = t + 0.5;
    let e = (-FILTER * u).exp() / 5.;
    let b = u * u * e;
    let x = FILTER * e * (u.powi(3) - 0.125) / 3.;
    [b, 2. * x - b]
}
fn product(x: [f64; 2], y: [f64; 2], fraction: f64) -> f64 {
    (1. - fraction) * x[0] * y[0] + fraction * x[1] * y[1]
}
fn filter(x: f64, inputs: [f64; 3], h: f64) -> f64 {
    // Simpson on the exponentially weighted input.
    let e = (-FILTER * h / 2.).exp();
    e * e * x + h * FILTER / 6. * (e * e * inputs[0] + 4. * e * inputs[1] + inputs[2])
}
#[derive(Clone, Copy, Debug, Default)]
struct Source {
    a: f64,
    h: f64,
    v: f64,
    x: f64,
    light: [f64; 2],
    g: [f64; 2],
    signal: [f64; 2],
}
impl Source {
    fn at(s: Setup, t: f64, x: f64) -> Self {
        let (a, h, v) = supply(t);
        let v = if s.route == Route::Locked { 0. } else { v };
        let f = if s.ports() { FRAC_1_SQRT_2 * v } else { 0. };
        let g = [f, 2. * x - f];
        let signal = s.storage.map(|b| product(g, g, b));
        Self {
            a,
            h,
            v,
            x,
            light: local(t),
            g,
            signal,
        }
    }
    fn powers(self, s: Setup) -> [f64; 2] {
        if s.route == Route::Twins {
            self.signal
        } else {
            [self.signal.iter().sum(), 0.]
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
struct Integral {
    first: f64,
    bypass: f64,
    b: f64,
    sent: [f64; 2],
    reflected: [f64; 2],
    cross: [f64; 2],
}
impl Integral {
    fn add(&mut self, d: Self, h: f64) {
        self.first += h * d.first;
        self.bypass += h * d.bypass;
        self.b += h * d.b;
        for i in 0..2 {
            self.sent[i] += h * d.sent[i];
            self.reflected[i] += h * d.reflected[i];
            self.cross[i] += h * d.cross[i];
        }
    }
    /// Integrate in launch coordinates. The moving reflection contributes
    /// K f² and f b(r). A stationary sink with identical loss instead
    /// contributes K f² and sqrt(K) f b(r).
    fn rate(s: Setup, t: f64, src: Source, slides: [Trace; 2], law: Slide) -> Self {
        let mut y = Self {
            first: src.v,
            bypass: (src.a - src.h / 2.).powi(2) + (src.h / 2.).powi(2),
            b: src.light[0].powi(2),
            sent: src.signal,
            ..Self::default()
        };
        y.bypass += match s.route {
            Route::Locked => src.h * src.h / 2.,
            Route::Diverted => src.v * src.v,
            _ => 0.,
        };
        for i in 0..2 {
            let j = s.index(i);
            let k = if s.route == Route::Pinned {
                1.
            } else if s.mass > 0. {
                Ray::from_speed(slides[j].velocity).k
            } else {
                law.at(src.powers(s)[j], slides[j].x).k
            };
            let delay = if s.route == Route::Matched {
                s.delay
            } else {
                slides[j].delay(s.delay)
            };
            let factor = if s.route == Route::Matched {
                k.sqrt()
            } else {
                1.
            };
            y.reflected[i] = k * src.signal[i];
            y.cross[i] = factor * product(src.g, local(t + delay), s.storage[i]);
        }
        y
    }
}
#[derive(Clone, Copy, Debug, Default)]
struct Knot {
    u: f64,
    wall: [Trace; 2],
    source: Source,
    int: Integral,
}
impl Knot {
    fn coordinate(self, s: Setup, i: usize, f: f64) -> f64 {
        let d = if s.route == Route::Matched {
            s.delay
        } else {
            self.wall[i].delay(s.delay)
        };
        self.u + f * d
    }
}
/// Values indexed by one laboratory time. The emission, contact and
/// receipt coordinates are inverted independently for each installation.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reading {
    pub time: f64,
    pub kinetic: f64,
    pub turns: [f64; 3],
    pub delay: [f64; 2],
    pub launch: [Option<f64>; 2],
    pub heat: f64,
    pub spring: f64,
    pub escaped: f64,
    pub prepared_left: f64,
    pub stores: f64,
    pub outbound: f64,
    pub inbound: f64,
}
impl Reading {
    pub fn remaining(self) -> f64 {
        self.prepared_left + self.stores + self.outbound + self.inbound + self.spring + self.kinetic
    }
    pub fn total(self) -> f64 {
        self.turns.iter().sum::<f64>() + self.heat + self.escaped + self.remaining()
    }
}

pub struct Run {
    setup: Setup,
    slide: Slide,
    knots: Vec<Knot>,
}
impl Setup {
    pub fn run(self, n: u32) -> Result<Run> {
        let law = self.validate(n)?;
        let h = 1. / n as f64;
        let mut knots = Vec::with_capacity(64 * n as usize + 1);
        let mut left = Knot {
            source: Source::at(self, 0., 0.),
            ..Knot::default()
        };
        knots.push(left);
        let mut old = Integral::rate(self, 0., left.source, left.wall, law);
        for j in 0..64 * n {
            let t = j as f64 * h;
            let f = |z: f64| {
                if self.ports() {
                    supply(z).2 * FRAC_1_SQRT_2
                } else {
                    0.
                }
            };
            let f0 = left.source.g[0];
            let f1 = f(t + h / 4.);
            let f2 = f(t + h / 2.);
            let f3 = f(t + 0.75 * h);
            let f4 = f(t + h);
            let xm = filter(left.source.x, [f0, f1, f2], h / 2.);
            let xe = filter(xm, [f2, f3, f4], h / 2.);
            let a = Source::at(
                self,
                t + h / 4.,
                filter(left.source.x, [f0, f(t + h / 8.), f1], h / 4.),
            );
            let b = Source::at(self, t + h / 2., xm);
            let c = Source::at(
                self,
                t + 0.75 * h,
                filter(xm, [f2, f(t + 5. * h / 8.), f3], h / 4.),
            );
            let end = Source::at(self, t + h, xe);
            let mut mid = left.wall;
            let mut wall = left.wall;
            if matches!(self.route, Route::Shared | Route::Twins) {
                for i in 0..=self.index(1) {
                    let [p, q, r, z, w] = [left.source, a, b, c, end].map(|v| v.powers(self)[i]);
                    mid[i] = left.wall[i].step(law, self.mass, [p, q, r], h / 2.)?;
                    wall[i] = mid[i].step(law, self.mass, [r, z, w], h / 2.)?;
                }
            }
            let half = Integral::rate(self, t + h / 2., b, mid, law);
            let last = Integral::rate(self, t + h, end, wall, law);
            let mut int = left.int;
            int.add(old, h / 6.);
            int.add(half, h * 2. / 3.);
            int.add(last, h / 6.);
            let right = Knot {
                u: (j + 1) as f64 * h,
                wall,
                source: end,
                int,
            };
            for i in 0..=self.index(1) {
                if right.coordinate(self, i, 1.) <= left.coordinate(self, i, 1.) {
                    return Err("out-of-order return");
                }
            }
            knots.push(right);
            left = right;
            old = last;
        }
        Ok(Run {
            setup: self,
            slide: law,
            knots,
        })
    }
}
struct Cut<'a> {
    a: &'a Knot,
    b: &'a Knot,
    w: f64,
    seen: bool,
}
impl Cut<'_> {
    fn get(&self, f: impl Fn(&Knot) -> f64) -> f64 {
        f(self.a) * (1. - self.w) + f(self.b) * self.w
    }
}
fn b_tail(t: f64) -> f64 {
    let v = 0.8 * (t + 0.5);
    let z = 1. + v * (1. + v * 0.5 * (1. + v / 3. * (1. + v / 4.)));
    24. * (-v).exp() * z / (25. * 0.8_f64.powi(5))
}
impl Run {
    fn cut(&self, t: f64, i: usize, f: f64) -> Cut<'_> {
        let x = |a: &Knot| a.coordinate(self.setup, i, f);
        let n = self.knots.partition_point(|a| x(a) <= t);
        let a = &self.knots[n.saturating_sub(1)];
        let b = &self.knots[n.min(self.knots.len() - 1)];
        let seen = n != 0;
        let w = if !seen || n == self.knots.len() {
            0.
        } else {
            (t - x(a)) / (x(b) - x(a))
        };
        Cut { a, b, w, seen }
    }
    pub fn at(&self, t: f64) -> Result<Reading> {
        if !(0.0..=HORIZON).contains(&t) {
            return Err("laboratory coordinate outside trace");
        }
        let s = self.setup;
        let now = self.cut(t, 0, 0.);
        let mut y = Reading {
            time: t,
            ..Reading::default()
        };
        y.turns[0] = now.get(|v| v.int.first);
        y.escaped = now.get(|v| v.int.bypass);
        y.prepared_left = now.get(|v| {
            let t = v.u;
            4. * (-2. * t).exp() * (1. + 2. * t + 2. * t * t) + 2. * b_tail(t)
        });
        y.stores = now.get(|v| v.source.h.powi(2) / 2.);
        for i in 0..2 {
            let j = s.index(i);
            let m = self.cut(t, j, 0.5);
            let r = self.cut(t, j, 1.);
            let x_b = now.get(|a| {
                s.storage[i] * (a.source.light[0] + a.source.light[1]).powi(2) / (2. * FILTER)
            });
            let x_f = now.get(|a| 2. * s.storage[i] * a.source.x.powi(2) / FILTER);
            y.stores += x_b + x_f;
            let b = now.get(|a| a.int.b) - x_b;
            let f = r.get(|a| a.int.reflected[i]);
            let cross =
                2. * s.overlap * (s.share * (1. - s.share)).sqrt() * r.get(|a| a.int.cross[i]);
            y.turns[i + 1] = s.share * b + (1. - s.share) * f - cross;
            y.escaped += (1. - s.share) * b + s.share * f + cross;
            y.launch[i] = if r.seen && s.ports() {
                Some(r.get(|a| a.u))
            } else {
                None
            };
            y.delay[i] = m.get(|a| a.wall[j].delay(s.delay));
            y.outbound += now.get(|a| a.int.sent[i]) - m.get(|a| a.int.sent[i]);
            y.inbound += m.get(|a| a.int.reflected[i]) - f;
            if s.route == Route::Matched {
                y.heat += m.get(|a| a.int.sent[i] - a.int.reflected[i]);
            } else if i == j {
                y.heat += m.get(|a| a.wall[j].heat);
                y.spring += m.get(|a| self.slide.stored(a.wall[j].x));
                y.kinetic += m.get(|a| s.mass * a.wall[j].velocity.powi(2) / 2.);
            }
        }
        Ok(y)
    }
    pub fn end(&self) -> Reading {
        self.at(HORIZON).expect("fixed positive horizon")
    }
    /// Diagnostic. Unit turns have no feedback into propagation.
    pub fn crossing(&self, i: usize) -> Result<Option<f64>> {
        self.passage(i, 1.)
    }
    /// First passage of a positive mark on the interpolated trace.
    /// An absent mark only describes this trace through HORIZON.
    pub fn passage(&self, i: usize, mark: f64) -> Result<Option<f64>> {
        if !mark.is_finite() || mark <= 0. {
            return Err("require a positive work mark");
        }
        if i >= 3 {
            return Err("unknown load");
        }
        if self.end().turns[i] < mark {
            return Ok(None);
        }
        let (mut lo, mut hi) = (0., HORIZON);
        for _ in 0..48 {
            let m = (lo + hi) / 2.;
            if self.at(m)?.turns[i] < mark {
                lo = m
            } else {
                hi = m
            }
        }
        Ok(Some(hi))
    }
    /// Energy at the shared end. Inactive or independent ends are
    /// excluded. The extra line can consume part of the existing drag.
    pub fn wall_record(&self, u: f64, fraction: f64) -> Result<WallRecord> {
        if self.setup.route != Route::Shared
            || !(0.0..=HORIZON).contains(&u)
            || !(0.0..=1.).contains(&fraction)
        {
            return Err("shared line and a valid drag fraction required");
        }
        let now = self.cut(u, 0, 0.);
        let x = now.get(|a| a.wall[0].x);
        let input = now.get(|a| a.source.signal.iter().sum());
        let ray = if self.setup.mass == 0. {
            self.slide.response(input, x)?
        } else {
            Ray::moving(now.get(|a| a.wall[0].velocity))?
        };
        let lag = self.setup.delay + 2. * x;
        Ok(WallRecord {
            contact: u + lag / 2.,
            arrival: u + lag,
            input,
            speed: ray.speed,
            power: ray.k * ray.k * input,
            witness: ray.witness_power(fraction * self.setup.drag),
            recovered: fraction * now.get(|a| a.wall[0].heat),
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub struct WallRecord {
    pub contact: f64,
    pub arrival: f64,
    pub input: f64,
    pub speed: f64,
    pub power: f64,
    pub witness: f64,
    pub recovered: f64,
}
