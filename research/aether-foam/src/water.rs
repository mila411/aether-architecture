use super::*;
use aether_shoal::Medium;

/// Nearest to farthest outgoing characteristic. At stride two, the third
/// value is needed for the averaging stencil on the other side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub left: [f64; 3],
    pub right: [f64; 3],
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Incoming {
    pub west: Option<[f64; 3]>,
    pub east: Option<[f64; 3]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Water {
    pub field: Vec<Motion>,
    pub material: Material,
    pub edge: Boundary,
}

impl Water {
    pub fn new(n: usize, material: Material, edge: Boundary) -> Self {
        assert!(n >= 3);
        material.validate();
        Self {
            material,
            field: vec![Motion::default(); n],
            edge,
        }
    }
    pub fn energy(&self) -> f64 {
        self.field.iter().map(|m| m.energy()).sum()
    }

    pub fn interact(
        &mut self,
        mut source: impl FnMut(usize) -> (Beam, bool),
        mut tap: impl FnMut(usize, Event),
    ) -> Ledger {
        let mut l = Ledger::default();
        for (i, m) in self.field.iter_mut().enumerate() {
            let (x, load) = source(i);
            let event = self.material.encounter(m, x, load);
            l.record(x, event);
            tap(i, event);
        }
        l
    }
    pub fn edges(&self) -> Edges {
        let n = self.field.len();
        Edges {
            left: std::array::from_fn(|i| self.field[i].left),
            right: std::array::from_fn(|i| self.field[n - 1 - i].right),
        }
    }
    pub fn border(&self) -> Incoming {
        match self.edge {
            Boundary::Open => Incoming::default(),
            Boundary::Ring => {
                let out = self.edges();
                Incoming {
                    west: Some(out.right),
                    east: Some(out.left),
                }
            }
        }
    }
    /// Shift the two components in opposite directions. Outside an
    /// absorbing end the post-streaming ghost is zero on BOTH components.
    pub fn advance(&mut self, b: Incoming) -> Ledger {
        let mut l = Ledger::default();
        let old = &self.field;
        let n = old.len() as isize;
        let jump = self.material.stride as isize;
        let d = self.material.spread;
        let mixer = Medium {
            spread: d,
            ..Medium::default()
        };
        let shifted = |i: isize| {
            if (i < 0 && b.west.is_none()) || (i >= n && b.east.is_none()) {
                return Motion::default();
            }
            let from = i - jump;
            let to = i + jump;
            Motion {
                right: if from < 0 {
                    b.west.map_or(0., |v| v[(-1 - from) as usize])
                } else {
                    old[from as usize].right
                },
                left: if to >= n {
                    b.east.map_or(0., |v| v[(to - n) as usize])
                } else {
                    old[to as usize].left
                },
            }
        };
        let tail = self.edges();
        for (outside, values, end) in [(b.west, tail.left, 0), (b.east, tail.right, n - 1)] {
            if outside.is_none() {
                l.escape += values[..self.material.stride]
                    .iter()
                    .map(|v| 2. * v * v)
                    .sum::<f64>()
                    + d * shifted(end).energy();
            }
        }
        let mut x = shifted(-1);
        let mut y = shifted(0);
        let mut next = Vec::with_capacity(old.len());
        for i in 0..n {
            let z = shifted(i + 1);
            next.push(mixer.smooth(x, y, z));
            l.heat += mixer.dissipation(x, y, z);
            x = y;
            y = z;
        }
        self.field = next;
        l
    }
    pub fn step(
        &mut self,
        source: impl FnMut(usize) -> (Beam, bool),
        tap: impl FnMut(usize, Event),
    ) -> Ledger {
        let mut l = self.interact(source, tap);
        l.add(self.advance(self.border()));
        l
    }
}
