//! Two independent local mechanisms, with no access to a remote date.
use crate::{Pair, Result};
use aether_shuttle::{
    clock::Dials,
    combined::GAIN,
    shuttle::{CATCH, STROKE},
};

pub const MASS: [f64; 2] = [0.5, 1.25];
pub const IMPULSE: [f64; 2] = [1., 0.];

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pulse {
    pub clock: [f64; 4],
    pub report: Pair,
    pub echo: Pair,
    pub spring: f64,
}
impl Pulse {
    pub fn power(self) -> f64 {
        self.clock.iter().map(|x| x * x).sum::<f64>()
            + self.report.norm2()
            + self.echo.norm2()
            + self.spring * self.spring
    }
    pub fn scatter(incoming: [Self; 2], gain: f64, rho: f64) -> [Self; 2] {
        std::array::from_fn(|i| {
            let other = incoming[1 - i];
            Self {
                clock: other.clock.map(|a| a * gain),
                report: other.report * (gain * (1. - rho).sqrt()),
                echo: incoming[i].report * (gain * rho.sqrt()),
                spring: other.spring * gain,
            }
        })
    }
}

/// Local positions and cumulative matched absorption. The two returning
/// polarizations in each report share one power meter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sight {
    pub dials: Dials,
    pub mass: f64,
    pub other: Payment,
    pub echo: Payment,
    pub returned: f64,
    pub kept: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Payment {
    pub travel: f64,
    pub energy: f64,
}
impl Payment {
    fn take(&mut self, v: Pair, h: f64) {
        self.travel += h * v.0;
        self.energy += h * v.norm2();
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hand {
    pub sight: Sight,
    pub velocity: f64,
    pub dissipated: f64,
    pub pawl: Pawl,
}

impl Hand {
    // Same unit sliding contacts as Shuttle. No velocity amplitude
    // is interpolated across a change of incoming characteristic.
    pub fn tick(&mut self, side: usize, incoming: [f64; 4], h: f64) -> [f64; 4] {
        let m = MASS[side];
        let [wave, second, through, third] = incoming;
        let a = GAIN * wave;
        let b = (2. * m * self.velocity + h * a) / (4. * m + h);
        let tap = (((1. - GAIN) * (1. + GAIN)) / 3.).sqrt() * wave;
        self.velocity += h * (a - b) / m;
        self.sight.mass += 2. * h * b;
        let d = &mut self.sight.dials;
        d.here += h * (a + b);
        d.once += h * tap;
        d.twice += h * second;
        d.thrice += h * third;
        self.dissipated += h * ((a - b).powi(2) + tap * tap + second * second + third * third);
        [b, tap, tap, through]
    }
    pub fn until(self, m: Meter, incoming: Pulse) -> f64 {
        if self.pawl.closed.is_some() || m.fee == 0. {
            return f64::INFINITY;
        }
        let (so_far, rate, goal) = m.read(self.sight.other, incoming.report);
        if rate > 0. {
            (goal - so_far) / rate
        } else {
            f64::INFINITY
        }
    }

    pub fn work(
        &mut self,
        m: Meter,
        t: f64,
        h: f64,
        power: f64,
        input: Pulse,
    ) -> Result<(Pair, f64)> {
        let recycled = m.outlet.share() * input.spring * input.spring;
        let power = power + recycled;
        let bill = m.fee * power / (STROKE + m.fee);
        if !(0.0..=1.).contains(&bill) {
            return Err("power exceeds the report transducer");
        }
        // The first polarization accumulates one unit of displacement
        // per unit of paid work. The second carries the remaining power.
        let report = Pair(bill, (bill * (1. - bill)).sqrt());
        let p = &mut self.pawl;
        let a = &mut self.sight;
        let near = power - bill;
        let cross = |old: f64, rate: f64, goal: f64| {
            if rate > 0. && goal > old && old + h * rate >= goal {
                Some(t + (goal - old) / rate)
            } else {
                None
            }
        };
        let (old, rate, goal) = m.read(a.other, input.report);
        let mut spring = 0.;
        if p.closed.is_none() {
            let release = cross(old, rate, goal);
            if release.is_some_and(|r| r < t + h - 2e-11) {
                return Err("subdivide at a receipt");
            }
            let open = release.map_or(h, |r| (r - t).clamp(0., h));
            let saved =
                ((p.kept + open * near - STROKE).max(0.) - (p.kept - STROKE).max(0.)).max(0.);
            p.caught += saved;
            p.held += saved;
            p.closed = release;
        } else if m.outlet != Return::Hold {
            let sent = -p.held * (-2. * h).exp_m1();
            p.held -= sent;
            spring = (sent / h).sqrt();
        }
        p.own = p.own.or_else(|| cross(p.kept, near, STROKE));
        p.kept += h * near;
        p.sent += h * bill;
        p.recycled += h * recycled;
        if m.outlet == Return::Witness {
            p.paid = p
                .paid
                .or_else(|| cross(a.returned, input.spring * input.spring, CATCH));
        }
        if m.fee > 0. {
            p.remote = p.remote.or_else(|| {
                cross(
                    a.other.travel,
                    input.report.0,
                    m.fee * (1. - m.reflect).sqrt(),
                )
            });
            let new_energy = p.energy.is_none();
            p.energy = p.energy.or_else(|| {
                cross(
                    a.other.energy,
                    input.report.norm2(),
                    m.fee * (1. - m.reflect),
                )
            });
            if new_energy {
                p.area_at_energy = p
                    .energy
                    .map(|at| a.other.travel + (at - t) * input.report.0);
            }
            p.echo = p
                .echo
                .or_else(|| cross(a.echo.travel, input.echo.0, m.fee * m.reflect.sqrt()));
        }
        a.other.take(input.report, h);
        a.echo.take(input.echo, h);
        a.kept = p.kept;
        a.returned += h * input.spring * input.spring;
        Ok((report, spring))
    }
}

/// All times here are retrospective laboratory annotations. Only local
/// threshold crossings and the state of a spring control its output.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pawl {
    pub kept: f64,
    pub recycled: f64,
    pub sent: f64,
    pub caught: f64,
    pub held: f64,
    pub own: Option<f64>,
    pub closed: Option<f64>,
    pub remote: Option<f64>,
    pub energy: Option<f64>,
    /// First component at the instant the second-moment meter trips.
    pub area_at_energy: Option<f64>,
    pub echo: Option<f64>,
    pub paid: Option<f64>,
}
impl Pawl {
    pub fn witness(self, last: Sight) -> Option<f64> {
        (self.caught > 1e-7 && last.returned > CATCH + 1e-9).then_some(self.closed?.max(self.paid?))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Energy,
    Travel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Return {
    /// Block discharge while continuing to collect a surplus.
    Hold,
    /// Absorb the whole arrival in a separate matched load.
    Witness,
    /// Route a power fraction to the receiving shaft. Dump the rest.
    Shaft(f64),
}
impl Return {
    pub fn share(self) -> f64 {
        match self {
            Self::Shaft(x) => x,
            _ => 0.,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meter {
    pub outlet: Return,
    pub fee: f64,
    /// Power fraction which returns to the sender at the fold.
    pub reflect: f64,
    pub rule: Rule,
}
impl Meter {
    pub fn kept(self) -> f64 {
        STROKE / (STROKE + self.fee)
    }
    fn read(self, payment: Payment, v: Pair) -> (f64, f64, f64) {
        let transmitted = 1. - self.reflect;
        match self.rule {
            Rule::Energy => (payment.energy, v.norm2(), self.fee * transmitted),
            Rule::Travel => (payment.travel, v.0, self.fee * transmitted.sqrt()),
        }
    }
}
