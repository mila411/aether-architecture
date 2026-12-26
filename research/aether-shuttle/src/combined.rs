//! Mount the contact clocks and one interrogator on parallel guides
//! with the same initial span. The mirror has a separate slide.
//! Only the local crossing of a pitch releases the first ramp.
use crate::{
    clock::{Clock, Dials},
    echo::{balance, circulate, infer, Mirror},
    Result,
};

pub const PRICE: f64 = 0.46;
pub const GAIN: f64 = 0.999;

#[derive(Clone, Copy, Debug)]
pub enum Method {
    Ring,
    Servo,
}
impl Method {
    pub fn named(s: &str) -> Result<Self> {
        match s {
            "ring" => Ok(Self::Ring),
            "servo" => Ok(Self::Servo),
            _ => Err("expected ring or servo"),
        }
    }
}

/// A reconstruction made at one end, using its own positions only.
/// The chosen drift is provisional. With a non-uniform clock the
/// straight line between two readings is only an interpolation.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub far: f64,
    pub past: f64,
    pub midpoint: f64,
    pub estimate: Option<f64>,
    pub assigned: Option<f64>,
}

pub fn assign(dials: Dials, g: f64, drift: Option<f64>) -> Option<Local> {
    let c = dials.compare(g)?;
    let estimate = drift.filter(|u| u.abs() < 1.);
    let range = dials.here - c.sent;
    Some(Local {
        far: c.remote,
        past: c.sent,
        midpoint: c.sent + range / 2.,
        estimate,
        assigned: estimate.map(|u| c.sent + range * (1. + u) / 2.),
    })
}

/// External audit of a local action. None of the dates below cross
/// the reader interface. The work stroke belongs to the ring alone.
#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub mark: usize,
    pub local: Local,
    pub start: f64,
    pub read_at: f64,
    pub ready: Option<f64>,
    pub actual: f64,
    pub work_at: Option<f64>,
    pub accumulated: f64,
    pub reserve: f64,
}
impl Joint {
    /// One local tick at the requested pitch and a stroke from every
    /// completed unit of the local flywheel. Reject unresolved tails.
    pub fn wire(self) -> Result<&'static str> {
        let w = self.work_at;
        if self.accumulated + self.reserve >= PRICE * (1. + f64::from(w.is_some() as u8)) - 1e-9 {
            return Err("unresolved work tail");
        }
        match w {
            Some(t) if t < self.read_at - 1e-8 => Ok("WT"),
            Some(t) if t > self.read_at + 1e-8 => Ok("TW"),
            Some(_) => Err("unresolved ordering"),
            None => Ok("T"),
        }
    }
}

/// The lab runs the independent clock lane first. Its first pitch
/// releases the probe spring. The second chosen pitch samples the
/// most recent completed experiment. A late answer stays unavailable.
pub fn joint(m: Mirror, method: Method, mark: usize, n: usize) -> Result<Joint> {
    if !(2..=56).contains(&mark) {
        return Err("use a pitch from 2 through 56");
    }
    let clock = Clock {
        span: m.span,
        through: GAIN,
        ..Clock::default()
    };
    let mut positions = Vec::new();
    let run = clock.run(n, 192., |_, l, _| positions.push(l.dials.here))?;
    let ticks = &run.ticks[0];
    let reading = ticks.get(mark - 1).ok_or("pitch not reached")?;
    let start = ticks[0].age;
    let (ready, wind, work_at, accumulated, reserve) = match method {
        Method::Ring => {
            let history = circulate(m, 0.5, 12)?;
            let readings = [history[0].echo.meter, history[1].echo.meter];
            let wind = infer(&readings, 0.5)
                .filter(|v| v.accepted())
                .map(|v| v.drift);
            let work = history.iter().find(|b| b.stored >= PRICE).map(|b| {
                let e = b.echo;
                start + e.end - (b.stored - PRICE) * (e.end - e.front) / e.meter.paid
            });
            let last = history.last().unwrap();
            (
                wind.map(|_| start + history[1].echo.end),
                wind,
                work,
                last.stored,
                last.next.energy,
            )
        }
        Method::Servo => {
            let history = balance(m, 0.5, 1. / 128., 36)?;
            let end = history.last().unwrap();
            let paid = history.iter().map(|b| b.echo.meter.paid).sum();
            (
                end.inference.map(|_| start + end.echo.end),
                end.inference,
                None,
                paid,
                0.,
            )
        }
    };
    let timely = wind.filter(|_| ready.is_some_and(|t| t < reading.age - 1e-8));
    let local = assign(reading.dials, GAIN, timely).ok_or("no comparison yet")?;
    // At the event on the right whose light arrives with this mark,
    // where was the left clock in the medium's time?
    let k = (reading.age - m.span.times()?.1) * n as f64;
    let i = k.floor() as usize;
    let actual = positions[i] + k.fract() * (positions[i + 1] - positions[i]);
    Ok(Joint {
        mark,
        local,
        start,
        read_at: reading.age,
        ready,
        actual,
        work_at,
        accumulated,
        reserve,
    })
}
