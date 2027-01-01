//! Blind laboratory pass. The only input is a moving line.
//! No experimental clock offset, expected sites or second copy enter.
use crate::{
    cross::GAP,
    flight::Cord,
    lab::{distance, Balance, First, Screen, RATE, READ},
    probe::gap,
    shuttle::{stock, WINDOW},
    Motion,
};
#[derive(Clone, Copy, Debug, Default)]
pub struct Reading {
    pub first: Option<First>,
    pub second: Option<First>,
    pub quiet: Option<usize>,
    pub lower: f64,
    pub absent: bool,
    pub gain: f64,
    pub error: f64,
}
impl Reading {
    pub fn result(&self) -> &'static str {
        let Some(a) = self.first else { return "none" };
        if a.ties != 1 {
            return "tie1";
        }
        let Some(b) = self.second else { return "one" };
        if b.ties != 1 {
            return "tie2";
        }
        if self.quiet.is_none() {
            return "no_gap";
        }
        if self.lower <= 0. {
            return "unresolved";
        }
        if distance::<12>(a.i, b.i) < 3 {
            return "overlap";
        }
        if !self.absent {
            return "returned";
        }
        if self.gain < 0.5 {
            return "work";
        }
        if a.side == b.side {
            "repeat"
        } else {
            "reverse"
        }
    }
}
pub fn compare(a: Reading, b: Reading) -> &'static str {
    let valid = |v: Reading| matches!(v.result(), "repeat" | "reverse");
    if !valid(a) || !valid(b) {
        return "failed";
    }
    let (i, j) = (a.first.unwrap(), b.first.unwrap());
    if i.i != j.i || a.second.unwrap().i != b.second.unwrap().i {
        return "locations";
    }
    if i.side == j.side {
        return "same_input";
    }
    if a.result() != b.result() {
        return "same_output";
    }
    a.result()
}
pub fn read(mut w: Cord, mut visit: impl FnMut(usize, &Cord, &Screen<12>, usize)) -> Reading {
    let m = Motion::new(1., RATE).unwrap();
    let mut screen = Screen::default();
    let mut bal = Balance::new(&w);
    let mut r = Reading::default();
    let mut streak = 0;
    let mut low = f64::INFINITY;
    let mut start = None;
    for t in 0..=2 * WINDOW {
        let mut drift = f64::INFINITY;
        if t > 0 {
            if streak > 0
                && streak <= GAP
                && r.first.is_some()
                && r.second.is_none()
                && r.quiet.is_none()
            {
                drift = gap(&m, &mut w, RATE / READ);
            } else {
                crate::lab::advance(&m, &mut w, RATE / READ)
            }
        }
        bal.check(&w, 0.);
        screen.read(t, &w);
        if screen.count == 0 {
            streak += 1;
            low = low.min(drift);
        } else {
            streak = 0;
            low = f64::INFINITY;
        }
        visit(t, &w, &screen, streak);
        if let Some(a) = r.first {
            if r.second.is_some() {
                continue;
            }
            if streak == GAP + 1 && r.quiet.is_none() {
                assert!(low.is_finite());
                r.quiet = Some(t);
                r.lower = low;
                start = Some(w);
            }
            if let Some(b) = screen.arrival(t, READ) {
                r.second = Some(b);
                if a.ties == 1 && b.ties == 1 {
                    r.absent = !screen.spot[a.i].two;
                    if let Some(q) = &start {
                        r.gain = stock(&w, b.i) - stock(q, b.i);
                    }
                }
            }
        } else {
            r.first = screen.arrival(t, READ);
        }
    }
    r.error = bal.worst;
    r
}
