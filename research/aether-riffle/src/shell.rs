//! Rebuild every signed component at every collision. All that arrives
//! in the next cell is q = (signed sum + 8)/2. Every cell always carries
//! six units of excitation. No species census moves across the cut.
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

pub const DARK: Frame = Frame([4; 4]);
pub const A: Frame = Frame([8, 0, 8, 0]);

/// Only q survives. The six components have magnitudes 1,1,1,1,2,2.
/// A plus in a slow outlet costs one unit of q, a fast plus costs two.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Ord, PartialOrd)]
pub struct Frame([u8; 4]);

impl Frame {
    pub fn new(v: [u8; 4]) -> Result<Self, &'static str> {
        if v.iter().all(|&q| q <= 8) && v.iter().sum::<u8>() == 16 {
            Ok(Self(v))
        } else {
            Err("use four digits in 0..8 summing to 16")
        }
    }
    pub fn light(self) -> [i8; 4] {
        self.0.map(|q| 2 * q as i8 - 8)
    }
    pub fn inverted(self) -> Self {
        Self(self.0.map(|q| 8 - q))
    }
    /// Optical energy multiplied by twelve. Total energy times twelve
    /// is 288. The observer gets the signed sum, six times the mean.
    pub fn brightness(self) -> u16 {
        self.light()
            .into_iter()
            .map(|s| i16::from(s).pow(2) as u16)
            .sum()
    }
    /// Measurements only. Neither this test nor the bit enters a collision.
    pub fn lit(self) -> [bool; 4] {
        self.light().map(|s| lamp(s).unwrap())
    }
    pub fn sector(self) -> usize {
        usize::from(self.lit()[0] ^ self.lit()[2])
    }
    pub fn weight(self) -> u32 {
        self.0.iter().map(|&q| WEIGHTS[q as usize]).product()
    }
}

impl fmt::Display for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for q in self.0 {
            write!(f, "{q}")?
        }
        Ok(())
    }
}
impl FromStr for Frame {
    type Err = &'static str;
    fn from_str(v: &str) -> Result<Self, Self::Err> {
        if v.len() != 4 || !v.bytes().all(|b| (b'0'..=b'8').contains(&b)) {
            return Err("expected four digits 0..8");
        }
        Self::new(std::array::from_fn(|i| v.as_bytes()[i] - b'0'))
    }
}

/// One local read head, ignorant of the total and of every other site.
pub fn lamp(sum: i8) -> Result<bool, &'static str> {
    match sum.unsigned_abs() {
        0 | 4 | 8 => Ok(false),
        2 | 6 => Ok(true),
        _ => Err("use an even signed level between -8 and 8"),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layout {
    Flight,
    Pause,
}
pub const WEIGHTS: [u32; 9] = [1, 4, 8, 12, 14, 12, 8, 4, 1];
const COST: [u8; 6] = [1, 1, 1, 1, 2, 2];

impl Layout {
    fn offsets(self) -> [isize; 6] {
        match self {
            Self::Flight => [-1, -1, 1, 1, -2, 2],
            Self::Pause => [-1, 0, 0, 1, -2, 2],
        }
    }
    fn offers(self, i: usize, q: u8) -> Vec<[u8; 4]> {
        let mut out = vec![];
        for signs in 0..64 {
            let mut s = [0; 4];
            for (d, (dx, cost)) in self.offsets().into_iter().zip(COST).enumerate() {
                if signs & (1 << d) != 0 {
                    s[(i as isize + dx).rem_euclid(4) as usize] += cost;
                }
            }
            if s.iter().sum::<u8>() == q {
                out.push(s)
            }
        }
        assert_eq!(out.len(), WEIGHTS[q as usize] as usize);
        out
    }
    /// Resolve one admissible choice without retaining its ordinal.
    pub fn branch(self, s: Frame, mut choice: u32) -> Result<Frame, &'static str> {
        let mut v = [0; 4];
        for (i, q) in s.0.into_iter().enumerate() {
            let ways = self.offers(i, q);
            let index = choice as usize % ways.len();
            choice /= ways.len() as u32;
            for (total, amount) in v.iter_mut().zip(ways[index]) {
                *total += amount
            }
        }
        if choice != 0 {
            return Err("inadmissible choice");
        }
        Frame::new(v)
    }
    /// Sum independent assignments. A partial sum is encoded as four
    /// base-nine digits. No digit can exceed eight even on the last leg.
    pub fn distribute(self, s: Frame) -> BTreeMap<Frame, u32> {
        let mut weights = vec![0u32; 9usize.pow(4)];
        let rows: [Vec<usize>; 4] = std::array::from_fn(|i| {
            self.offers(i, s.0[i])
                .into_iter()
                .map(|[a, b, c, d]| {
                    usize::from(a) + 9 * usize::from(b) + 81 * usize::from(c) + 729 * usize::from(d)
                })
                .collect()
        });
        for &a in &rows[0] {
            for &b in &rows[1] {
                for &c in &rows[2] {
                    for &d in &rows[3] {
                        weights[a + b + c + d] += 1
                    }
                }
            }
        }
        let mut out = BTreeMap::new();
        for (mut i, n) in weights.into_iter().enumerate() {
            if n == 0 {
                continue;
            }
            let k = Frame::new(std::array::from_fn(|_| {
                let q = i % 9;
                i /= 9;
                q as u8
            }))
            .unwrap();
            out.insert(k, n);
        }
        assert_eq!(out.values().sum::<u32>(), s.weight());
        out
    }

    /// Enumerate the entire balanced material for the four-site audit.
    pub fn graph(self) -> BTreeMap<Frame, BTreeMap<Frame, u32>> {
        let mut out = BTreeMap::new();
        for a in 0..9 {
            for b in 0..9 {
                for c in 0..9 {
                    if let Some(s) = 16u8
                        .checked_sub(a + b + c)
                        .and_then(|d| Frame::new([a, b, c, d]).ok())
                    {
                        out.insert(s, self.distribute(s));
                    }
                }
            }
        }
        out
    }

    /// Distribution of signed sums at one site one flight from darkness.
    /// Group all outlets from a common sender before convolution. Opposite
    /// fast outlets land together on four sites, separately on wider rings.
    pub fn point(self, n: usize) -> Result<(BTreeMap<i8, u32>, u32), &'static str> {
        if !(4..=20).contains(&n) {
            return Err("use four to twenty sites");
        }
        let mut law = BTreeMap::from([(0, 1)]);
        let mut total = 1;
        for i in 0..n {
            let to_zero = self
                .offsets()
                .map(|dx| (i as isize + dx).rem_euclid(n as isize) == 0);
            if !to_zero.contains(&true) {
                continue;
            }
            let mut next = BTreeMap::new();
            for mask in 0..64 {
                let mut sum = 0;
                let mut local = 0;
                for (j, c) in COST.into_iter().enumerate() {
                    let v = if mask & (1 << j) != 0 {
                        c as i8
                    } else {
                        -(c as i8)
                    };
                    sum += v;
                    if to_zero[j] {
                        local += v
                    }
                }
                if sum == 0 {
                    for (&m, &w) in &law {
                        *next.entry(m + local).or_insert(0) += w
                    }
                }
            }
            total *= 14;
            law = next;
        }
        Ok((law, total))
    }
}

/// Coefficients of (1 + z + ... + z^8)^n or of the corresponding
/// polynomial weighted by the number of local assignments. Entries give
/// total q and its even-site parity. This counts frames, not trajectories.
pub fn census(n: usize, weighted: bool) -> Result<[u128; 2], &'static str> {
    if !(4..=20).contains(&n) {
        return Err("use four to twenty sites");
    }
    let mut v = vec![[1u128, 0]];
    for i in 0..n {
        let mut next = vec![[0; 2]; v.len() + 8];
        for (total, r) in v.iter().enumerate() {
            for (q, &count) in WEIGHTS.iter().enumerate() {
                let units = if weighted { u128::from(count) } else { 1 };
                let flip = if i % 2 == 0 { q % 2 } else { 0 };
                for (j, &x) in r.iter().enumerate() {
                    next[total + q][j ^ flip] += units * x
                }
            }
        }
        v = next;
    }
    Ok(v[4 * n])
}

/// Count all assignments from one specified frame to another, keeping
/// partial arrival vectors only while they can still reach the target.
/// This is an independent, wider-ring audit of the four-site sum.
pub fn transfer(layout: Layout, from: &[u8], to: &[u8]) -> Result<(u128, u128), &'static str> {
    let n = from.len();
    if !(4..=20).contains(&n) || to.len() != n || from.iter().chain(to).any(|&v| v > 8) {
        return Err("need equal lengths in 4..20 and digits 0..8");
    }
    let mut partial = BTreeMap::from([([0u8; 20], 1u128)]);
    let mut room = [8; 20];
    let mut den = 1;
    for (i, &q) in from.iter().enumerate() {
        let dest = layout
            .offsets()
            .map(|dx| (i as isize + dx).rem_euclid(n as isize) as usize);
        let mut packets = vec![];
        for bits in 0..64 {
            let pieces: [u8; 6] =
                std::array::from_fn(|k| if bits & (1 << k) != 0 { COST[k] } else { 0 });
            if pieces.iter().sum::<u8>() == q {
                packets.push(pieces)
            }
        }
        den *= packets.len() as u128;
        for (j, k) in dest.into_iter().zip(COST) {
            room[j] -= k
        }
        let mut next = BTreeMap::new();
        for (v, w) in partial {
            for &p in &packets {
                let mut candidate = v;
                for (j, amount) in dest.into_iter().zip(p) {
                    candidate[j] += amount
                }
                if dest
                    .iter()
                    .all(|&j| candidate[j] <= to[j] && candidate[j] + room[j] >= to[j])
                {
                    *next.entry(candidate).or_insert(0) += w;
                }
            }
        }
        partial = next;
    }
    let mut goal = [0; 20];
    goal[..n].copy_from_slice(to);
    assert!(partial.len() <= 1);
    Ok((partial.get(&goal).copied().unwrap_or(0), den))
}
