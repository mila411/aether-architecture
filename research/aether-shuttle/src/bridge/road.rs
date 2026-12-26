//! Write velocity strips in chronological order. A jump that reaches
//! a station part-way through a cell splits that cell. Carry this split
//! across the next flight, including its optical receipt and load.
use super::{
    contact::{End, Rate},
    Bearing, Feed, Installation, Pair, Place, Result, Side,
};

#[derive(Clone, Copy, Debug, Default)]
struct Segment {
    stop: f64,
    field: Pair,
    load: f64,
    report: f64,
}
#[derive(Clone, Debug)]
pub(super) struct Strip {
    first: Segment,
    rest: Vec<Segment>,
}
impl Default for Strip {
    fn default() -> Self {
        Self {
            first: Segment {
                stop: 1.,
                ..Segment::default()
            },
            rest: vec![],
        }
    }
}
impl Strip {
    fn pieces(&self) -> impl Iterator<Item = &Segment> {
        std::iter::once(&self.first).chain(self.rest.iter())
    }
    fn append(&mut self, p: Segment, first: bool) {
        if first {
            self.first = p
        } else {
            self.rest.push(p)
        }
    }
    pub fn reverse(&mut self) {
        if self.rest.is_empty() {
            return;
        }
        let mut start = 0.;
        let mut v: Vec<_> = self
            .pieces()
            .map(|&p| {
                let stop = 1. - start;
                start = p.stop;
                Segment { stop, ..p }
            })
            .collect();
        v.reverse();
        self.first = v[0];
        self.rest = v[1..].to_vec();
    }
    pub fn sum(&self, h: f64) -> Cargo {
        let mut before = 0.;
        let mut out = Cargo::default();
        for p in self.pieces() {
            let width = h * (p.stop - before);
            out.light += width * p.field.norm2();
            out.travel = out.travel + p.field * width;
            out.load += width * p.load;
            out.report += width * p.report;
            before = p.stop
        }
        out
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cargo {
    pub light: f64,
    pub travel: Pair,
    pub load: f64,
    pub report: f64,
}
impl Cargo {
    pub fn update(&mut self, input: Self, output: Self) {
        self.light += input.light - output.light;
        self.travel = self.travel + input.travel - output.travel;
        self.load += input.load - output.load;
        self.report += input.report - output.report;
    }
    pub fn total(self) -> f64 {
        self.light + self.load + self.report
    }
}

struct Cell<'a> {
    end: End,
    feed: &'a Feed,
    part: usize,
    field: Pair,
    start: Bearing,
    t: f64,
}

impl Cell<'_> {
    /// The unknown midpoint is entirely local. In particular the
    /// incident bridge characteristic is already frozen on this strip.
    fn step(&self, width: f64) -> Result<(Bearing, Rate)> {
        let e = self.end;
        let mut mid = self.start;
        for _ in 0..40 {
            let s = e.launch(self.t + width * 0.5, mid);
            let f = self.feed.sample(e.side as usize, self.part, s)?;
            let r = e.respond(mid, f, self.field, width)?;
            let b = self.start.add(r.change, width * 0.5);
            if b.delta(mid) < 4e-29 {
                return Ok((self.start.add(r.change, width), r));
            }
            mid = b;
        }
        Err("local midpoint failed to converge, refine the grid")
    }
    fn reach(&self, h: f64) -> Result<(f64, Bearing, Rate, bool)> {
        let (s, r) = self.step(h)?;
        let Some(next) = self.feed.front(self.end.side as usize, self.part) else {
            return Ok((h, s, r, false));
        };
        let at = |d, b| self.end.launch(self.t + d, b) - next;
        if at(h, s) < -2e-13 {
            return Ok((h, s, r, false));
        }
        let (mut a, mut b) = (0., h);
        for _ in 0..45 {
            let w = 0.5 * (a + b);
            if at(w, self.step(w)?.0) < 0. {
                a = w
            } else {
                b = w
            }
        }
        let d = if h - b < 2e-13 { h } else { b };
        let (s, r) = self.step(d)?;
        Ok((d, s, r, true))
    }
}
pub(super) struct Port<'a> {
    pub time: f64,
    pub h: f64,
    pub end: End,
    pub feed: &'a Feed,
    pub load: Installation,
}
impl Port<'_> {
    pub fn advance(
        self,
        station: &mut Place,
        input: &Strip,
        pickup: &mut impl FnMut(Side, f64, f64, f64),
    ) -> Result<Strip> {
        let h = self.h;
        let mut at = 0.;
        let mut out = Strip::default();
        let mut first = true;
        for p in input.pieces() {
            while at < p.stop {
                let t = self.time + h * at;
                let cell = Cell {
                    end: self.end,
                    feed: self.feed,
                    part: station.part,
                    field: p.field,
                    start: station.bearing,
                    t,
                };
                let width = h * (p.stop - at);
                let (dt, b, r, front) = cell.reach(width)?;
                if front {
                    station.part += 1
                }
                let stop = if dt == width {
                    p.stop
                } else {
                    (at + dt / h).min(p.stop)
                };
                if stop <= at {
                    if front {
                        continue;
                    }
                    return Err("unresolved cell fragment");
                }
                let split = self.load.load.rates(r.account.outgoing);
                let (power, carry) = match self.end.side {
                    Side::Left => (split.0, split.1),
                    Side::Right => (p.load, 0.),
                };
                pickup(self.end.side, t, dt, power);
                let work = power * self.load.kept();
                let report = power * (self.load.report / (self.load.price + self.load.report));
                station.bearing = b;
                station.ledger.collect(r.account, dt);
                station.peak = station.peak.max(r.error);
                station
                    .shaft
                    .receive(self.load, t, dt, work, report, p.report);
                out.append(
                    Segment {
                        stop,
                        field: r.road,
                        load: carry,
                        report,
                    },
                    first,
                );
                first = false;
                at = stop;
            }
        }
        Ok(out)
    }
}
