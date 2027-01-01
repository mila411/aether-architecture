//! Replay an intermediate condition from a prepared past. The observer
//! can account for work. The free line never consults the observer.
use crate::{
    lab::{advance, Balance, READ},
    probe::{gap, margin},
    shuttle::{stock, Trial, WINDOW},
    Line, Motion, Relief,
};
pub const N: usize = 12;
pub type Cord = Line<N>;

/// Confirmation intervals, in integration steps from the start.
#[derive(Clone, Copy, Debug)]
pub struct Windows {
    pub rate: usize,
    pub zero: usize,
    pub old: usize,
    pub new: usize,
    pub begin: usize,
    pub end: usize,
    pub sign: i8,
    pub next: i8,
}
impl Windows {
    pub fn of(r: Trial, j: usize, rate: usize) -> Self {
        assert!(r.paid && j < 2 && rate.is_multiple_of(READ));
        let sub = rate / READ;
        let zero = WINDOW * sub;
        let begin = zero - r.past.date.unwrap() * sub;
        let end = zero + r.future.date.unwrap() * sub;
        assert!(begin + rate <= zero && end >= zero + rate);
        Self {
            rate,
            zero,
            old: r.past.site.unwrap(),
            new: r.future.site.unwrap(),
            begin,
            end,
            sign: r.past.sides[j],
            next: r.future.sides[j],
        }
    }
    pub fn source(self) -> usize {
        self.begin + self.rate
    }
    pub fn target(self) -> usize {
        self.end - self.rate
    }
}

pub fn prior(m: &Motion, mut w: Cord, ticks: usize) -> Cord {
    w.reverse();
    advance(m, &mut w, ticks);
    w.reverse();
    w
}

#[derive(Clone, Copy, Debug)]
pub struct Replay {
    pub start: Cord,
    pub at_zero: Cord,
    pub final_state: Cord,
    pub developed: bool,
    pub old_min: f64,
    pub new_min: f64,
    pub bound: f64,
    pub absent: bool,
    pub loose: Option<usize>,
    pub lost: Option<usize>,
    pub gain: f64,
    pub left: f64,
    pub right: f64,
    pub error: f64,
    pub closure: f64,
}
impl Replay {
    pub fn passed(&self) -> bool {
        self.developed
            && self.old_min > 0.
            && self.new_min > 0.
            && self.absent
            && self.bound > 0.
            && self.gain >= 0.5
    }
}

/// No intervention, even at zero. Inspect both fixed holding intervals
/// at every integration endpoint, and the gap throughout every drift.
pub fn replay(m: &Motion, start: Cord, t: Windows, mut visit: impl FnMut(usize, &Cord)) -> Replay {
    let mut w = start;
    let mut z = Replay {
        start,
        at_zero: start,
        final_state: start,
        developed: false,
        old_min: f64::INFINITY,
        new_min: f64::INFINITY,
        bound: f64::INFINITY,
        absent: false,
        loose: None,
        lost: None,
        gain: 0.,
        left: 0.,
        right: 0.,
        error: 0.,
        closure: 0.,
    };
    let mut balance = Balance::new(&start);
    let mut current = start;
    for k in 0..=2 * t.zero {
        if k > 0 {
            if (t.zero - t.rate / 4 + 1..=t.zero + t.rate / 4).contains(&k) {
                z.bound = z.bound.min(gap(m, &mut w, 1));
            } else {
                m.step(&mut w)
            }
            if (t.zero + 1..=t.end).contains(&k) {
                let q = m.measure(&mut current, None);
                z.left += q.left[(t.new + N - 1) % N];
                z.right += q.right[(t.new + 1) % N];
                assert_eq!(w, current);
            }
        }
        visit(k, &w);
        balance.check(&w, 0.);
        if k < t.begin {
            z.developed |= w.bend(t.old).shape().is_none();
        }
        if (t.begin..=t.source()).contains(&k) {
            z.old_min = z.old_min.min(margin(&w, t.old, t.sign));
        }
        if (t.source()..=t.zero).contains(&k) {
            let a = w.bend(t.old).shape();
            if a.is_none() {
                z.lost.get_or_insert(k - t.source());
            }
            if a.is_none_or(|s| s.side != t.sign) {
                z.loose.get_or_insert(k - t.source());
            }
        }
        if k == t.zero {
            z.at_zero = w;
            current = w;
        }
        if (t.target()..=t.end).contains(&k) {
            z.new_min = z.new_min.min(margin(&w, t.new, t.next));
        }
        if k == t.end {
            z.gain = stock(&w, t.new) - stock(&z.at_zero, t.new);
            z.absent = w.bend(t.old).shape().is_none();
        }
    }
    z.final_state = w;
    z.error = balance.worst;
    z.closure = balance.violation;
    z
}

/// External test. The exchange preserves total energy and momentum.
/// Recording an unchanged window with the opposite side is a stringent
/// check that the signal really passes through the two velocities.
pub fn exchange(m: &Motion, mut w: Cord, t: Windows) -> (f64, f64) {
    let h = w.energy();
    let [a, b, ..] = &mut w.0;
    std::mem::swap(&mut a.b, &mut b.b);
    let cost = w.energy() - h;
    let mut low = f64::INFINITY;
    for k in t.zero..=t.end {
        if k > t.zero {
            m.step(&mut w)
        }
        if k >= t.target() {
            low = low.min(margin(&w, t.new, -t.next));
        }
    }
    (low, cost)
}

#[derive(Debug, Clone, Copy)]
pub struct Removal {
    pub loose: Option<usize>,
    pub lost: Option<usize>,
    pub cost: f64,
    pub err: f64,
    pub new_min: f64,
}
/// A separate fork removes axial feedback for the first quarter unit
/// after the earlier record is confirmed in the forward direction.
pub fn remove(m: &Motion, mut w: Cord, t: Windows) -> Removal {
    let mut b = Balance::new(&w);
    let mut r = Removal {
        loose: None,
        lost: None,
        cost: 0.,
        err: 0.,
        new_min: f64::INFINITY,
    };
    for k in t.source()..=t.end {
        let u = k - t.source();
        if u > 0 {
            if u <= t.rate / 4 {
                r.cost += m
                    .measure(
                        &mut w,
                        Some(Relief {
                            at: t.old,
                            fraction: 1.,
                        }),
                    )
                    .labour;
            } else {
                m.step(&mut w)
            }
        }
        b.check(&w, r.cost);
        if k <= t.zero {
            let a = w.bend(t.old).shape();
            if a.is_none() {
                r.lost.get_or_insert(u);
            }
            if a.is_none_or(|s| s.side != t.sign) {
                r.loose.get_or_insert(u);
            }
        }
        if k >= t.target() {
            r.new_min = r.new_min.min(margin(&w, t.new, t.next));
        }
    }
    r.err = b.worst;
    r
}
