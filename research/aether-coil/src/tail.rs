//! A sufficient test on a given *binary* state considered as real data.
//! Decisions use integer enclosures. Only the descriptive energy columns
//! use floating arithmetic. See docs/coil/TAIL.md.
use std::collections::BTreeSet;

const SCALE: i128 = 1 << 96;
const Y: i128 = SCALE / 8;
#[derive(Clone, Copy, Debug, Default)]
struct Interval {
    lo: i128,
    hi: i128,
}
impl Interval {
    fn exact(x: f64) -> Self {
        // Multiplication by a positive power of two is exact here.
        assert!(x.abs() <= 2.);
        let z = x * (SCALE as f64);
        Self {
            lo: z.floor() as i128,
            hi: z.ceil() as i128,
        }
    }
    fn minus(self, other: Self) -> Self {
        Self {
            lo: self.lo - other.hi,
            hi: self.hi - other.lo,
        }
    }
    fn plus(self, other: Self) -> Self {
        Self {
            lo: self.lo + other.lo,
            hi: self.hi + other.hi,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Certificate {
    pub lit: usize,
    pub ticks: usize,
    pub conflicts: usize,
    pub ambiguous: usize,
    pub spare_upper: i128,
    pub spare_lower: i128,
    pub min_excess: i128,
    pub future_work: f64,
    pub active: Vec<(usize, usize, i128, i128)>,
}

impl Certificate {
    pub fn quiet(&self) -> bool {
        self.lit == 0 && self.ambiguous == 0 && self.spare_lower >= 0 && self.spare_upper >= 0
    }
    pub fn infinite(&self) -> bool {
        self.lit > 0
            && self.conflicts == 0
            && self.ambiguous == 0
            && self.spare_upper >= 0
            && self.spare_lower >= 0
            && self.min_excess > 0
    }
    pub fn units(q: i128) -> f64 {
        q as f64 / SCALE as f64
    }
}

/// Each input row contains the front R,L followed by the back R,L.
/// The caller establishes darkness. The load spans 7n..9n, with
/// threshold 1/8 and drag 4 for the infinite tail. A quiet orbit is independent of drag. The period is exactly 16n kicks.
pub fn certify(n: usize, cells: &[[f64; 4]]) -> Certificate {
    assert!((8..=1536).contains(&n) && n % 8 == 0 && cells.len() == 16 * n);
    let mut r = Vec::new();
    let mut l = Vec::new();
    for &[a, b, c, d] in cells {
        r.push(Interval::exact(a).minus(Interval::exact(c)));
        l.push(Interval::exact(b).minus(Interval::exact(d)));
    }
    let mut seen_r = vec![0_i128; 16 * n];
    let mut seen_l = seen_r.clone();
    let mut active_ticks = BTreeSet::new();
    let mut z = Certificate {
        spare_upper: 16 * SCALE,
        spare_lower: 16 * SCALE,
        min_excess: 16 * SCALE,
        ..Certificate::default()
    };
    // Follow the free characteristics. Positive yielding is permitted
    // at isolated crossings. No other crossing may borrow either ray
    // for a second positive transfer during the circuit.
    for j in 0..16 * n {
        for i in 7 * n..9 * n {
            let a = (i + 16 * n - j) % (16 * n);
            let b = (i + j) % (16 * n);
            let v = r[a].plus(l[b]);
            if v.lo > Y {
                z.lit += 1;
                active_ticks.insert(j);
                let extra = v.hi - Y;
                if seen_r[a] > 0 || seen_l[b] > 0 {
                    z.conflicts += 1
                }
                seen_r[a] = seen_r[a].max(extra);
                seen_l[b] = seen_l[b].max(extra);
                z.min_excess = z.min_excess.min(v.lo - Y);
                z.active.push((j, i, v.lo - Y, extra));
                let delta = Certificate::units(v.lo - Y);
                z.future_work += delta * (0.0625 + 0.25 * delta) / n as f64;
            } else {
                if v.hi > Y || v.lo < -Y {
                    z.ambiguous += 1;
                }
                z.spare_upper = z.spare_upper.min(Y - v.hi);
            }
        }
    }
    z.ticks = active_ticks.len();
    // Each isolated characteristic can lose at most half its excess
    // over all future circuits. Round the bound outwards in scaled units.
    for j in 0..16 * n {
        for i in 7 * n..9 * n {
            let a = (i + 16 * n - j) % (16 * n);
            let b = (i + j) % (16 * n);
            let v = r[a].plus(l[b]);
            if v.lo <= Y {
                z.spare_lower = z
                    .spare_lower
                    .min(v.lo + Y - (seen_r[a] + seen_l[b] + 1) / 2);
            }
        }
    }
    z
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_positive_conclusion_from_an_empty_or_shared_excursion() {
        let mut rows = vec![[0.; 4]; 128];
        assert!(!certify(8, &rows).infinite());
        rows[64][0] = 0.25;
        let z = certify(8, &rows);
        assert!(z.conflicts > 0 && !z.infinite());
        rows[64][0] = 0.09375;
        rows[64][1] = 0.0625;
        let z = certify(8, &rows);
        assert_eq!(z.lit, 1);
        assert!(z.infinite());
        rows[65][0] = -0.25;
        assert!(!certify(8, &rows).infinite());
    }
}
