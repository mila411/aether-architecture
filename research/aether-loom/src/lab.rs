//! The laboratory. Only preparations and measurements know about dates,
//! sides of a saddle or the number of places on a line.
use crate::{Line, Motion};
pub const N: usize = 16;
pub type Ring = Line<N>;
pub const RATE: usize = 64;
pub const READ: usize = 16;
pub const END: usize = 64 * READ;
pub const SPEED: f64 = 0.25;

pub fn advance<const L: usize>(m: &Motion, x: &mut Line<L>, substeps: usize) {
    for _ in 0..substeps {
        m.step(x)
    }
}
pub fn distance<const L: usize>(a: usize, b: usize) -> usize {
    let k = a.abs_diff(b);
    k.min(L - k)
}
pub fn date(t: Option<usize>) -> i64 {
    t.map_or(-1, |v| v as i64)
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Spot {
    pub two: bool,
    pub side: i8,
    pub since: usize,
    pub at: usize,
    pub run: usize,
    pub born: bool,
    pub fresh: bool,
    pub reserve: f64,
}
impl Spot {
    pub fn read(&mut self, t: usize, shape: Option<crate::bend::Shape>) {
        let live = shape.is_some();
        self.born = t > 0 && live && !self.two;
        if self.born {
            self.at = t;
            self.fresh = true;
        }
        if !live {
            self.fresh = false;
        }
        self.two = live;
        let c = shape.map_or(0, |v| v.side);
        self.reserve = shape.map_or(0., |v| v.reserve);
        if c == 0 {
            self.run = 0;
        } else if c == self.side {
            self.run += 1;
        } else {
            self.since = t;
            self.run = 1;
        }
        self.side = c;
    }
    pub fn keeps(&self, span: usize) -> bool {
        self.fresh && self.run > span
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Screen<const L: usize> {
    pub spot: [Spot; L],
    pub count: usize,
    pub held: usize,
    pub lower: f64,
}
impl<const L: usize> Default for Screen<L> {
    fn default() -> Self {
        Self {
            spot: [Spot::default(); L],
            count: 0,
            held: 0,
            lower: 0.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct First {
    pub t: usize,
    pub i: usize,
    pub side: i8,
    pub depth: f64,
    pub at: usize,
    pub ties: usize,
}
impl<const L: usize> Screen<L> {
    pub fn read(&mut self, t: usize, w: &Line<L>) {
        self.count = 0;
        self.held = 0;
        self.lower = f64::INFINITY;
        for (i, v) in self.spot.iter_mut().enumerate() {
            let b = w.bend(i);
            self.lower = self.lower.min(b.a);
            v.read(t, b.shape());
            self.count += usize::from(v.two);
            self.held += usize::from(v.side != 0);
        }
    }
    /// If simultaneous, retain only the date and multiplicity.
    pub fn arrival(&self, t: usize, span: usize) -> Option<First> {
        let mut f = First::default();
        for (i, v) in self.spot.iter().enumerate() {
            if v.fresh && v.run == span + 1 {
                f = First {
                    t,
                    i,
                    side: v.side,
                    depth: v.reserve,
                    at: v.at,
                    ties: f.ties + 1,
                };
            }
        }
        match f.ties {
            0 => None,
            1 => Some(f),
            k => Some(First {
                t,
                ties: k,
                ..First::default()
            }),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Balance {
    pub start: f64,
    pub worst: f64,
    pub violation: f64,
    invariant: [f64; 4],
}
impl Balance {
    pub fn new<const L: usize>(w: &Line<L>) -> Self {
        Self {
            start: w.energy(),
            worst: 0.,
            violation: 0.,
            invariant: w.sums(),
        }
    }
    pub fn check<const L: usize>(&mut self, w: &Line<L>, labour: f64) {
        let err = (w.energy() - self.start - labour).abs();
        assert!(err < 5e-6 * (1. + self.start), "energy drift {err:e}");
        self.worst = self.worst.max(err);
        for (a, b) in self.invariant.into_iter().zip(w.sums()) {
            let v = (a - b).abs();
            assert!(v < 1e-9);
            self.violation = self.violation.max(v);
        }
    }
}
#[derive(Default, Debug)]
pub struct Survey {
    pub initial: usize,
    pub occupied: usize,
    pub births: usize,
    pub frames: usize,
    pub empty: usize,
    pub touches: usize,
    pub newest: usize,
    pub max_span: usize,
    pub runs: [usize; 5],
    pub first: Option<First>,
    pub loss: Option<usize>,
    pub gone: Option<usize>,
    pub max_e: f64,
    pub violation: f64,
    pub available: bool,
    pub last: usize,
    pub last_held: usize,
}

pub fn survey<const L: usize>(mut w: Line<L>, speed: f64, rate: usize, end: usize) -> Survey {
    assert!(rate.is_multiple_of(READ));
    let m = Motion::new(speed, rate).unwrap();
    let mut board = Screen::default();
    let mut survey = Survey::default();
    let mut bal = Balance::new(&w);
    for t in 0..=end {
        if t > 0 {
            advance(&m, &mut w, rate / READ)
        }
        board.read(t, &w);
        bal.check(&w, 0.);
        if t == 0 {
            survey.initial = board.count;
            survey.occupied = board.held;
        }
        survey.frames += board.count;
        survey.empty += usize::from(board.count == 0);
        survey.touches += board.held;
        for v in &board.spot {
            survey.births += usize::from(v.born);
            if v.fresh && v.run > 0 {
                survey.newest += usize::from(v.run == 1);
                survey.max_span = survey.max_span.max(v.run - 1);
                for (h, k) in
                    survey
                        .runs
                        .iter_mut()
                        .zip([READ / 4, READ, 2 * READ, 4 * READ, 8 * READ])
                {
                    *h += usize::from(v.run == k + 1);
                }
            }
        }
        if let Some(f) = survey.first {
            if f.ties == 1 {
                let v = &board.spot[f.i];
                if v.side != f.side {
                    survey.loss.get_or_insert(t);
                }
                if !v.two {
                    survey.gone.get_or_insert(t);
                }
            }
        } else if let Some(f) = board.arrival(t, READ) {
            survey.available = f.ties == 1 && w.partner(f.i).is_some();
            survey.first = Some(f);
        }
    }
    survey.last = board.count;
    survey.last_held = board.held;
    survey.max_e = bal.worst;
    survey.violation = bal.violation;
    survey
}
