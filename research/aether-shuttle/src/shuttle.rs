//! Two mechanical stops and two clocks carried by separate modes on
//! the same span. The clocks release two finite lamps independently.
use crate::{
    bridge::{Bridge, Feed, Installation, Run, Shaft, Side},
    clock::{Clock, Outcome},
    combined::GAIN,
    Pair, Result,
};
use aether_selvage::experiment::CARRIAGE;
pub const FEE: f64 = 1. / 64.;
pub const STROKE: f64 = 3. / 8.;
pub const TURN: f64 = 0.713;
pub const CUT: f64 = 16.;
pub const CATCH: f64 = 1. / 128.;

fn starts(r: &Outcome) -> Result<Pair> {
    let mark = |i: usize| r.ticks[i].first().map(|m| m.age).ok_or("no local trigger");
    Ok(Pair(mark(0)?, mark(1)?))
}

/// Each end triggers independently on the first local pitch. The lab
/// can integrate the separate, one-way clock mode first. No shaft
/// knows either date. Both feeder springs are available from birth.
pub fn release(mut b: Bridge, n: usize, extra: bool) -> Result<(Bridge, Feed)> {
    let c = Clock {
        span: b.span,
        through: GAIN,
        ..Clock::default()
    };
    let r = c.run(n, CUT, |_, _, _| {})?;
    b.origins = starts(&r)?;
    Ok((b, source(b, &r, extra)?))
}
fn source(b: Bridge, r: &Outcome, extra: bool) -> Result<Feed> {
    let mut feed = Feed::oblique(TURN)?;
    if extra {
        let age = r.ticks[0].get(2).ok_or("no third pitch")?.age - b.origins.0;
        feed = feed.then(Side::Left, age, 0.625, Pair(0.4, 0.8))?;
    }
    Ok(feed)
}

/// Prepare a member of the comparison family. The brakes are fitted
/// before the run. The initial launch offsets are set by release or race.
pub fn rig(speed: f64, price: f64, report: f64) -> Result<Bridge> {
    let base = Bridge::new(
        CARRIAGE,
        1.,
        Installation {
            price,
            report,
            ..Installation::SEPARATE
        },
    );
    let mut b = base.retune(speed, true)?;
    b.origins = Pair::ZERO;
    Ok(b)
}

/// The incoming report closes a shutter at this end. A unit spring
/// takes only the accumulated mechanical surplus. Its matched output
/// carries all that work away. The next line has the same flight.
#[derive(Default, Clone, Copy, Debug)]
pub struct Return {
    pub held: f64,
    pub flying: f64,
    pub delivered: f64,
    pub arrival: Option<f64>,
}
pub fn discharge(s: Shaft, flight: f64, cut: f64, price: f64) -> Result<Return> {
    if !(flight > 0.
        && cut >= 0.
        && price > 0.
        && s.catch >= 0.
        && [flight, cut, price, s.catch].iter().all(|x| x.is_finite()))
    {
        return Err("invalid spring or work mark");
    }
    let Some(at) = s.receipt else {
        return Ok(Return {
            held: s.catch,
            ..Return::default()
        });
    };
    if !(0.0..=cut).contains(&at) {
        return Err("unresolved discharge");
    }
    // dx/dt=-x, E=x^2/2. No independent copy for the reader.
    let sent = |time: f64| -s.catch * (-2. * (time - at).max(0.)).exp_m1();
    let delivered = sent(cut - flight);
    let arrival = if delivered > price + 1e-9 {
        Some(at + flight - 0.5 * (-price / s.catch).ln_1p())
    } else {
        None
    };
    Ok(Return {
        held: s.catch - sent(cut),
        flying: sent(cut) - delivered,
        delivered,
        arrival,
    })
}

/// S is the first local stroke, R the first paid report, T a local
/// pitch and W the first successful reciprocal stroke. Each occurs
/// at most once. No dates or speeds appear in the local record.
#[derive(Clone, Debug, Default)]
pub struct Record {
    pub own: Option<f64>,
    pub notice: Option<f64>,
    pub catch: f64,
    pub evidence: Option<f64>,
    pub tokens: String,
}
impl Record {
    /// Two alternatives for the old standby. One identifies self and
    /// receipt as work. The other uses only the reciprocal stroke.
    /// A finite prefix need not settle a missing event.
    pub fn wire(&self, reciprocal: bool) -> String {
        self.tokens
            .chars()
            .filter_map(|s| match s {
                'T' => Some('T'),
                'S' | 'R' if !reciprocal => Some('W'),
                'W' if reciprocal => Some('W'),
                _ => None,
            })
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct Trial {
    pub run: Run,
    pub local: [Record; 2],
    /// Indexed by the end that releases the spring.
    pub returns: [Return; 2],
}

fn read(shaft: Shaft, other: Return, positions: &[f64], n: usize, tick: f64) -> Result<Record> {
    let at = |t: f64| {
        let s = t * n as f64;
        let j = (s as usize).min(positions.len() - 2);
        positions[j] + (s - j as f64) * (positions[j + 1] - positions[j])
    };
    let mut contacts = vec![(tick, 'T')];
    if let Some(t) = shaft.first {
        contacts.push((t, 'S'))
    }
    if let Some(t) = shaft.receipt {
        contacts.push((t, 'R'))
    }
    // Latch the incoming work. A release needs both an occupied
    // local catch at closure and the far spring's paid stroke.
    let evidence = if shaft.catch > 1e-7 {
        shaft
            .receipt
            .zip(other.arrival)
            .map(|(close, arrival)| close.max(arrival))
    } else {
        None
    };
    if let Some(t) = evidence {
        contacts.push((t, 'W'))
    }
    contacts.sort_by(|a, b| a.0.total_cmp(&b.0));
    if contacts.windows(2).any(|v| v[1].0 - v[0].0 <= 1e-8) {
        return Err("unresolved local order");
    }
    Ok(Record {
        own: shaft.first.map(at),
        notice: shaft.receipt.map(at),
        catch: shaft.catch,
        evidence: evidence.map(at),
        tokens: contacts.into_iter().map(|(_, c)| c).collect(),
    })
}

pub fn race(speed: f64, price: f64, fee: f64, pitch: usize, n: usize) -> Result<Trial> {
    experiment(speed, price, fee, pitch, n, false, |_| {})
}
/// Same optical experiment with an optional extra pulse. The callback
/// sees just the divider and can sample it only after a local update.
pub(crate) fn experiment(
    speed: f64,
    price: f64,
    fee: f64,
    pitch: usize,
    n: usize,
    extra: bool,
    mut watch: impl FnMut(crate::bridge::Place),
) -> Result<Trial> {
    if !(1..=4).contains(&pitch) || !(32..=8192).contains(&n) {
        return Err("unsupported pitch or mesh");
    }
    let mut b = rig(speed, price, fee)?;
    let c = Clock {
        span: b.span,
        through: GAIN,
        ..Clock::default()
    };
    let mut series = [Vec::new(), Vec::new()];
    let r = c.run(n, CUT, |_, l, r| {
        series[0].push(l.dials.here);
        series[1].push(r.dials.here);
    })?;
    b.origins = starts(&r)?;
    let run = b.run(&source(b, &r, extra)?, n, CUT, false, |f| watch(f.left))?;
    let end = run.end;
    let Pair(p, q) = b.span.times()?;
    let l = end.left.shaft;
    let h = end.right.shaft;
    let returns = [discharge(l, p, CUT, CATCH)?, discharge(h, q, CUT, CATCH)?];
    let dock = |i: usize, s| {
        read(
            s,
            returns[1 - i],
            &series[i],
            n,
            r.ticks[i].get(pitch - 1).ok_or("pitch unavailable")?.age,
        )
    };
    let local = [dock(0, l)?, dock(1, h)?];
    Ok(Trial {
        run,
        local,
        returns,
    })
}
