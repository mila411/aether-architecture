use super::*;
use aether_shoal::Medium;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flow {
    pub right: u64,
    pub left: u64,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Seam<T> {
    pub west: T,
    pub east: T,
}
impl<T> Seam<T> {
    pub fn loop_back(self) -> Self {
        Self {
            west: self.east,
            east: self.west,
        }
    }
}
pub type Wave = [f64; 3];

impl Sheet {
    /// Each side contains three outgoing characteristic samples ordered
    /// from the edge into the interior.
    pub fn wave_edges(&self) -> Seam<Wave> {
        let n = self.sites.len();
        Seam {
            west: std::array::from_fn(|i| self.sites[i].motion.left),
            east: std::array::from_fn(|i| self.sites[n - 1 - i].motion.right),
        }
    }
    pub fn waves(&mut self, edges: Seam<Wave>) {
        let old: Vec<_> = self.sites.iter().map(|b| b.motion).collect();
        let n = old.len() as isize;
        let d = self.law.foam.stride as isize;
        let mixer = Medium {
            spread: self.law.foam.spread,
            ..Medium::default()
        };
        let shift = |j: isize| {
            let from = j - d;
            let to = j + d;
            Motion {
                right: if from < 0 {
                    edges.west[(-1 - from) as usize]
                } else {
                    old[from as usize].right
                },
                left: if to >= n {
                    edges.east[(to - n) as usize]
                } else {
                    old[to as usize].left
                },
            }
        };
        let (mut a, mut b) = (shift(-1), shift(0));
        for (i, site) in self.sites.iter_mut().enumerate() {
            let c = shift(i as isize + 1);
            site.motion = mixer.smooth(a, b, c);
            site.heat += mixer.dissipation(a, b, c);
            a = b;
            b = c;
        }
    }
    pub fn particle_edges(&self) -> Seam<u64> {
        Seam {
            west: self.stream[0].left,
            east: self.stream[self.stream.len() - 1].right,
        }
    }

    /// One flight tick. Cancel opposing packets on the bond before
    /// testing point collisions. Assign each bond to its western endpoint.
    /// A deposit beyond the last site belongs to the eastern neighbour.
    pub fn fly(&mut self, incoming: Seam<u64>, deposit: &mut [u64]) -> u64 {
        assert_eq!(deposit.len(), self.sites.len());
        let collision = |a: u64, b: u64| {
            if self.law.capture == Capture::Pass {
                0
            } else {
                a.min(b)
            }
        };
        let mut spill = 0;
        let mut prev = incoming.west;
        let mut from_west = collision(prev, self.stream[0].left);
        let last = self.stream.len() - 1;
        for q in 0..=last {
            let here = self.stream[q];
            let from_east = if q == last {
                incoming.east
            } else {
                self.stream[q + 1].left
            };
            let bond = collision(here.right, from_east);
            let (r, l) = (prev - from_west, from_east - bond);
            let point = collision(r, l);
            self.stream[q] = Flow {
                right: r - point,
                left: l - point,
            };
            if point + bond > 0 {
                // Positions in eighths of a site, measured from the
                // coarse site on the left. Exactly eight parts per pair.
                let i = q / RESOLUTION;
                let x = (2 * (q % RESOLUTION)) as u64;
                let part = x * point + (x + 1) * bond;
                deposit[i] += DOSE * (point + bond) - part;
                if i + 1 == deposit.len() {
                    spill += part
                } else {
                    deposit[i + 1] += part
                }
            }
            prev = here.right;
            from_west = bond;
        }
        spill
    }
}
