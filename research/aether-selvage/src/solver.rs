//! Advance in the medium's time. Each guide has its own retarded age.
//! A change of incident field is a boundary of the quadrature only.
use crate::{
    law::{Contact, Ledger, Material, Motion},
    load::{Installation, Marks, Payment},
    source::Light,
    Pair, Result,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub time: f64,
    pub motion: Motion,
    pub ledger: Ledger,
    pub payment: Payment,
}
impl Frame {
    pub fn launch(self, m: Material) -> Pair {
        let Pair(b, c) = m.length + self.motion.stretch;
        let Pair(sb, sc) = m.scale();
        Pair(self.time - b / sb, self.time - c / sc)
    }
    pub fn balance(self, m: Material) -> f64 {
        self.ledger.received.sum() - self.ledger.spent() - self.motion.kinetic(m)
    }
    /// Remaining source work after platform exchange, plus kinetic energy at
    /// the plate. Includes rays in flight. A numerical estimate.
    pub fn reserve(self, m: Material, light: &Light) -> f64 {
        light.supply().sum() - m.scale().dot(self.ledger.received) + self.motion.kinetic(m)
    }
    fn add(mut self, d: Contact, h: f64, meter: Installation) -> Self {
        self.payment = self.payment.add(meter.rate(d.flux.loads), h);
        self.motion = self.motion.add(d.change, h);
        self.ledger = self.ledger.add(d.flux, h);
        self
    }
}

mod replay;
pub use replay::{compose, Score};

trait Rays {
    fn boundary(&self, i: usize, part: usize) -> Option<f64>;
    fn wave(&self, i: usize, part: usize, s: f64) -> Pair;
}
impl Rays for Light {
    fn boundary(&self, _: usize, part: usize) -> Option<f64> {
        self.edge(part)
    }
    fn wave(&self, i: usize, part: usize, s: f64) -> Pair {
        self.sample(i, part, s)
    }
}

struct Flight<'a> {
    m: Material,
    light: &'a dyn Rays,
    piece: [usize; 2],
    meter: Installation,
}
impl Flight<'_> {
    fn rate(&self, mut f: Frame, t: f64) -> Result<Contact> {
        f.time = t;
        let s = f.launch(self.m);
        f.motion.meet(
            self.m,
            [
                self.light.wave(0, self.piece[0], s.0),
                self.light.wave(1, self.piece[1], s.1),
            ],
        )
    }
    fn step(&self, f: Frame, h: f64) -> Result<Frame> {
        let t = f.time;
        let a = self.rate(f, t)?;
        let b = self.rate(f.add(a, h / 2., self.meter), t + h / 2.)?;
        let c = self.rate(f.add(b, h / 2., self.meter), t + h / 2.)?;
        let d = self.rate(f.add(c, h, self.meter), t + h)?;
        let mut y = f
            .add(a, h / 6., self.meter)
            .add(b, h / 3., self.meter)
            .add(c, h / 3., self.meter)
            .add(d, h / 6., self.meter);
        y.time = t + h;
        Ok(y)
    }
    fn gap(&self, f: Frame) -> [f64; 2] {
        let s = f.launch(self.m);
        std::array::from_fn(|i| {
            self.light
                .boundary(i, self.piece[i])
                .unwrap_or(f64::INFINITY)
                - if i == 0 { s.0 } else { s.1 }
        })
    }
    fn advance(&mut self, f: Frame, h: f64) -> Result<Frame> {
        let mut y = self.step(f, h)?;
        // Both s_i increase. Bisect to the earlier of the two next
        // fronts, keeping one-sided fields for all four stages.
        if self.gap(y).into_iter().any(|x| x <= 0.) {
            let (mut a, mut b) = (0., h);
            for _ in 0..42 {
                let mid = (a + b) / 2.;
                let p = self.step(f, mid)?;
                if self.gap(p).into_iter().any(|x| x <= 0.) {
                    y = p;
                    b = mid;
                } else {
                    a = mid
                }
            }
        }
        for (i, x) in self.gap(y).into_iter().enumerate() {
            if x < -1e-10 {
                return Err("unresolved optical front");
            }
            if x <= 1e-13 {
                self.piece[i] += 1
            }
        }
        if !y.balance(self.m).is_finite()
            || y.time <= f.time
            || (y.motion.angle - f.motion.angle).norm2() > 0.04
        {
            return Err("unresolved integration step");
        }
        Ok(y)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub end: Frame,
    pub peak_error: f64,
    pub remaining: f64,
    pub steps: usize,
    pub marks: Marks,
    pub meter: Installation,
}

/// n steps per unit until both last fronts, then n/4. Observation
/// receives copies and cannot affect the integration or its horizon.
pub fn observe(
    light: &Light,
    m: Material,
    until: f64,
    n: usize,
    read: impl FnMut(Frame),
) -> Result<Reading> {
    run(light, m, Installation::SEPARATE, until, n, read)
}
pub fn run(
    light: &Light,
    m: Material,
    meter: Installation,
    until: f64,
    n: usize,
    mut read: impl FnMut(Frame),
) -> Result<Reading> {
    meter.validate()?;
    if m.drift != 0. && meter.report > 0. {
        return Err("the receipt lines require a stationary base");
    }
    let mut marks = Marks::default();
    if !(64..=2048).contains(&n) || !(0.0..=8192.).contains(&until) || until * n as f64 > 4_194_304.
    {
        return Err("unsupported cut or step");
    }
    let mut f = Frame {
        motion: m.birth()?,
        ..Frame::default()
    };
    let mut flight = Flight {
        m,
        light,
        piece: [0; 2],
        meter,
    };
    let mut peak = 0f64;
    let mut steps = 0;
    read(f);
    while f.time < until {
        let scale = if flight.piece.iter().any(|&i| light.edge(i).is_some()) {
            1.
        } else {
            4.
        };
        let h = (scale / n as f64).min(until - f.time);
        let previous = f;
        f = flight.advance(f, h)?;
        marks.update(
            meter.price,
            previous.time,
            f.time,
            previous.payment.work,
            f.payment.work,
        );
        peak = peak.max(f.balance(m).abs());
        read(f);
        steps += 1;
    }
    Ok(Reading {
        marks,
        meter,
        end: f,
        peak_error: peak,
        remaining: f.reserve(m, light),
        steps,
    })
}

impl Reading {
    /// A conservative screen on *first* marks. The caller supplies a
    /// numerical margin in work units, separate from physical reserve.
    pub fn outcome(self, margin: f64) -> Result<&'static str> {
        if !margin.is_finite()
            || margin <= 0.
            || self.peak_error > margin
            || self.remaining < -margin
        {
            return Err("insufficient numerical margin");
        }
        let p = self.meter.price;
        let [a, b] = self.marks.0;
        let w = self.end.payment.work;
        for (job, paid) in [(a, w.0), (b, w.1)] {
            if (job.is_some() && paid < p + margin)
                || (job.is_none()
                    && paid + self.remaining.max(0.) * self.meter.kept() + margin >= p)
            {
                return Ok("open");
            }
        }
        let [x, y] = self.meter.load.names();
        Ok(match (a, b) {
            (Some(_), Some(_)) => "both",
            (Some(_), None) => x,
            (None, Some(_)) => y,
            (None, None) => "none",
        })
    }
}

/// Regular snapshots for a separate observer. Resolve any front inside
/// a sample interval without leaking its presence via the frame spacing.
pub fn film(light: &Light, m: Material, n: usize, decimals: u32) -> Result<Vec<crate::eye::Pose>> {
    watch(light, m, n, decimals, |_| {})
}
/// The optional laboratory ledger is separate from the position movie.
pub fn watch(
    light: &Light,
    m: Material,
    n: usize,
    decimals: u32,
    check: impl FnMut(Frame),
) -> Result<Vec<crate::eye::Pose>> {
    record(light, m, n, decimals, check)
}
fn frames(
    light: &dyn Rays,
    m: Material,
    n: usize,
    span: usize,
    mut read: impl FnMut(Frame) -> Result<()>,
) -> Result<()> {
    if ![64, 128, 256, 512, 1024].contains(&n) || !(1..=16).contains(&span) {
        return Err("invalid sampling");
    }
    let mut f = Frame {
        motion: m.birth()?,
        ..Frame::default()
    };
    let mut flight = Flight {
        m,
        light,
        piece: [0; 2],
        meter: Installation::SEPARATE,
    };
    for j in 0..=span * n {
        let next = j as f64 / n as f64;
        while f.time < next {
            f = flight.advance(f, next - f.time)?
        }
        read(f)?;
    }
    Ok(())
}

fn record(
    light: &dyn Rays,
    m: Material,
    n: usize,
    decimals: u32,
    mut check: impl FnMut(Frame),
) -> Result<Vec<crate::eye::Pose>> {
    if decimals > 16 {
        return Err("invalid sampling");
    }
    let mut movie = Vec::new();
    let factor = 10f64.powi(decimals as i32);
    frames(light, m, n, 5, |f| {
        check(f);
        let p = crate::eye::Pose {
            x: f.motion.x,
            angle: f.motion.angle,
        };
        movie.push(crate::eye::Pose::from_values(
            p.values().map(|x| (x * factor).round() / factor),
        )?);
        Ok(())
    })?;
    Ok(movie)
}

mod curve;
pub use curve::{Curve, Sampling};

// A second experiment starts with a supplied moving linkage. Both
// incoming guides are dark throughout. The reflected guides stay live.
struct Quiet;
impl Rays for Quiet {
    fn boundary(&self, _: usize, _: usize) -> Option<f64> {
        None
    }
    fn wave(&self, _: usize, _: usize, _: f64) -> Pair {
        Pair::ZERO
    }
}

/// Continue a given state for one unit with no incoming wave. The
/// observer sees motion only. Initial kinetic energy belongs to the
/// supplied state, so a ledger with a zero opening balance would mislead.
pub fn coast(m: Material, start: Motion, n: usize, mut read: impl FnMut(Motion)) -> Result<()> {
    if !(64..=2048).contains(&n) {
        return Err("invalid coast resolution");
    }
    let mut flight = Flight {
        m,
        light: &Quiet,
        piece: [0; 2],
        meter: Installation::SEPARATE,
    };
    let mut f = Frame {
        motion: start,
        ..Frame::default()
    };
    start.meet(m, [Pair::ZERO; 2])?;
    read(start);
    for _ in 0..n {
        f = flight.advance(f, 1. / n as f64)?;
        read(f.motion);
    }
    Ok(())
}
