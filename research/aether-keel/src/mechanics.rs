//! The hammer and seat exchange *relative* waves. They also translate.
//! An independently moving die takes the useful impact. No event log is a force.
use crate::Result;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Body {
    pub mass: f64,
    pub x: f64,
    pub v: f64,
}
impl Body {
    pub fn kinetic(self) -> f64 {
        0.5 * self.mass * self.v * self.v
    }
    pub fn momentum(self) -> f64 {
        self.mass * self.v
    }
    pub fn after(self, dt: f64) -> Self {
        Self {
            x: self.x + self.v * dt,
            ..self
        }
    }
    pub fn kick(self, p: f64) -> Self {
        Self {
            v: self.v + p / self.mass,
            ..self
        }
    }
    pub(crate) fn valid(self) -> bool {
        (1. / 4096. ..=65536.).contains(&self.mass) && self.x.abs() <= 1e6 && self.v.abs() <= 256.
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub hammer: f64,
    pub seat: f64,
    pub preload: f64,
    pub spring: f64,
    pub side: f64,
}
impl Law {
    pub fn total(self) -> f64 {
        self.hammer + self.seat
    }
    pub fn beta(self) -> f64 {
        self.seat / self.total()
    }
    pub fn reduced(self) -> f64 {
        self.hammer * self.beta()
    }
    pub fn impedance(self) -> f64 {
        1. + self.side * self.side
    }
    pub fn potential(self, q: f64) -> f64 {
        q * (self.preload + 0.5 * self.spring * q)
    }
    fn poles(self) -> Result<(f64, f64)> {
        let z = self.impedance();
        let d = z * z - 4. * self.reduced() * self.spring;
        if !([self.hammer, self.seat, self.preload, self.spring]
            .iter()
            .all(|x| (1. / 4096. ..=4096.).contains(x))
            && (0. ..=4.).contains(&self.side)
            && d > 1e-5)
        {
            return Err("need positive masses, preload, spring and two resolved real poles");
        }
        let twice = z + d.sqrt();
        Ok((2. * self.spring / twice, twice / (2. * self.reduced())))
    }
}

/// The material and the entire state of the three bodies, in local coordinates
/// increasing from the reader towards the die.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rig {
    pub law: Law,
    pub center: f64,
    pub drift: f64,
    pub q: f64,
    pub speed: f64,
    pub die: Body,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Die,
    Seat,
}

/// This report lives outside the equations of motion. Time is local to one advance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impact {
    pub at: f64,
    pub kind: Stop,
    pub closing: f64,
    pub impulse: f64,
    pub loss: f64,
    pub after: Rig,
}
#[derive(Clone, Debug)]
pub struct Strip {
    pub end: Rig,
    pub dt: f64,
    pub impacts: Vec<Impact>,
    pub out: [f64; 2],
    pub incident: f64,
    pub escaped: f64,
    pub spread: f64,
    pub residual: f64,
    pub momentum_error: f64,
}

// On a constant strip, relative velocity is a sum of two exponentials.
#[derive(Clone, Copy)]
struct Arc {
    rig: Rig,
    a: f64,
    b: f64,
    slow: f64,
    fast: f64,
}
fn area(rate: f64, t: f64) -> f64 {
    -(-rate * t).exp_m1() / rate
}

fn first(mut lo: f64, mut hi: f64, reached: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..72 {
        let mid = lo + 0.5 * (hi - lo);
        if mid == lo || mid == hi {
            break;
        }
        if reached(mid) {
            hi = mid
        } else {
            lo = mid
        }
    }
    hi
}
impl Arc {
    fn at(self, t: f64) -> Rig {
        let r = self.rig;
        Rig {
            q: r.q + self.a * area(self.slow, t) + self.b * area(self.fast, t),
            speed: self.a * (-self.slow * t).exp() + self.b * (-self.fast * t).exp(),
            center: r.center + r.drift * t,
            die: r.die.after(t),
            ..r
        }
    }
    fn square(self, t: f64) -> f64 {
        self.a * self.a * area(2. * self.slow, t)
            + 2. * self.a * self.b * area(self.slow + self.fast, t)
            + self.b * self.b * area(2. * self.fast, t)
    }
    fn extremum(self, end: f64) -> Option<f64> {
        // At most one stationary velocity. Split here before finding zeros
        // of the moving gap's derivative. The endpoints alone can miss a hit.
        if self.a * self.b >= 0. {
            return None;
        }
        let t = (-self.fast * self.b / (self.slow * self.a)).ln() / (self.fast - self.slow);
        (t > 0. && t < end).then_some(t)
    }
    fn die_time(self, end: f64) -> Result<Option<f64>> {
        let closing = |t| {
            let r = self.at(t);
            r.hammer().v - r.die.v
        };
        let mut start = 0.;
        for last in self.extremum(end).into_iter().chain([end]) {
            let (u, v) = (closing(start), closing(last));
            if u.max(v) > 1e-12 || (u.max(v) > 0. && self.at(last).gap() < 0.) {
                let lo = if u < 0. {
                    first(start, last, |t| closing(t) >= 0.)
                } else {
                    start
                };
                let hi = if v < 0. {
                    first(start, last, |t| closing(t) <= 0.)
                } else {
                    last
                };
                if self.at(hi).gap() <= 0. {
                    let hit = first(lo, hi, |t| self.at(t).gap() <= 0.);
                    if closing(hit) <= 1e-10 || hit <= 0. {
                        return Err("unresolved die contact");
                    }
                    return Ok(Some(hit));
                }
            }
            start = last;
        }
        Ok(None)
    }

    fn next(self, t: f64, front: Option<Front>, dt: f64) -> Result<(f64, Option<Stop>, bool)> {
        // The non-positive drive permits only a turn towards contraction.
        let held = self.rig.seated();
        let seat = !held && self.at(t).q <= 0.;
        let until = if seat {
            first(0., t, |s| self.at(s).q <= 0.)
        } else {
            t
        };
        let mut limit = until;
        let mut arrived = false;
        let mut too_fast = false;
        if let Some(ray) = front {
            // Only the arc *before* the first incidence can constrain the
            // flight. A collision or speed limit beyond it is immaterial.
            let fast = |s| self.at(s).hammer().v.abs() >= ray.c;
            if fast(0.) {
                return Err("unresolved ray speed");
            }
            let mut lo = 0.;
            for hi in self.extremum(until).into_iter().chain([until]) {
                if fast(hi) {
                    limit = first(lo, hi, fast);
                    too_fast = true;
                    break;
                }
                lo = hi;
            }
            let reaches = |s| ray.x + ray.c * (dt + s) >= self.at(s).hammer().x;
            if reaches(limit) {
                let meet = first(0., limit, reaches);
                if too_fast && meet == limit {
                    return Err("unresolved ray speed");
                }
                limit = meet;
                arrived = true;
            }
        }
        if let Some(hit) = self.die_time(limit)? {
            if arrived && limit - hit < 1e-11 {
                return Err("simultaneous contact and ray");
            }
            return Ok((hit, Some(Stop::Die), false));
        }
        if arrived {
            if seat && until - limit < 1e-11 {
                return Err("simultaneous contact and ray");
            }
            return Ok((limit, None, true));
        }
        if too_fast {
            return Err("unresolved ray speed");
        }
        Ok((until, seat.then_some(Stop::Seat), false))
    }
}

/// A right-going characteristic, used to end an advance at incidence.
#[derive(Clone, Copy)]
pub(crate) struct Front {
    pub x: f64,
    pub c: f64,
}

impl Rig {
    pub fn hammer(self) -> Body {
        Body {
            mass: self.law.hammer,
            x: self.center + self.law.beta() * self.q,
            v: self.drift + self.law.beta() * self.speed,
        }
    }
    pub fn pedestal(self) -> Body {
        let f = self.law.hammer / self.law.total();
        Body {
            mass: self.law.seat,
            x: self.center - f * self.q,
            v: self.drift - f * self.speed,
        }
    }
    pub fn gap(self) -> f64 {
        self.die.x - self.hammer().x
    }
    pub fn energy(self) -> f64 {
        self.die.kinetic()
            + self.hammer().kinetic()
            + self.pedestal().kinetic()
            + self.law.potential(self.q)
    }
    pub fn momentum(self) -> f64 {
        self.die.momentum() + self.drift * self.law.total()
    }
    pub fn seated(self) -> bool {
        self.q == 0. && self.speed == 0.
    }
    pub fn kick(self, p: f64) -> Self {
        Self {
            drift: self.drift + p / self.law.total(),
            speed: self.speed + p / self.law.hammer,
            ..self
        }
    }
    pub(crate) fn validate(self) -> Result<()> {
        if !(self.hammer().valid()
            && self.pedestal().valid()
            && self.die.valid()
            && (0. ..=128.).contains(&self.q)
            && self.gap() >= -1e-12
            && !(self.q == 0. && self.speed < 0.))
        {
            return Err("invalid rig or a crossed boundary");
        }
        Ok(())
    }
    fn collide(&mut self, kind: Stop, at: f64) -> Result<Impact> {
        let (closing, mu) = match kind {
            Stop::Seat => {
                if self.gap() < 1e-11 {
                    return Err("three-body contact");
                }
                self.q = 0.;
                (-self.speed, self.law.reduced())
            }
            Stop::Die => {
                if self.q < 1e-11 {
                    return Err("three-body contact");
                }
                let h = self.hammer();
                self.die.x = h.x;
                (
                    h.v - self.die.v,
                    h.mass * self.die.mass / (h.mass + self.die.mass),
                )
            }
        };
        if !(closing > 0. && at > 0.) {
            return Err("unresolved impact");
        }
        let impulse = mu * closing;
        match kind {
            Stop::Seat => self.speed = 0.,
            Stop::Die => {
                *self = self.kick(-impulse);
                self.die = self.die.kick(impulse);
            }
        }
        Ok(Impact {
            at,
            kind,
            closing,
            impulse,
            loss: 0.5 * impulse * closing,
            after: *self,
        })
    }
    /// Evolve with non-positive incident amplitude on the front differential port.
    pub fn advance(self, dt: f64, drive: f64) -> Result<Strip> {
        self.flow(dt, drive, None)
    }

    pub(crate) fn intercept(self, front: Front) -> Result<Strip> {
        if !(front.x < self.hammer().x && front.x.abs() < 1e6 && (0.25..=256.).contains(&front.c)) {
            return Err("invalid incident front");
        }
        self.flow(256., 0., Some(front))
    }
    fn flow(self, h: f64, drive: f64, front: Option<Front>) -> Result<Strip> {
        self.validate()?;
        if !(h > 0. && h <= 256. && (-32. ..=0.).contains(&drive)) {
            return Err("invalid exposure");
        }
        let law = self.law;
        let (slow, fast) = law.poles()?;
        let mut r = self;
        let mut dt = 0.;
        let mut impacts = Vec::new();
        let mut square = 0.;
        let mut arrived = false;
        while dt < h {
            let force = 2. * drive - law.preload - law.spring * r.q;
            let a = if r.seated() {
                0.
            } else {
                (force / law.reduced() - slow * r.speed) / (fast - slow)
            };
            let arc = Arc {
                rig: r,
                a,
                b: r.speed - a,
                slow,
                fast,
            };

            if r.gap() <= 1e-12
                && (r.hammer().v - r.die.v).abs() <= 1e-12
                && force - law.impedance() * r.speed > 0.
            {
                return Err("sustained die contact");
            }
            let (span, stop, hit_ray) = arc.next(h - dt, front, dt)?;
            arrived = hit_ray;
            if !(span > 0. && dt + span > dt) {
                return Err("unresolved flight");
            }
            square += arc.square(span);
            r = arc.at(span);
            dt += span;
            if let Some(kind) = stop {
                if impacts.len() >= 4 {
                    return Err("contact cascade");
                }
                impacts.push(r.collide(kind, dt)?);
                if kind == Stop::Die
                    && 2. * drive - law.preload - law.spring * r.q - law.impedance() * r.speed > 0.
                {
                    return Err("sustained die contact");
                }
            } else {
                break;
            }
        }
        if front.is_some() && !arrived {
            return Err("no intercept by flight cut");
        }
        r.validate()?;
        let mean = (r.q - self.q) / dt;
        let out = [mean - drive, law.side * mean];
        let escaped = dt * (out[0] * out[0] + out[1] * out[1]);
        let incident = dt * drive * drive;
        let spread = law.impedance() * (square - dt * mean * mean).max(0.);
        let losses = impacts.iter().map(|i| i.loss).sum::<f64>();
        let residual = self.energy() + incident - r.energy() - escaped - spread - losses;
        let momentum_error = r.momentum() - self.momentum();
        if !(residual.abs() < 2e-10 && momentum_error.abs() < 2e-11) {
            return Err("unbalanced mechanical strip");
        }
        Ok(Strip {
            end: r,
            dt,
            impacts,
            out,
            incident,
            escaped,
            spread,
            residual,
            momentum_error,
        })
    }
}
