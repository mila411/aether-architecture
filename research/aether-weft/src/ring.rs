//! The synchronous ring and one atomic local encounter. A choice of
//! sender is *never* made by the unique-contact evolution.
use crate::{Cell, Material, Result, Site, A, B, EMPTY, HEAD, PAIR};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Ring {
    pub(crate) sites: Vec<Site>,
    pub(crate) laws: Vec<Material>,
}

impl Ring {
    pub fn new(cells: &[Cell], laws: &[Material]) -> Result<Self> {
        if !(3..=256).contains(&cells.len()) || cells.len() != laws.len() {
            return Err("need 3..256 sites and matching material");
        }
        if cells.iter().map(|c| c.count()).sum::<u32>() > u32::from(u16::MAX) {
            return Err("ring exceeds budget");
        }
        Ok(Self {
            sites: cells
                .iter()
                .zip(laws)
                .map(|(&c, &l)| Site::new(c, l))
                .collect(),
            laws: laws.to_vec(),
        })
    }
    pub fn uniform(cells: &[Cell], law: Material) -> Result<Self> {
        Self::new(cells, &vec![law; cells.len()])
    }
    /// A word describes initial motion only. The evolution never reads it.
    pub fn prepare(word: &str, law: Material) -> Result<Self> {
        if word.len() > 256 {
            return Err("too many sites");
        }
        let cells = word
            .chars()
            .map(|v| match v {
                'a' => Ok(A),
                'b' => Ok(B),
                'q' => Ok(PAIR),
                'h' => Ok(HEAD),
                '.' => Ok(EMPTY),
                _ => Err("use a,b,q,h or ."),
            })
            .collect::<Result<Vec<_>>>()?;
        Self::uniform(&cells, law)
    }
    pub fn take(word: &str, mask: &str) -> Result<Self> {
        let mut s = Self::prepare(word, Material::Free)?;
        if mask.len() != s.width() {
            return Err("mask length mismatch");
        }
        for (law, b) in s.laws.iter_mut().zip(mask.bytes()) {
            *law = match b {
                b'1' => Material::Take,
                b'0' => Material::Free,
                _ => return Err("expected binary mask"),
            };
        }
        // All the single-letter preparations are dark.
        Ok(s)
    }
    pub fn sites(&self) -> &[Site] {
        &self.sites
    }
    pub fn width(&self) -> usize {
        self.sites.len()
    }
    pub fn light(&self) -> Vec<i32> {
        self.sites.iter().map(|s| s.mobile().light()).collect()
    }
    pub fn dark(&self) -> bool {
        self.sites.iter().all(|s| s.mobile().light() == 0)
    }
    pub fn active(&self) -> Vec<usize> {
        self.sites
            .iter()
            .enumerate()
            .filter(|(_, s)| s.mobile().active())
            .map(|(i, _)| i)
            .collect()
    }
    pub fn work(&self) -> u32 {
        self.sites.iter().map(|s| u32::from(s.units())).sum()
    }
    pub fn tied2(&self) -> u32 {
        self.sites
            .iter()
            .map(|s| s.pocket().bound().energy2())
            .sum()
    }
    pub fn energy2(&self) -> u32 {
        self.sites.iter().map(|s| s.energy2()).sum()
    }
    pub fn optical(&self) -> f64 {
        self.sites.iter().map(|s| s.mobile().optical()).sum()
    }
    /// Count, signed sum, twice energy and dipole modulo circumference.
    /// Both mobile and immobilized populations enter this audit.
    pub fn balance(&self) -> (u32, i32, u32, i32) {
        let mut total = 0;
        let mut m = 0;
        let mut d = 0;
        for (i, s) in self.sites.iter().enumerate() {
            total += s.count();
            m += s.signed();
            d += i as i32 * s.signed();
        }
        (total, m, self.energy2(), d.rem_euclid(self.width() as i32))
    }
    pub fn reflected(&self) -> Self {
        let mut next = self.clone();
        next.sites[1..].reverse();
        next.laws[1..].reverse();
        next
    }
    pub fn shifted(&self, right: usize) -> Self {
        let mut next = self.clone();
        next.sites.rotate_right(right % self.width());
        next.laws.rotate_right(right % self.width());
        next
    }
    pub fn inverted(&self) -> Result<Self> {
        if self.laws.contains(&Material::Take) {
            return Err("the positive mouth breaks sign symmetry");
        }
        Ok(Self {
            sites: self.sites.iter().map(|s| s.inverted()).collect(),
            laws: self.laws.clone(),
        })
    }
    pub fn step(&self) -> Self {
        let n = self.width();
        let mut next = self.clone();
        let mut sent = vec![EMPTY; n];
        for (i, node) in next.sites.iter_mut().enumerate() {
            (*node, sent[i]) = node.offer(self.laws[i]);
        }
        for (i, node) in next.sites.iter_mut().enumerate() {
            let flow = sent[(i + n - 1) % n]
                .join(sent[(i + 1) % n])
                .expect("conserved count");
            *node = node.arrive(flow, self.laws[i]).expect("conserved count");
        }
        debug_assert_eq!(self.balance(), next.balance());
        next
    }
    /// Reject both a tie and a stop. No scan order is allowed to break a tie.
    pub fn contact(&self) -> Result<Self> {
        let active = self.active();
        let i = match active.as_slice() {
            [i] => *i,
            [] => return Err("no emitter"),
            _ => return Err("multiple emitters"),
        };
        let n = self.width();
        let mut next = self.clone();
        let (stay, side) = self.sites[i].offer(self.laws[i]);
        next.sites[i] = stay.arrive(EMPTY, self.laws[i])?;
        for k in [(i + n - 1) % n, (i + 1) % n] {
            next.sites[k] = self.sites[k].arrive(side, self.laws[k])?;
        }
        debug_assert_eq!(self.balance(), next.balance());
        Ok(next)
    }
    /// This is an external audit of the clocked law. Storage of all
    /// earlier frames never influences a step. A limit is not a period.
    pub fn orbit(&self, limit: usize) -> Result<Orbit> {
        if limit == 0 || limit > 1_000_000 / self.width() {
            return Err("orbit audit budget");
        }
        let mut visited = BTreeMap::new();
        let mut states = vec![];
        let mut s = self.clone();
        for i in 0..=limit {
            if let Some(&entry) = visited.get(&s) {
                return Ok(Orbit { states, entry });
            }
            if i < limit {
                visited.insert(s.clone(), i);
                let next = s.step();
                states.push(s);
                s = next;
            }
        }
        Err("orbit unresolved")
    }
}
#[derive(Debug)]
pub struct Orbit {
    states: Vec<Ring>,
    entry: usize,
}
impl Orbit {
    pub fn states(&self) -> &[Ring] {
        &self.states
    }
    pub fn entry(&self) -> usize {
        self.entry
    }
    pub fn period(&self) -> usize {
        self.states.len() - self.entry
    }
    pub fn tail(&self) -> &[Ring] {
        &self.states[self.entry..]
    }
    pub fn at(&self, t: usize) -> &Ring {
        if t < self.entry {
            &self.states[t]
        } else {
            &self.tail()[(t - self.entry) % self.period()]
        }
    }
    /// Relative period of the whole moving state, excluding shifts
    /// that cannot distinguish the two orientations.
    pub fn drift(&self) -> Option<(usize, i32)> {
        let s = &self.states[self.entry];
        let n = s.width();
        for (dt, t) in self.tail().iter().enumerate().skip(1) {
            for k in 1..=(n - 1) / 2 {
                let a = s.shifted(k) == *t;
                let b = s.shifted(n - k) == *t;
                if a != b {
                    return Some((dt, if a { k as i32 } else { -(k as i32) }));
                }
            }
        }
        None
    }
}

impl Ring {
    /// A separate bridge to Riffle. Move the paired components of
    /// magnitude two by two sites. Keep unmatched ones here. The
    /// local exchange and the absence of handedness are unchanged.
    pub fn stride(&self) -> Result<Self> {
        if self.laws.iter().any(|&l| l != Material::Free) {
            return Err("the stride comparison uses free material");
        }
        let n = self.width();
        let mut next = vec![EMPTY; n];
        for (i, node) in self.sites.iter().enumerate() {
            let (stay, side) = node.mobile().turn().split();
            next[i] = next[i].join(stay)?;
            let [x, y, z, w] = side.counts();
            for (d, p) in [(1, Cell::new([x, y, 0, 0])?), (2, Cell::new([0, 0, z, w])?)] {
                for k in [(i + n - d) % n, (i + d) % n] {
                    next[k] = next[k].join(p)?;
                }
            }
        }
        Self::uniform(&next, Material::Free)
    }
}
