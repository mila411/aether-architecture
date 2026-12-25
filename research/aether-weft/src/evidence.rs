//! Outside the closed evolution. A comparison material may exchange
//! every eligible triple, or leave it alone, independently at each site.
//! Count the two alternatives even when their effects coincide.
use crate::{Cell, Material, Result, Ring, A, B};
use std::{collections::BTreeMap, str::FromStr};

/// This comparison only uses widths with a small exhaustive graph.
pub fn fresh(s: &Ring) -> Result<BTreeMap<Ring, u32>> {
    let n = s.width();
    if n > 7 || !s.laws.iter().all(|l| *l == Material::Free) {
        return Err("need free material of width 3..7");
    }
    // Convolve the distinct local packets, then merge equal arrivals.
    let mut alt = vec![(vec![Cell::default(); n], 1)];
    for (i, node) in s.sites().iter().enumerate() {
        let c = node.mobile();
        let u = c.turn();
        let mut next = Vec::new();
        for (before, w) in alt {
            for v in [c, u] {
                let (stay, side) = v.split();
                let mut a = before.clone();
                for (j, k) in [(i, stay), ((i + 1) % n, side), ((i + n - 1) % n, side)] {
                    a[j] = a[j].join(k)?
                }
                next.push((a, if c == u { w * 2 } else { w }));
                if c == u {
                    break;
                }
            }
        }
        alt = next;
    }
    let mut g = BTreeMap::new();
    for (cells, w) in alt {
        *g.entry(Ring::uniform(&cells, Material::Free)?).or_default() += w
    }
    Ok(g)
}

/// Null for the unique emitter experiment. Only the active site's
/// collision can have two different effects. The eye sees no choice.
pub fn forks(s: &Ring) -> Result<[Ring; 2]> {
    let next = s.contact()?;
    let i = s.active()[0];
    let n = s.width();
    let mut other = s.clone();
    let (stay, side) = s.sites()[i].offer(Material::Through);
    other.sites[i] = stay.arrive(Cell::default(), s.laws[i])?;
    for j in [(i + n - 1) % n, (i + 1) % n] {
        other.sites[j] = s.sites()[j].arrive(side, s.laws[j])?;
    }
    Ok([next, other])
}
pub fn initial(n: usize) -> Result<Vec<Ring>> {
    if !(3..=12).contains(&n) {
        return Err("use 3..12 for the binary census");
    }
    (0..(1usize << n))
        .map(|id| {
            let cells = (0..n)
                .map(|i| if id >> (n - 1 - i) & 1 == 0 { A } else { B })
                .collect::<Vec<_>>();
            Ring::uniform(&cells, Material::Free)
        })
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eye {
    Population,
    Field,
    Point,
    Magnitude,
    Presence,
}
pub const EYES: [Eye; 5] = [
    Eye::Population,
    Eye::Field,
    Eye::Point,
    Eye::Magnitude,
    Eye::Presence,
];
impl FromStr for Eye {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self> {
        match s {
            "point" => Ok(Self::Point),
            "magnitude" => Ok(Self::Magnitude),
            "presence" => Ok(Self::Presence),
            "field" => Ok(Self::Field),
            "population" => Ok(Self::Population),
            _ => Err("unknown eye"),
        }
    }
}
impl Eye {
    pub fn see(self, s: &Ring) -> Vec<i32> {
        let a = s.sites()[0].mobile().light();
        match self {
            Self::Population => s
                .sites()
                .iter()
                .flat_map(|x| x.mobile().counts().map(i32::from))
                .collect(),
            Self::Field => s.light(),
            Self::Point => vec![a],
            Self::Magnitude => vec![a.abs()],
            Self::Presence => vec![i32::from(a != 0)],
        }
    }
}
/// Index a finite comparison graph. The first 2^n entries have identical
/// light, energy and particle count, with every initial skew equally weighted.
pub struct Lab {
    n: usize,
    frames: Vec<Ring>,
    edges: Vec<Vec<(usize, u32)>>,
    fixed: Vec<usize>,
}
impl Lab {
    pub fn new(n: usize) -> Result<Self> {
        if !(3..=6).contains(&n) {
            return Err("reader width must be 3..6");
        }
        let mut frames = initial(n)?;
        let mut ids: BTreeMap<_, _> = frames
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, s)| (s, i))
            .collect();
        let mut edges = vec![];
        let mut fixed = vec![];
        let mut i = 0;
        while i < frames.len() {
            let s = &frames[i];
            let f = s.step();
            let law = fresh(s)?;
            let mut row = vec![];
            for (y, w) in law {
                let j = *ids.entry(y.clone()).or_insert_with(|| {
                    frames.push(y);
                    frames.len() - 1
                });
                row.push((j, w));
            }
            edges.push(row);
            fixed.push(ids[&f]);
            i += 1;
        }
        Ok(Self {
            n,
            frames,
            edges,
            fixed,
        })
    }
    pub fn frames(&self) -> &[Ring] {
        &self.frames
    }
    pub fn row(&self, i: usize) -> &[(usize, u32)] {
        &self.edges[i]
    }
    pub fn closed(&self, i: usize) -> usize {
        self.fixed[i]
    }
    pub fn size(&self) -> usize {
        1 << self.n
    }
    pub fn start(&self) -> Belief {
        let w = (0..self.size()).map(|k| (k, 1)).collect::<BTreeMap<_, _>>();
        Belief {
            width: self.n,
            eye: None,
            closed: w.clone(),
            fresh: w,
            total: self.size() as u128,
        }
    }
    /// Both hypotheses advance before the observer sees a frame. In a
    /// census, words no longer possible under the closed law never revive.
    fn project(
        &self,
        b: &Belief,
        eye: Eye,
        select: Option<&[i32]>,
    ) -> Result<BTreeMap<Vec<i32>, Belief>> {
        if b.width != self.n || b.eye.is_some_and(|v| v != eye) {
            return Err("incompatible instrument or medium");
        }
        let total = b
            .total
            .checked_mul(self.size() as u128)
            .ok_or("exact prefix too long")?;
        let mut rows = BTreeMap::new();
        let new = || Belief {
            width: self.n,
            eye: Some(eye),
            closed: BTreeMap::new(),
            fresh: BTreeMap::new(),
            total,
        };
        for (&i, &p) in &b.closed {
            let j = self.fixed[i];
            let label = eye.see(&self.frames[j]);
            if select.is_none_or(|x| x == label) {
                *rows
                    .entry(label)
                    .or_insert_with(new)
                    .closed
                    .entry(j)
                    .or_default() += p * self.size() as u128;
            }
        }
        if let Some(x) = select {
            rows.entry(x.to_vec()).or_insert_with(new);
        }
        for (&i, &q) in &b.fresh {
            for &(j, w) in &self.edges[i] {
                if let Some(child) = rows.get_mut(&eye.see(&self.frames[j])) {
                    *child.fresh.entry(j).or_default() += q * u128::from(w);
                }
            }
        }
        Ok(rows)
    }
    pub fn observe(&self, b: &Belief, eye: Eye, x: &[i32]) -> Result<Belief> {
        let child = self.project(b, eye, Some(x))?.into_values().next().unwrap();
        if child.fresh.is_empty() {
            Err("record incompatible with both laws")
        } else {
            Ok(child)
        }
    }
    pub fn curve(&self, eye: Eye, horizon: usize) -> Result<Vec<Score>> {
        let mut words = vec![self.start()];
        let mut scores = vec![];
        for t in 0..=horizon {
            let total = words[0].total;
            let mut overlap = 0;
            let mut mimic = 0;
            let mut mass = 0;
            for word in &words {
                let (p, q) = word.masses();
                assert!(p > 0 && q > 0);
                overlap += p.min(q);
                mimic += q;
                mass += p;
            }
            assert_eq!(mass, total);
            scores.push(Score {
                samples: t,
                words: words.len(),
                overlap,
                mimic,
                total,
            });
            if t < horizon {
                let mut next = vec![];
                for w in words {
                    next.extend(self.project(&w, eye, None)?.into_values())
                }
                words = next;
            }
        }
        Ok(scores)
    }
}
#[derive(Clone, Debug)]
pub struct Belief {
    width: usize,
    eye: Option<Eye>,
    closed: BTreeMap<usize, u128>,
    fresh: BTreeMap<usize, u128>,
    total: u128,
}
impl Belief {
    pub fn masses(&self) -> (u128, u128) {
        (self.closed.values().sum(), self.fresh.values().sum())
    }
    pub fn total(&self) -> u128 {
        self.total
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Score {
    pub samples: usize,
    pub words: usize,
    pub overlap: u128,
    pub mimic: u128,
    pub total: u128,
}
impl Score {
    pub fn accuracy(&self) -> f64 {
        1. - 0.5 * (self.overlap as f64 / self.total as f64)
    }
}

/// Four sites only. Return the probability of never changing the present
/// reading, in thirtieths. Floating iteration suggests a certificate.
/// Only the exact integer equations and the absorbing graph authorize it.
impl Lab {
    pub fn constant(&self, eye: Eye) -> Result<Vec<u32>> {
        if self.n != 4 {
            return Err("four-site certificate only");
        }
        let fixed: Vec<_> = self
            .edges
            .iter()
            .enumerate()
            .map(|(i, r)| r.len() == 1 && r[0].0 == i)
            .collect();
        let mut reach = fixed.clone();
        for _ in 0..self.frames.len() {
            for (i, row) in self.edges.iter().enumerate() {
                if row.iter().any(|&(j, _)| reach[j]) {
                    reach[i] = true
                }
            }
        }
        if !reach.into_iter().all(|x| x) {
            return Err("missing path to absorption");
        }
        let labels: Vec<_> = self.frames.iter().map(|x| eye.see(x)).collect();
        let mut y: Vec<_> = fixed
            .iter()
            .map(|&x| if x { 30.0_f64 } else { 0. })
            .collect();
        for _ in 0..256 {
            y = self
                .edges
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    r.iter()
                        .filter(|&&(j, _)| labels[i] == labels[j])
                        .map(|&(j, w)| y[j] * f64::from(w))
                        .sum::<f64>()
                        / 16.
                })
                .collect()
        }
        let q: Vec<u32> = y.into_iter().map(|x| x.round() as u32).collect();
        for (i, r) in self.edges.iter().enumerate() {
            let check: u32 = r
                .iter()
                .filter(|&&(j, _)| labels[i] == labels[j])
                .map(|&(j, w)| q[j] * w)
                .sum();
            if q[i] > 30 || (fixed[i] && q[i] != 30) || 16 * q[i] != check {
                return Err("unverified tail weight");
            }
        }
        Ok(q)
    }
    pub fn forever(&self, eye: Eye) -> Result<Score> {
        let q = self.constant(eye)?;
        let mut words = vec![(self.start(), true)];
        // At step 2 each closed path has entered a cycle dividing four.
        // One complete lap groups all distinct infinite instrument words.
        for k in 1..=6 {
            let mut next = vec![];
            for (w, constant) in words {
                let i = *w.closed.keys().next().unwrap();
                let before = eye.see(&self.frames[i]);
                for (label, b) in self.project(&w, eye, None)? {
                    next.push((b, constant && (k <= 3 || label == before)));
                }
            }
            words = next;
        }
        for i in 0..16 {
            let k = self.fixed[self.fixed[i]];
            if (0..4).fold(k, |j, _| self.fixed[j]) != k {
                return Err("wrong closed period");
            }
        }
        let mut result = Score {
            samples: 6,
            words: words.len(),
            overlap: 0,
            mimic: 0,
            total: words[0].0.total * 30,
        };
        for (w, constant) in words {
            if constant {
                let chance: u128 = w.fresh.iter().map(|(&i, &v)| v * u128::from(q[i])).sum();
                result.overlap += chance.min(w.masses().0 * 30);
                result.mimic += chance;
            }
        }
        Ok(result)
    }
}
