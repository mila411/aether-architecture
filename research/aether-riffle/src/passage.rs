//! First binding in the six-site material. This laboratory groups the
//! free process by permutations that preserve the two original vacancies.
//! Those two positions appear in the measurement only.
use crate::{
    bed::{Reaction, HOLES},
    Field, Mixer, SIX,
};
use std::collections::BTreeMap;

/// Count probability in units of 2^-62. A missing fraction of a unit is
/// always assigned to the unknown remainder, never to a successful hit.
pub const UNIT: u64 = 1 << 62;

#[derive(Clone, Copy, Default, Debug)]
pub struct Passage {
    pub age: usize,
    pub original: u64,
    pub elsewhere: u64,
    pub waiting: u64,
}
impl Passage {
    pub fn rounding(self) -> u64 {
        UNIT - self.original - self.elsewhere - self.waiting
    }
    pub fn upper_original(self) -> u64 {
        UNIT - self.elsewhere
    }
}

#[derive(Debug)]
pub struct Census {
    pub states: usize,
    pub orbits: usize,
    pub edges: usize,
    pub assignments: u64,
    pub expanded: u64,
    pub target_mass: u64,
    pub self_loops: usize,
}

fn normalize(mut f: Field<6>) -> Field<6> {
    let v = &mut f.0;
    for i in 0..3 {
        if v[i] > v[i + 3] {
            v.swap(i, i + 3)
        }
    }
    if (v[1], v[4]) > (v[2], v[5]) {
        v.swap(1, 2);
        v.swap(4, 5)
    }
    f
}

fn copies(Field(v): Field<6>) -> u32 {
    let swaps = (0..3).filter(|&i| v[i] != v[i + 3]).count();
    let flip = v[1] != v[2] || v[4] != v[5];
    1 << (swaps + usize::from(flip))
}

pub struct Absorption {
    weighted: Vec<Vec<(usize, u64)>>,
    masks: Vec<u8>,
    pub audit: Census,
}

impl Absorption {
    /// Enumerate every reachable orbit, including the successors of
    /// would-be captures so we can also check balance of the free law.
    pub fn survey() -> Self {
        let mixer = Mixer::new(SIX);
        let mut keys = BTreeMap::from([(HOLES, 0)]);
        let mut states = vec![HOLES];
        let mut edges: Vec<Vec<(usize, u32)>> = vec![];
        let mut expanded = 0;
        while edges.len() < states.len() {
            let s = states[edges.len()];
            let out = mixer.scatter(s);
            expanded += u64::from(out.denominator);
            let mut row = BTreeMap::new();
            for (t, weight) in out.rows {
                let k = normalize(t);
                let j = *keys.entry(k).or_insert_with(|| {
                    states.push(k);
                    states.len() - 1
                });
                *row.entry(j).or_default() += weight;
            }
            assert_eq!(row.values().sum::<u32>(), out.denominator);
            edges.push(row.into_iter().collect())
        }
        let masks: Vec<_> = states.iter().map(|&s| Reaction::Three.mask(s)).collect();
        let mut audit = Census {
            states: 0,
            orbits: states.len(),
            edges: 0,
            assignments: 0,
            expanded,
            target_mass: 0,
            self_loops: 0,
        };
        let mut weighted = Vec::with_capacity(edges.len());
        for (i, neighbors) in edges.iter().enumerate() {
            let s = states[i];
            assert_eq!(s.counts(), [4, 4]);
            let mass = u64::from(s.multiplicity()) * u64::from(copies(s));
            audit.states += copies(s) as usize;
            audit.edges += neighbors.len();
            audit.assignments += mass;
            if masks[i] != 0 {
                assert_eq!(masks[i].count_ones(), 1);
                audit.target_mass += mass;
            }
            let mut row = Vec::with_capacity(neighbors.len());
            for &(j, w) in neighbors {
                let b = edges[j].binary_search_by_key(&i, |p| p.0).unwrap();
                assert_eq!(w * copies(s), edges[j][b].1 * copies(states[j]));
                audit.self_loops += usize::from(i == j);
                row.push((
                    j,
                    ((u128::from(w) * u128::from(UNIT)) / u128::from(s.multiplicity())) as u64,
                ));
            }
            weighted.push(row)
        }
        Self {
            weighted,
            masks,
            audit,
        }
    }

    /// Forward mass not yet absorbed. At every age the two sums of
    /// first hits are rigorous lower bounds, including for infinite time.
    pub fn trace(&self, steps: usize) -> Vec<Passage> {
        let mut law = vec![0_u64; self.masks.len()];
        law[0] = UNIT;
        let mut result = Passage {
            waiting: UNIT,
            ..Passage::default()
        };
        let mut out = vec![result];
        for age in 1..=steps {
            let mut next = vec![0_u64; law.len()];
            for (v, row) in law.iter().zip(&self.weighted) {
                if *v == 0 {
                    continue;
                }
                for &(j, p) in row {
                    next[j] += ((u128::from(*v) * u128::from(p)) >> 62) as u64;
                }
            }
            for (&mask, q) in self.masks.iter().zip(&mut next) {
                if mask != 0 {
                    if mask & 0b001001 != 0 {
                        result.original += *q
                    } else {
                        result.elsewhere += *q
                    }
                    *q = 0;
                }
            }
            result.age = age;
            result.waiting = next.iter().sum();
            assert!(result.rounding() >= out.last().unwrap().rounding());
            out.push(result);
            if result.waiting == 0 {
                break;
            }
            law = next;
        }
        out
    }
}
