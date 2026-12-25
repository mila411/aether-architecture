//! One local encounter at a time. A site brings together two unit
//! components, one from each neighbour, and one double component from
//! across the four-site ring. The centre itself contributes nothing.
//! The three motions leave with the same signed sum and excitation.
use crate::shell::{Frame, WEIGHTS};
use std::collections::BTreeMap;

/// Pick a single component in a cell with total q. Count the choices
/// for all other components by multiplying their two-term polynomials.
fn choices(q: usize, fast: bool) -> [u32; 2] {
    let size = if fast { 2 } else { 1 };
    let mut w = [0; 9];
    w[0] = 1;
    for cost in if fast {
        [1, 1, 1, 1, 2]
    } else {
        [1, 1, 1, 2, 2]
    } {
        for i in (cost..=8).rev() {
            w[i] += w[i - cost]
        }
    }
    let plus = if q >= size { w[q - size] } else { 0 };
    assert_eq!(w[q] + plus, WEIGHTS[q]);
    [w[q], plus]
}
fn packet(bits: u8) -> [u8; 3] {
    [bits & 1, (bits >> 1) & 1, (bits >> 2) & 1]
}

pub struct Encounters {
    one: [[u32; 2]; 9],
    two: [[u32; 2]; 9],
    bins: [Vec<[u8; 3]>; 5],
}
impl Default for Encounters {
    fn default() -> Self {
        let mut bins: [Vec<_>; 5] = std::array::from_fn(|_| vec![]);
        for bits in 0..8 {
            let [a, b, c] = packet(bits);
            bins[(a + b + 2 * c) as usize].push([a, b, c]);
        }
        Self {
            one: std::array::from_fn(|q| choices(q, false)),
            two: std::array::from_fn(|q| choices(q, true)),
            bins,
        }
    }
}
impl Encounters {
    /// One specified centre. The row sums to 2 times the state's
    /// multiplicity. Counting the idle centre cancels out of the law.
    pub fn at(&self, s: Frame, center: usize) -> Result<BTreeMap<Frame, u32>, &'static str> {
        if center >= 4 {
            return Err("use one of the four encounter sites");
        }
        let x = (center + 3) % 4;
        let y = (center + 1) % 4;
        let z = (center + 2) % 4;
        let q = s.light().map(|m| ((m + 8) / 2) as u8);
        let mut row = BTreeMap::new();
        for bits in 0..8 {
            let [a, b, c] = packet(bits);
            let mass = WEIGHTS[q[center] as usize]
                * self.one[q[x] as usize][a as usize]
                * self.one[q[y] as usize][b as usize]
                * self.two[q[z] as usize][c as usize];
            if mass == 0 {
                continue;
            }
            let outcomes = &self.bins[(a + b + 2 * c) as usize];
            for &[l, r, h] in outcomes {
                let mut v = q;
                v[x] = v[x] - a + l;
                v[y] = v[y] - b + r;
                v[z] = v[z] - 2 * c + 2 * h;
                *row.entry(Frame::new(v)?).or_insert(0) += mass * (2 / outcomes.len() as u32);
            }
        }
        assert_eq!(row.values().sum::<u32>(), 2 * s.weight());
        Ok(row)
    }
    /// Average the four possible next centres with equal weights. This
    /// is the embedded chain of equal independent exponential clocks.
    pub fn row(&self, s: Frame) -> BTreeMap<Frame, u32> {
        let mut v = BTreeMap::new();
        for i in 0..4 {
            for (t, n) in self.at(s, i).unwrap() {
                *v.entry(t).or_insert(0) += n
            }
        }
        assert_eq!(v.values().sum::<u32>(), 8 * s.weight());
        v
    }
}
