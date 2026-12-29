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
    // Keep the exterior spatial distribution until the work port closes.
    profile: Vec<Sum>,
    pub marks: Vec<Mark>,
}
impl Recorder {
    pub fn observe(&mut self, grid: Grid, tick: usize, transfer: &[f64]) {
        assert_eq!(grid.len_x(), transfer.len());
        let mut lit = false;
        for (i, &w) in transfer.iter().enumerate() {
            if w > 0. {
                lit = true;
                if self.begin.is_none() {
                    self.begin = Some(tick);
                    self.profile.resize(transfer.len(), Sum::default());
                }
                self.work.add(w);
                self.profile[i].add(w);
            }
        }
        if !lit {
            if let Some(begin) = self.begin.take() {
                let w = self.work.get();
                // Anchor to the middle of the occupied support. In
                // particular a one-site mark has exactly zero width.
                let cells = || {
                    self.profile
                        .iter()
                        .enumerate()
                        .filter(|(_, q)| q.get() > 0.)
                        .map(|(i, q)| (grid.x(i), q.get()))
                };
                let anchor = 0.5 * (cells().next().unwrap().0 + cells().next_back().unwrap().0);
                let mut moment = Sum::default();
                for (x, q) in cells() {
                    moment.add(q * (x - anchor));
                }
                let centre = anchor + moment.get() / w;
                let mut spread = Sum::default();
                for (x, q) in cells() {
                    spread.add(q * (x - centre).powi(2));
                }
                self.marks.push(Mark {
                    begin,
                    end: tick,
                    work: w * grid.h(),
                    centre,
                    width: (spread.get() / w).sqrt(),
                });
                self.work = Sum::default();
                self.profile.clear();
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
