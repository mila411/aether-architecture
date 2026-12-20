//! A pulse occupies a half-open interval. Each receiver integrates its
//! own interval once. The scheduler supplies a chronology, never a phase.
use std::collections::VecDeque;
/// Laboratory units per nominal contact. No material imports this scale.
pub const UNIT: u64 = 1024;

#[derive(Debug, Clone, Copy)]
pub struct Pace {
    pub width: u64,
    pub offset: u64,
    /// Local variations in the interval length, in laboratory units.
    pub jitter: u64,
    pub seed: u64,
}

impl Pace {
    pub const fn fixed(width: u64, offset: u64) -> Self {
        Self {
            width,
            offset,
            jitter: 0,
            seed: 1,
        }
    }
    pub fn clock(self) -> Result<Clock, &'static str> {
        if self.width == 0
            || self.width > 1 << 28
            || self.jitter > self.width / 2
            || self.offset > 1 << 40
        {
            return Err("invalid contact cadence");
        }
        let mut c = Clock {
            pace: self,
            start: self.offset,
            end: self.offset,
        };
        c.advance();
        Ok(c)
    }
}

#[derive(Clone, Debug)]
pub struct Clock {
    pace: Pace,
    start: u64,
    end: u64,
}
impl Clock {
    pub fn start(&self) -> u64 {
        self.start
    }
    pub fn end(&self) -> u64 {
        self.end
    }
    pub fn width(&self) -> u64 {
        self.end - self.start
    }
    /// Only this clock's initial state determines its cadence.
    pub fn advance(&mut self) {
        let p = &mut self.pace;
        let mut width = p.width;
        if p.jitter > 0 {
            p.seed = p.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            width = width - p.jitter + ((p.seed >> 24) % (2 * p.jitter + 1));
        }
        self.start = self.end;
        self.end += width;
    }
}

#[derive(Clone, Copy, Debug)]
struct Pulse {
    start: u64,
    end: u64,
    field: f64,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Receipt {
    pub light: f64,
    /// Energy lost to time mismatch or to arrival before the receiver existed.
    pub escaped: f64,
}

#[derive(Default, Clone, Debug)]
pub struct Guide {
    pulses: VecDeque<Pulse>,
    sent_until: u64,
    read_until: u64,
}
impl Guide {
    /// Amplitude is energy-normalized across the whole interval.
    pub fn launch(&mut self, start: u64, end: u64, amplitude: f64) -> Result<(), &'static str> {
        if start >= end
            || start < self.sent_until.max(self.read_until)
            || !(-1000.0..=1000.).contains(&amplitude)
        {
            return Err("overlapping, late or invalid flight");
        }
        self.sent_until = end;
        if amplitude != 0. {
            self.pulses.push_back(Pulse {
                start,
                end,
                field: amplitude / ((end - start) as f64).sqrt(),
            });
        }
        Ok(())
    }

    pub fn stored(&self) -> f64 {
        self.pulses
            .iter()
            .map(|p| (p.end - p.start) as f64 * p.field * p.field)
            .sum()
    }

    /// Consume the past without exposing a count, path length or timestamp
    /// to the light receiver. The field orthogonal to this exposure escapes.
    pub fn take(&mut self, start: u64, end: u64) -> Result<Receipt, &'static str> {
        if start < self.read_until || end <= start {
            return Err("overlapping or empty exposure");
        }
        self.read_until = end;
        let (mut area, mut removed) = (0., 0.);
        while let Some(p) = self.pulses.front_mut() {
            if p.start >= end {
                break;
            }
            let stop = p.end.min(end);
            area += stop.saturating_sub(p.start.max(start)) as f64 * p.field;
            removed += (stop - p.start) as f64 * p.field * p.field;
            if stop == p.end {
                self.pulses.pop_front();
            } else {
                p.start = stop;
                break;
            }
        }
        let light = area / ((end - start) as f64).sqrt();
        Ok(Receipt {
            light,
            escaped: (removed - light * light).max(0.),
        })
    }
}

/// The lab owns timestamps. A contact sees only the already integrated light.
/// The next field occupies [end + flight, next + flight).
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub site: usize,
    pub start: u64,
    pub end: u64,
    pub next: u64,
    pub receipt: Receipt,
}

/// Directed paths i -> i+1, with both directions present for two sites.
/// Advancing the earliest completed interval is one topological ordering.
pub struct Network<const N: usize> {
    clocks: [Clock; N],
    inbound: [Guide; N],
    flight: u64,
    reverse: bool,
}
impl<const N: usize> Network<N> {
    pub fn new(paces: [Pace; N], flight: u64, reverse: bool) -> Result<Self, &'static str> {
        if N < 2 || flight == 0 || flight > 1 << 42 {
            return Err("invalid network");
        }
        let clocks = paces
            .into_iter()
            .map(Pace::clock)
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| "invalid number of clocks")?;
        Ok(Self {
            clocks,
            inbound: std::array::from_fn(|_| Guide::default()),
            flight,
            reverse,
        })
    }

    pub fn stored(&self) -> f64 {
        self.inbound.iter().map(Guide::stored).sum()
    }
    fn index(&self) -> usize {
        let mut k = 0;
        for j in 1..N {
            let (a, b) = (self.clocks[j].end, self.clocks[k].end);
            if a < b || (a == b && self.reverse) {
                k = j;
            }
        }
        k
    }

    pub fn next_end(&self) -> u64 {
        self.clocks[self.index()].end
    }

    /// Commit one event. The callback may instrument or shutter the path.
    /// The returned amplitude is the actual light sent, after any splitting.
    pub fn contact<E>(&mut self, react: impl FnOnce(Contact) -> Result<f64, E>) -> Result<(), E>
    where
        E: From<&'static str>,
    {
        let i = self.index();
        let c = &mut self.clocks[i];
        let (start, end) = (c.start, c.end);
        let receipt = self.inbound[i].take(start, end)?;
        c.advance();
        let next = c.end;
        let sent = react(Contact {
            site: i,
            start,
            end,
            next,
            receipt,
        })?;
        self.inbound[(i + 1) % N].launch(end + self.flight, next + self.flight, sent)?;
        Ok(())
    }
}
