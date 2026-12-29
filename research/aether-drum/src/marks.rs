//! A laboratory collects the energy delivered at each position. A separate
//! reader receives two positions only. Neither is used in a pressure law.
use crate::{field::Grid, Result, Sum};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub begin: usize,
    pub end: usize,
    pub centre: f64,
    pub work: f64,
    pub width: f64,
}

/// A position in the observed strip. Time is a sample index in the lab.
/// A mark is closed on the first dark sample of the work port.
#[derive(Clone, Debug, Default)]
pub struct Recorder {
    begin: Option<usize>,
    work: Sum,
    moment: Sum,
    square: Sum,
    pub marks: Vec<Mark>,
}
impl Recorder {
    pub fn observe(&mut self, grid: Grid, tick: usize, transfer: &[f64]) {
        assert_eq!(grid.len_x(), transfer.len());
        let mut lit = false;
        for (i, &w) in transfer.iter().enumerate() {
            if w > 0. {
                lit = true;
                self.begin.get_or_insert(tick);
                let x = grid.x(i);
                self.work.add(w);
                self.moment.add(w * x);
                self.square.add(w * x * x);
            }
        }
        if !lit {
            if let Some(begin) = self.begin.take() {
                let w = self.work.get();
                let centre = self.moment.get() / w;
                self.marks.push(Mark {
                    begin,
                    end: tick,
                    work: w * grid.h(),
                    centre,
                    width: (self.square.get() / w - centre * centre).max(0.).sqrt(),
                });
                self.work = Sum::default();
                self.moment = Sum::default();
                self.square = Sum::default();
            }
        }
    }
    pub fn open(&self) -> bool {
        self.begin.is_some()
    }
}

/// Assumes an initially quiet instrument, two equal isolated illuminations
/// and the two uncut acoustic paths. No check can infer these conditions
/// from the two numbers alone.
pub fn infer(a: f64, b: f64) -> Result<(f64, f64)> {
    if a.abs() <= 1. && b.abs() <= 1. {
        Ok((a - b, 0.5 * (a + b)))
    } else {
        Err("positions must be inside the two-unit strip")
    }
}
