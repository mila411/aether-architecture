//! A pair of masses coupled to a translating guide by unit viscous
//! contacts. Their only common input after preparation is the guide.
use crate::{
    flight::{Roads, Span},
    Pair, Result,
};

/// Local positions only. A station observes neither the flight times
/// nor the far station's simultaneous state.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Dials {
    pub here: f64,
    pub once: f64,
    pub twice: f64,
    pub thrice: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Comparison {
    pub sent: f64,
    pub remote: f64,
    pub fraction: f64,
}

fn tap(g: f64) -> f64 {
    ((1. - g) * (1. + g) / 3.).sqrt()
}

impl Dials {
    pub fn values(self) -> [f64; 4] {
        [self.here, self.once, self.twice, self.thrice]
    }

    /// Decode the position at local departure and remote reflection.
    /// The three meters receive light on distinct physical guides.
    pub fn compare(self, g: f64) -> Option<Comparison> {
        if !(0.0..1.).contains(&g) || !self.values().iter().all(|x| x.is_finite() && *x > 0.) {
            return None;
        }
        let p = tap(g);
        let remote = (self.once + g * self.twice) / p;
        let sent = (self.twice + g * self.thrice) / p;
        let range = self.here - sent;
        if range <= 1e-10 {
            return None;
        }
        let fraction = (remote - sent) / range;
        fraction.is_finite().then_some(Comparison {
            sent,
            remote,
            fraction,
        })
    }
    fn add(self, rate: Self, h: f64) -> Self {
        Self {
            here: self.here + h * rate.here,
            once: self.once + h * rate.once,
            twice: self.twice + h * rate.twice,
            thrice: self.thrice + h * rate.thrice,
        }
    }
}

/// Two lanes at the second crossing. One terminates in a meter,
/// the other is sent back for one more crossing.
#[derive(Clone, Copy, Debug, Default)]
struct Packet {
    wave: f64,
    second: f64,
    through: f64,
    third: f64,
}
impl Packet {
    fn power(self) -> f64 {
        self.wave * self.wave
            + self.second * self.second
            + self.through * self.through
            + self.third * self.third
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Station {
    pub speed: f64,
    pub mass_position: f64,
    pub dials: Dials,
    pub friction: f64,
    pub metered: f64,
}
impl Station {
    // M v' = a - v/2. Use a local implicit midpoint for exact kinetic
    // work. The contact travels at a + v/2, not at the mass speed.
    fn advance(&mut self, m: f64, g: f64, p: f64, incoming: Packet, h: f64) -> (Packet, Dials) {
        let a = g * incoming.wave;
        let b = (2. * m * self.speed + h * a) / (4. * m + h);
        let rate = Dials {
            here: a + b,
            once: p * incoming.wave,
            twice: incoming.second,
            thrice: incoming.third,
        };
        self.speed += h * (a - b) / m;
        self.mass_position += 2. * h * b;
        self.dials = self.dials.add(rate, h);
        self.friction += h * (a - b) * (a - b);
        self.metered +=
            h * (rate.once * rate.once + rate.twice * rate.twice + rate.thrice * rate.thrice);
        (
            Packet {
                wave: b,
                second: rate.once,
                through: rate.once,
                third: incoming.through,
            },
            rate,
        )
    }
    pub fn stored(self, m: f64) -> f64 {
        self.speed * self.speed * m / 2.
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub span: Span,
    pub masses: Pair,
    pub kick: f64,
    /// Amplitude remaining at the receiving contact after the split.
    pub through: f64,
}
impl Default for Clock {
    fn default() -> Self {
        Self {
            span: Span::REST,
            masses: Pair(0.5, 1.25),
            kick: 2.,
            through: 1.,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub age: f64,
    pub dials: Dials,
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub left: Station,
    pub right: Station,
    pub ticks: [Vec<Mark>; 2],
    /// The first crossing whose local displacement is lost in roundoff
    /// leaves this end without a resolved record from then on.
    pub uncertain: [bool; 2],
    pub peak: f64,
    pub road: f64,
}

impl Clock {
    pub fn coast_speed(self) -> Result<f64> {
        let t = self.span.times()?.sum();
        Ok(if self.through == 1. {
            self.masses.0 * self.kick / (self.masses.sum() + t / 2.)
        } else {
            0.
        })
    }

    /// A finite upper limit, approached from below for 0 < g < 1.
    pub fn travel_limit(self) -> Option<Pair> {
        let g = self.through;
        (g < 1.)
            .then(|| Pair(1. + g * g, 2. * g) * (self.masses.0 * self.kick / ((1. - g) * (1. + g))))
    }

    /// The callback is an outside audit. Only the station's own four
    /// positions enter a comparison. No marks or comparisons drive it.
    pub fn run(
        self,
        n: usize,
        cut: f64,
        mut audit: impl FnMut(f64, Station, Station),
    ) -> Result<Outcome> {
        let grid = self.span.mesh(n)?;
        let h = grid.step();
        let g = self.through;
        let p = tap(g);
        let Pair(ml, mr) = self.masses;
        if ![ml, mr].iter().all(|m| (0.0625..=16.).contains(m))
            || !(0.0..=8.).contains(&self.kick)
            || !(0.0..=1.).contains(&g)
        {
            return Err("invalid clock");
        }
        let mut lines = Roads::<Packet>::empty(grid);
        let mut out = Outcome::default();
        out.left.speed = self.kick;
        let initial = out.left.stored(ml);
        audit(0., out.left, out.right);
        for j in 0..grid.cells(cut)? {
            let (a, b) = lines.take();
            let before = [out.left.dials, out.right.dials];
            let (x, u) = out.left.advance(ml, g, p, a, h);
            let (y, v) = out.right.advance(mr, g, p, b, h);
            out.road += h * (x.power() + y.power() - a.power() - b.power());
            lines.send(x, y);
            let l = out.left;
            let r = out.right;
            let cost = l.metered
                + r.metered
                + l.friction
                + r.friction
                + out.road
                + l.stored(ml)
                + r.stored(mr);
            out.peak = out.peak.max((cost - initial).abs());
            for (i, rate) in [u, v].into_iter().enumerate() {
                let end = before[i].here + h * rate.here;
                let target = out.ticks[i].len() as f64 + 1.;
                if !out.uncertain[i] && end >= target && rate.here > 0. {
                    // No analytic limit or remote motion in the trigger.
                    // An asymptote may round up to an integer pitch.
                    if h * rate.here < 1e-11 * target || before[i].here >= target {
                        out.uncertain[i] = true;
                        continue;
                    }
                    let local = (target - before[i].here) / rate.here;
                    let dials = before[i].add(rate, local);
                    out.ticks[i].push(Mark {
                        age: j as f64 * h + local,
                        dials,
                    });
                }
            }
            audit((j + 1) as f64 * h, l, r)
        }
        let carried = lines
            .plus
            .iter()
            .chain(&lines.minus)
            .map(|x| x.power())
            .sum::<f64>()
            * h;
        if (carried - out.road).abs() > 1e-8 || out.peak > 1e-8 {
            return Err("clock work balance failed");
        }
        out.road = carried;
        Ok(out)
    }
}
