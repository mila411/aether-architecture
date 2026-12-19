//! Independent time integrations in adjacent strips. An interaction
//! across a cut has its own clock shared only by its two participants.
//! Neither a global event queue nor a barrier is used by the workers.
use crate::{measure::Reading, motion, Result, Sea, Vector};

#[cfg(unix)]
mod peers;
#[cfg(unix)]
pub use peers::{distributed, worker, Team};

/// A passive readout chosen for each strip. A pair consists of one
/// isolated core in each half of the strip, west then east.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aperture {
    Closed = 0,
    Single = 1,
    Pair = 2,
}

/// Integration parameters for a finite laboratory interval. They never
/// enter a snapshot. A fresh interval may use a different partition.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub strips: usize,
    pub span: f64,
    pub max_step: f64,
    pub seed: u64,
    /// Use distinct, changing spacings for each bulk and boundary.
    pub variable: bool,
    /// Advance local potential and losses continuously between
    /// impulses. If false, use the bulk midpoint quadrature instead.
    pub flight: bool,
    pub aperture: Aperture,
    /// Inject delivery delays into one worker, for the transport control.
    pub delay: bool,
}

impl Plan {
    pub fn new(strips: usize, span: f64, max_step: f64) -> Self {
        Self {
            strips,
            span,
            max_step,
            seed: 211,
            variable: true,
            flight: true,
            aperture: Aperture::Closed,
            delay: false,
        }
    }
    fn check(self, w: &Sea) -> Result {
        motion::check_step(w.law, w.h, self.max_step)?;
        if !(2..=8).contains(&self.strips)
            || w.ny / self.strips < 3
            || !(self.span >= self.max_step && self.span / self.max_step <= 100_000.)
            || (self.flight
                && self.max_step * (w.law.drag + w.law.axial_loss.max(w.law.optical_loss)) > 1.)
            || w.cells.len() > 1_048_576
        {
            return Err("invalid time interval or spatial division");
        }
        Ok(())
    }
    fn rows(self, id: usize, n: usize) -> std::ops::Range<usize> {
        let cut = |i| i * n / self.strips;
        cut(id)..cut(id + 1)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Log {
    pub bulk: usize,
    pub faces: usize,
    /// Maximum difference of actual completed bulk counts at a rendezvous.
    pub gap: usize,
    pub short: f64,
    pub long: f64,
    pub heat: f64,
    /// A core split, vanished after birth or touched a cut. The
    /// recorder cannot infer identity across this gap; dynamics continue.
    pub lost: bool,
    /// One observation per active sample for Single, alternating
    /// west/east for Pair. Empty before nucleation and on loss.
    pub readings: Vec<Reading>,
}

impl Log {
    fn observe(&mut self, w: &Sea, mode: Aperture) {
        if self.lost || mode == Aperture::Closed {
            return;
        }
        let cut = 0.5 / w.law.depth;
        let on_cut = w.cells[..w.nx]
            .iter()
            .chain(&w.cells[w.cells.len() - w.nx..])
            .any(|c| c.hollow() > cut);
        // Do not guess identity across a partition, merger or a gap.
        if !on_cut {
            let mut parts = w.patches();
            match (mode, parts.as_mut_slice()) {
                (_, []) if self.readings.is_empty() => return,
                (Aperture::Single, [p]) => {
                    self.readings.push(p.reading);
                    return;
                }
                (Aperture::Pair, [a, b]) => {
                    if a.centre[0] > b.centre[0] {
                        std::mem::swap(a, b);
                    }
                    let split = w
                        .cells
                        .chunks_exact(w.nx)
                        .any(|row| row[0].hollow() > cut || row[w.nx / 2].hollow() > cut);
                    if !split && a.centre[0] < 0. && b.centre[0] > 0. {
                        self.readings.extend([a.reading, b.reading]);
                        return;
                    }
                }
                _ => {}
            }
        }
        self.lost = true;
        self.readings.clear();
    }
}

#[derive(Debug)]
pub struct Outcome {
    pub sea: Sea,
    pub logs: Vec<Log>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Event {
    time: f64,
    end: f64,
    dt: f64,
    key: usize,
    number: usize,
}

impl Event {
    fn order(&self, b: &Self) -> std::cmp::Ordering {
        self.time.total_cmp(&b.time).then(self.key.cmp(&b.key))
    }
}

// Endpoint-local quadrature. A stream's future spacing depends only on
// its key, seed and own interval number. No common tick or step count.
#[derive(Clone, Copy)]
struct Stream {
    key: usize,
    start: f64,
    number: usize,
}

impl Stream {
    fn new(key: usize) -> Self {
        Self {
            key,
            start: 0.,
            number: 0,
        }
    }
    fn interval(self, p: Plan) -> f64 {
        let mut u = p.seed
            ^ (self.key as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15)
            ^ (self.number as u64 + 1).wrapping_mul(0xbf58476d1ce4e5b9);
        u = (u ^ (u >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        u = (u ^ (u >> 27)).wrapping_mul(0x94d049bb133111eb);
        let noise = ((u ^ (u >> 31)) >> 11) as f64 / (1u64 << 53) as f64;
        let rate = if self.key >= p.strips {
            0.93
        } else {
            [1., 0.57, 0.77][self.key % 3]
        };
        p.max_step * rate * (0.65 + 0.35 * noise)
    }
    fn next(self, p: Plan) -> Option<Event> {
        if self.start >= p.span {
            return None;
        }
        // Repeated addition of a non-binary fixed step can leave a
        // fictitious final impulse (e.g. 10 times 0.1). Compute the
        // regular control's endpoints from its own interval number.
        let next = if p.variable {
            self.start + self.interval(p)
        } else {
            (self.number + 1) as f64 * p.max_step
        };
        let end = if p.span - next <= 4. * f64::EPSILON * p.span {
            p.span
        } else {
            next
        };
        let dt = end - self.start;
        Some(Event {
            time: self.start + 0.5 * dt,
            end,
            dt,
            key: self.key,
            number: self.number,
        })
    }
    fn commit(&mut self, e: Event) {
        self.start = e.end;
        self.number += 1;
    }
}

// The earlier strip in the positive Y direction owns the shared edge.
// Its natural jump travels with its orientation. Only the owner changes it.
#[derive(Clone, Copy)]
struct Face {
    n: Vector,
    natural: Vector,
}

struct Strip {
    id: usize,
    plan: Plan,
    local: Sea,
    last: Vec<f64>,
    streams: [Stream; 3],
    log: Log,
}

impl Strip {
    fn new(id: usize, plan: Plan, local: Sea) -> Self {
        let count = plan.strips;
        let left = count + (id + count - 1) % count;
        let right = count + id;
        Self {
            id,
            plan,
            last: vec![0.; local.ny],
            local,
            streams: [Stream::new(id), Stream::new(left), Stream::new(right)],
            log: Log::default(),
        }
    }
    fn next(&self) -> Option<Event> {
        self.streams
            .iter()
            .filter_map(|s| s.next(self.plan))
            .min_by(Event::order)
    }
    fn drift(&mut self, row: usize, t: f64) {
        let nx = self.local.nx;
        let dt = t - self.last[row];
        debug_assert!(dt >= 0.);
        for c in &mut self.local.cells[row * nx..(row + 1) * nx] {
            if self.plan.flight {
                self.log.heat += c.flight(self.local.law, dt)
                    * self.local.h
                    * self.local.h
                    * self.local.law.density();
            } else {
                c.drift(dt);
            }
        }
        self.last[row] = t;
    }
    fn interior(&mut self, e: Event) -> Result {
        for j in 0..self.local.ny {
            self.drift(j, e.time);
        }
        let w = &mut self.local;
        self.log.heat += motion::impulse(
            &mut w.cells,
            w.nx,
            w.h,
            w.law,
            e.dt,
            if self.plan.flight {
                motion::Region::Bonds
            } else {
                motion::Region::Slab
            },
        ) * w.law.density()
            + w.relax(e.dt, false);
        w.validate()?;
        self.log.observe(w, self.plan.aperture);
        if self.log.bulk == 0 || self.log.short > e.dt {
            self.log.short = e.dt;
        }
        self.log.long = self.log.long.max(e.dt);
        self.log.bulk += 1;
        self.streams[0].commit(e);
        Ok(())
    }
    fn right(&self, e: Event) -> bool {
        e.key == self.plan.strips + self.id
    }
    fn face(&mut self, e: Event) -> Vec<Face> {
        let row = if self.right(e) { self.local.ny - 1 } else { 0 };
        self.drift(row, e.time);
        let nx = self.local.nx;
        (row * nx..(row + 1) * nx)
            .map(|i| Face {
                n: self.local.cells[i].n,
                natural: if self.right(e) && self.local.law.shear.is_some() {
                    self.local.rest[i][1]
                } else {
                    [0.; 5]
                },
            })
            .collect()
    }
    fn join(&mut self, e: Event, peer: &[Face], count: usize) -> Result {
        let right = self.right(e);
        let w = &mut self.local;
        let begin = if right { w.cells.len() - w.nx } else { 0 };
        let spring = w.law.springs().map(|s| s / (w.h * w.h));
        if peer.len() != w.nx {
            return Err("incomplete face");
        }
        let shear = w.law.shear.map(|s| s.event(w.h, e.dt));
        for (k, other) in peer.iter().enumerate() {
            let i = begin + k;
            let c = &mut w.cells[i];
            c.kick(motion::link(spring, c.n, other.n), e.dt);
            if let Some(s) = shear {
                if right {
                    let t = s.transfer(c.n, other.n, w.rest[i][1]);
                    w.rest[i][1] = t.natural;
                    self.log.heat += t.heat;
                    c.kick(t.impulse, 1.);
                } else {
                    let t = s.transfer(other.n, c.n, other.natural);
                    c.kick(t.impulse, -1.);
                }
            }
            c.validate()?;
        }
        self.log.faces += 1;
        self.log.gap = self.log.gap.max(self.log.bulk.abs_diff(count));
        self.streams[if right { 2 } else { 1 }].commit(e);
        Ok(())
    }
    fn finish(mut self) -> Result<(Sea, Log)> {
        for j in 0..self.local.ny {
            self.drift(j, self.plan.span);
        }
        self.local.validate()?;
        Ok((self.local, self.log))
    }
}

fn assemble(w: &Sea, parts: Vec<(Sea, Log)>) -> Result<Outcome> {
    let mut cells = Vec::with_capacity(w.cells.len());
    let mut rest = Vec::with_capacity(w.rest.len());
    let mut logs = Vec::with_capacity(parts.len());
    for (part, log) in parts {
        cells.extend(part.cells);
        rest.extend(part.rest);
        logs.push(log);
    }
    if cells.len() != w.cells.len() {
        return Err("missing slab");
    }
    let sea = Sea {
        nx: w.nx,
        ny: w.ny,
        law: w.law,
        h: w.h,
        cells,
        rest,
    };
    sea.validate()?;
    Ok(Outcome { sea, logs })
}

/// A deliberately centralized, sorted execution of the exact same
/// impulses for the numerical audit. Never used by the peer workers.
pub fn reference(w: &Sea, p: Plan) -> Result<Outcome> {
    p.check(w)?;
    let mut strips = (0..p.strips)
        .map(|i| {
            let rows = p.rows(i, w.ny);
            let local = Sea {
                nx: w.nx,
                ny: rows.len(),
                law: w.law,
                h: w.h,
                cells: w.cells[rows.start * w.nx..rows.end * w.nx].to_vec(),
                rest: if w.law.shear.is_some() {
                    w.rest[rows.start * w.nx..rows.end * w.nx].to_vec()
                } else {
                    Vec::new()
                },
            };
            Strip::new(i, p, local)
        })
        .collect::<Vec<_>>();
    while let Some(e) = strips.iter().filter_map(Strip::next).min_by(Event::order) {
        if e.key < p.strips {
            strips[e.key].interior(e)?;
        } else {
            let i = e.key - p.strips;
            let j = (i + 1) % p.strips;
            if strips[i].next() != Some(e) || strips[j].next() != Some(e) {
                return Err("out of order face");
            }
            let (a, b) = (strips[i].face(e), strips[j].face(e));
            let (ci, cj) = (strips[i].log.bulk, strips[j].log.bulk);
            strips[i].join(e, &b, cj)?;
            strips[j].join(e, &a, ci)?;
        }
    }
    assemble(
        w,
        strips
            .into_iter()
            .map(Strip::finish)
            .collect::<Result<Vec<_>>>()?,
    )
}
