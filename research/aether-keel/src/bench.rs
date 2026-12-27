//! Preparations and boundary conditions. Only positions, velocities and
//! in-flight light cross between the individual operations.
use crate::{
    mechanics::{Body, Impact, Law, Rig, Stop, Strip},
    ray::{Direction, Exchange, Ray},
    Result,
};

/// Equal energy and equal total momentum at either sign.
pub fn twin(toward: bool) -> Rig {
    let law = Law {
        hammer: 1. / 48.,
        seat: 1. / 16.,
        preload: 0.125,
        spring: 1.,
        side: 2.,
    };
    let q = 3. / 512.;
    Rig {
        law,
        center: (law.hammer / law.total()) * q,
        drift: 0.,
        q,
        speed: if toward { 4. } else { -4. },
        die: Body {
            mass: 0.125,
            x: 1. / 128.,
            v: 0.,
        },
    }
}

#[derive(Clone, Default, Debug)]
pub struct Record {
    pub duration: f64,
    pub contacts: Vec<Impact>,
    pub incident: f64,
    pub mean_out: f64,
    pub spread: f64,
    pub defects: f64,
    pub momentum_defects: f64,
}
impl Record {
    // Reports are sinks. The return value depends only on the supplied strip.
    pub fn receive(&mut self, s: Strip) -> Rig {
        self.incident += s.incident;
        self.mean_out += s.escaped;
        self.spread += s.spread;
        self.defects += s.residual.abs();
        self.momentum_defects += s.momentum_error.abs();
        for mut event in s.impacts {
            event.at += self.duration;
            self.contacts.push(event);
        }
        self.duration += s.dt;
        s.end
    }
    pub fn energy_out(&self) -> f64 {
        self.mean_out + self.spread + self.contacts.iter().map(|i| i.loss).sum::<f64>()
    }
    pub fn events(&self, kind: Stop) -> impl Iterator<Item = &Impact> {
        self.contacts.iter().filter(move |x| x.kind == kind)
    }
}

/// Matched exits. The four optical samples are the two incident and two outgoing
/// strip means. Strip variance goes to an inaccessible load.
pub fn expose(mut rig: Rig, n: usize, mut light: impl FnMut([f64; 4])) -> Result<(Rig, Record)> {
    if !n.is_power_of_two() || !(64..=4096).contains(&n) {
        return Err("use a power of two from 64 through 4096");
    }
    let mut record = Record::default();
    for _ in 0..n / 64 {
        let strip = rig.advance(1. / n as f64, -8.)?;
        light([-8., 0., strip.out[0], strip.out[1]]);
        rig = record.receive(strip);
    }
    Ok((rig, record))
}

#[derive(Clone, Copy, Debug)]
pub struct Road {
    pub rig: Rig,
    pub end: Body,
    pub c: f64,
    pub energy: f64,
}
impl Road {
    /// The pulse settings describe a possible future emission, not stored energy.
    pub fn observation(rig: Rig) -> Self {
        Self {
            rig,
            end: Body {
                mass: 0.5,
                x: -1.,
                v: 0.,
            },
            c: 8.,
            energy: 1. / 4096.,
        }
    }
    pub fn length(self) -> f64 {
        self.rig.hammer().x - self.end.x
    }
    // H is always to the right of its pair center. Between axial impulses
    // the center's velocity can only decrease, so its distance to a coasting
    // end is concave. Checking both endpoints suffices in this sector.
    fn ordered(self) -> Result<()> {
        if self.end.x < self.rig.center
            && self.end.valid()
            && self.end.v.abs() < self.c
            && (0.25..=256.).contains(&self.c)
        {
            Ok(())
        } else {
            Err("end outside the free guide")
        }
    }
    pub fn coast(self, dt: f64) -> Result<(Self, Strip)> {
        self.ordered()?;
        let s = self.rig.advance(dt, 0.)?;
        let after = Self {
            rig: s.end,
            end: self.end.after(dt),
            ..self
        };
        after.ordered()?;
        Ok((after, s))
    }
    pub fn energy_in_bodies(self) -> f64 {
        self.rig.energy() + self.end.kinetic()
    }
    pub fn momentum(self) -> f64 {
        self.rig.momentum() + self.end.momentum()
    }
    pub fn ray(self, direction: Direction) -> Ray {
        Ray {
            energy: self.energy,
            c: self.c,
            direction,
        }
    }
}

pub fn dark(toward: bool, n: usize, wait: f64) -> Result<Road> {
    let (rig, _) = expose(twin(toward), n, |_| {})?;
    let road = Road::observation(rig);
    if wait == 0. {
        Ok(road)
    } else {
        Ok(road.coast(wait)?.0)
    }
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub outbound: f64,
    pub inbound: f64,
    pub send: Exchange,
    pub turn: Exchange,
    pub catch: Exchange,
    pub after: Road,
    pub record: Record,
    pub residual: f64,
    pub momentum_error: f64,
}
pub fn inquire(road: Road) -> Result<Reading> {
    road.ordered()?;
    let mut record = Record::default();
    let ray = road.ray(Direction::Right);
    let send = ray.emit(road.end)?;
    let s = ray.to_hammer(road.end.x, road.rig)?;
    let outbound = s.dt;
    let rig = record.receive(s);
    let end = send.after.after(outbound);
    Road { rig, end, ..road }.ordered()?;
    let turn = ray.reflect(rig.hammer())?;
    let back = turn.outgoing.ok_or("lost return")?;
    let inbound = back.to_end(rig.hammer().x, end)?;
    let catch = back.absorb(end.after(inbound))?;
    let rig = record.receive(rig.kick(turn.impulse).advance(inbound, 0.)?);
    let after = Road {
        rig,
        end: catch.after,
        ..road
    };
    after.ordered()?;
    let residual = road.energy_in_bodies() + send.cost
        - after.energy_in_bodies()
        - catch.heat
        - record.energy_out();
    let momentum_error = after.momentum() - road.momentum();
    check(residual, momentum_error)?;
    Ok(Reading {
        outbound,
        inbound,
        send,
        turn,
        catch,
        after,
        record,
        residual,
        momentum_error,
    })
}

pub fn check(energy: f64, momentum: f64) -> Result<()> {
    if energy.abs() < 2e-10 && momentum.abs() < 2e-11 {
        Ok(())
    } else {
        Err("unbalanced journey")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    #[default]
    Free,
    /// Prescribe both old lengths, but still pay for all three impulses.
    Scheduled,
    /// Borrow the return time from a separate undisturbed launch with no die in reach.
    Ghost,
    /// An external clamp takes momentum at zero velocity.
    Clamped,
    /// Dump the return into an open port.
    Diverted,
    /// Terminate on the hammer instead of turning the ray outwards.
    Absorbed,
}
#[derive(Clone, Debug)]
pub struct Voyage {
    pub outbound: f64,
    pub inbound: f64,
    pub send: Exchange,
    pub reflected: Ray,
    pub before: Road,
    pub arrival: Option<Exchange>,
    pub after: Road,
    pub escaped: Option<Ray>,
    pub clamp_impulse: f64,
    pub record: Record,
    pub residual: f64,
    pub momentum_error: f64,
}

struct Crossing {
    outbound: f64,
    inbound: f64,
    reflected: Ray,
    before: Road,
    clamp_impulse: f64,
    record: Record,
}

/// Start immediately after emission or reflection at the hammer. Neither
/// operation can be charged inside the flight, which consumes a live ray.
fn crossing(road: Road, route: Route) -> Result<Crossing> {
    road.ordered()?;
    let ray = road.ray(Direction::Left);

    let mut record = Record::default();
    let fixed = road.length() / ray.c;
    let outbound = if route == Route::Scheduled {
        fixed
    } else {
        ray.to_end(road.rig.hammer().x, road.end)?
    };
    let rig = record.receive(road.rig.advance(outbound, 0.)?);
    let end = road.end.after(outbound);
    let (end, reflected, clamp_impulse) = if route == Route::Clamped {
        if end.v != 0. {
            return Err("clamp needs a resting end");
        }
        (
            end,
            Ray {
                direction: Direction::Right,
                ..ray
            },
            2. * ray.momentum(),
        )
    } else {
        let turn = ray.reflect(end)?;
        (turn.after, turn.outgoing.ok_or("missing reflection")?, 0.)
    };

    Road { rig, end, ..road }.ordered()?;
    let s = match route {
        Route::Scheduled => rig.advance(fixed, 0.)?,
        Route::Ghost => {
            let mut ghost = road.rig;
            ghost.die.x += 4096.;
            let a = ghost.advance(outbound, 0.)?;
            let b = reflected.to_hammer(end.x, a.end)?;
            if a.impacts
                .iter()
                .chain(&b.impacts)
                .any(|i| i.kind == Stop::Die)
            {
                return Err("ghost contacted the remote die");
            }
            rig.advance(b.dt, 0.)?
        }
        _ => reflected.to_hammer(end.x, rig)?,
    };
    let inbound = s.dt;
    let rig = record.receive(s);
    let before = Road {
        rig,
        end: end.after(inbound),
        ..road
    };

    before.ordered()?;
    Ok(Crossing {
        outbound,
        inbound,
        reflected,
        before,
        clamp_impulse,
        record,
    })
}

/// State on the section immediately after the ray turns to the left at
/// the hammer. No route, ordinal, reset or work accumulator is retained.
#[derive(Clone, Copy, Debug)]
pub struct Circuit {
    wave: Road,
}
#[derive(Debug)]
pub struct Lap {
    pub next: Circuit,
    pub turn: f64,
    pub back: Ray,
    pub hammer_on_arrival: Body,
    pub seated_on_arrival: bool,
    pub record: Record,
    pub residual: f64,
    pub momentum_error: f64,
}
impl Circuit {
    pub fn start(road: Road) -> Result<(Self, Exchange)> {
        let tx = road.ray(Direction::Left).emit(road.rig.hammer())?;
        road.ordered()?;
        let state = Self::from_section(Road {
            rig: road.rig.kick(tx.impulse),
            ..road
        })?;
        check(
            state.energy() - road.energy_in_bodies() - tx.cost,
            state.momentum() - road.momentum(),
        )?;
        Ok((state, tx))
    }
    /// Resume a left-going packet already paid for at the hammer.
    /// This section carries neither an event number nor an earlier cost.
    /// As in a fresh launch, the first flight must have an accessible end.
    pub fn from_section(wave: Road) -> Result<Self> {
        wave.ordered()?;
        wave.rig.validate()?;
        wave.ray(Direction::Left)
            .to_end(wave.rig.hammer().x, wave.end)?;
        Ok(Self { wave })
    }
    pub fn section(self) -> Road {
        self.wave
    }
    pub fn energy(self) -> f64 {
        self.wave.energy_in_bodies() + self.wave.energy
    }
    pub fn momentum(self) -> f64 {
        self.wave.momentum() + self.wave.ray(Direction::Left).momentum()
    }
    pub fn lap(self) -> Result<Lap> {
        let c = crossing(self.wave, Route::Free)?;
        let r = c.before.rig;
        let tx = c.reflected.reflect(r.hammer())?;
        let next = Self::from_section(Road {
            rig: r.kick(tx.impulse),
            energy: tx.outgoing.ok_or("missing wave")?.energy,
            ..c.before
        })?;
        let residual = self.energy() - next.energy() - c.record.energy_out();
        let momentum_error = next.momentum() - self.momentum();
        check(residual, momentum_error)?;
        Ok(Lap {
            next,
            turn: c.outbound,
            back: c.reflected,
            hammer_on_arrival: r.hammer(),
            seated_on_arrival: r.seated(),
            record: c.record,
            residual,
            momentum_error,
        })
    }
}

pub fn launch(road: Road, route: Route, tail: f64) -> Result<Voyage> {
    let (section, send) = Circuit::start(road)?;
    let Crossing {
        outbound,
        inbound,
        reflected,
        before,
        clamp_impulse,
        mut record,
    } = crossing(section.wave, route)?;
    let rig = before.rig;
    let arrival = match route {
        Route::Diverted => None,
        Route::Absorbed => Some(reflected.absorb(rig.hammer())?),
        _ => Some(reflected.reflect(rig.hammer())?),
    };
    let (rig, escaped, heat) = match arrival {
        None => (rig, Some(reflected), 0.),
        Some(x) => (rig.kick(x.impulse), x.outgoing, x.heat),
    };
    let post = Road { rig, ..before };
    let (after, s) = post.coast(tail)?;
    record.receive(s);
    let residual = road.energy_in_bodies() + send.cost
        - after.energy_in_bodies()
        - record.energy_out()
        - heat
        - escaped.map_or(0., |x| x.energy);
    let momentum_error =
        after.momentum() + clamp_impulse + escaped.map_or(0., Ray::momentum) - road.momentum();
    check(residual, momentum_error)?;
    Ok(Voyage {
        outbound,
        inbound,
        send,
        reflected,
        before,
        arrival,
        after,
        escaped,
        clamp_impulse,
        record,
        residual,
        momentum_error,
    })
}

/// One emission, initially stationary bodies. Distances here are in
/// simulation length units. The experiment samples multiples of 1/64.
pub fn stroke(length: f64) -> Road {
    Road {
        rig: Rig {
            law: Law {
                hammer: 0.125,
                seat: 2.,
                preload: 0.125,
                spring: 1.,
                side: 0.,
            },
            center: 0.,
            drift: 0.,
            q: 0.,
            speed: 0.,
            die: Body {
                mass: 0.5,
                x: 1. / 16.,
                v: 0.,
            },
        },
        end: Body {
            mass: 1.,
            x: -length,
            v: 0.,
        },
        energy: 0.72,
        c: 4.,
    }
}
/// Inverse preparation for a missed blow. Trade some relative kinetic
/// energy for opposite drifts with the struck world's total momentum.
/// Optionally back-project the two intercepts for a full-state comparison.
pub fn counterfeit(match_positions: bool) -> Result<Rig> {
    let r = twin(true);
    let (_, record) = expose(r, 128, |_| {})?;
    let impact = record
        .events(Stop::Die)
        .next()
        .ok_or("no calibration blow")?;
    let mut miss = twin(false);
    miss.drift = impact.after.drift;
    miss.die.v = impact.after.die.v;
    let transferred = miss.law.total() * miss.drift.powi(2) + miss.die.mass * miss.die.v.powi(2);
    miss.speed = -(r.speed.powi(2) - transferred / r.law.reduced()).sqrt();
    if match_positions {
        miss.center -= miss.drift * impact.at;
        miss.die.x -= miss.die.v * impact.at;
    }
    Ok(miss)
}
