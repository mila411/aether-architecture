//! One receiver, one rotor, one local time base. Even a silent station
//! can mark when its own shutter would have opened. No remote clock.
use super::trace::{Trace, LEN, RATE};
use super::Result;
use aether_optics::matter::Clock;

fn tilt([x, y, z]: [f64; 3]) -> Result<f64> {
    let t = z / x.hypot(y).hypot(z);
    t.is_finite().then_some(t).ok_or("lost receiver")
}

#[derive(Clone, Copy)]
pub struct Station {
    alarm: f64,
    clock: Clock,
    turns: f64,
    last: f64,
    origin: Option<f64>,
    filled: usize,
    film: Trace,
}

impl Station {
    pub fn arm(q: [f64; 3], alarm: f64) -> Result<Self> {
        if !alarm.is_finite() || alarm <= 0. {
            return Err("invalid local alarm");
        }
        Ok(Self {
            alarm,
            clock: Clock::start([q[0], q[1]])?,
            turns: 0.,
            last: tilt(q)?,
            origin: None,
            filled: 0,
            film: [0.; LEN],
        })
    }
    pub fn set_alarm(&mut self, alarm: f64) -> Result {
        if self.origin.is_some() || !alarm.is_finite() || alarm <= self.turns {
            return Err("missed alarm");
        }
        self.alarm = alarm;
        Ok(())
    }
    /// Observe only our own displacement. Return true on the one step
    /// when our local turn counter first reaches its alarm setting.
    pub fn observe(&mut self, q: [f64; 3]) -> Result<bool> {
        let previous = self.turns;
        self.turns = self.clock.read([q[0], q[1]])?;
        let next = tilt(q)?;
        let mut released = false;
        if let Some(start) = self.origin {
            while self.filled < LEN {
                let target = start + (self.filled + 1) as f64 / RATE as f64;
                if target > self.turns {
                    break;
                }
                self.film[self.filled] =
                    self.last + (next - self.last) * (target - previous) / (self.turns - previous);
                self.filled += 1;
            }
        } else if self.turns >= self.alarm {
            self.origin = Some(self.turns);
            released = true;
        }
        self.last = next;
        Ok(released)
    }
    pub fn age(&self) -> Option<f64> {
        self.origin.map(|s| self.turns - s)
    }
    pub fn reopen(q: [f64; 3]) -> Result<Self> {
        let mut receiver = Self::arm(q, 1.)?;
        receiver.origin = Some(0.);
        Ok(receiver)
    }
    pub fn trace(&self) -> Option<Trace> {
        (self.filled == LEN).then_some(self.film)
    }
}
