//! An exchangeable gas. The opportunity to meet is supplied separately.
use crate::{encounter::clean, energy, Encounter, Material};

/// Smallest representation needed here is a multiset of signed velocities.
/// Sorting after every meeting discards attachment to transport slots.
#[derive(Clone, Debug, PartialEq)]
pub struct Pool(Vec<f64>);

impl Pool {
    pub fn new(mut light: Vec<f64>) -> Self {
        assert!(light.len() >= 4 && energy(&light).is_finite());
        for v in &mut light {
            *v = clean(*v);
        }
        light.sort_unstable_by(f64::total_cmp);
        Self(light)
    }

    pub fn light(&self) -> &[f64] {
        &self.0
    }

    pub fn admit(&mut self, ray: f64) {
        assert!(ray.is_finite() && (self.energy() + ray * ray).is_finite());
        self.0.push(clean(ray));
        self.0.sort_unstable_by(f64::total_cmp);
    }

    pub fn energy(&self) -> f64 {
        energy(&self.0)
    }

    /// Ranks are good for just this one meeting. No fronts are copied,
    /// held back by the material or tied to the same neighbours.
    pub fn collide(&mut self, material: Material, ranks: [usize; 4]) -> Encounter {
        let mut order = ranks;
        order.sort_unstable();
        assert!(order.windows(2).all(|p| p[0] < p[1]));
        let event = material.meet(ranks.map(|r| self.0[r]));
        for (i, x) in ranks.into_iter().zip(event.light()) {
            self.0[i] = x;
        }
        self.0.sort_unstable_by(f64::total_cmp);
        event
    }

    pub fn stir(&mut self, material: Material, opportunities: &mut Draw) -> Encounter {
        self.collide(material, opportunities.four(self.0.len()))
    }
}

/// If no work is taken, both sum and sum of squares survive. This is
/// an upper bound in exact arithmetic, for any subsequent regrouping.
/// No encounter or client consults this laboratory diagnostic.
pub fn peak_bound(light: &[f64]) -> f64 {
    assert!(!light.is_empty());
    let n = light.len() as f64;
    let mean = light.iter().sum::<f64>() / n;
    let variance = light.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>();
    mean.abs() + ((1.0 - 1.0 / n) * variance).sqrt()
}

/// Reproducible, external sampling of opportunities (SplitMix64).
/// No state of this sampler passes to a meeting.
#[derive(Clone)]
pub struct Draw(u64);

impl Draw {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut v = self.0;
        v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
        v ^ (v >> 31)
    }

    // Midpoints in (0,1), keeping both endpoints out of weighted choices.
    pub(crate) fn unit(&mut self) -> f64 {
        ((self.next() >> 12) as f64 + 0.5) / (1_u64 << 52) as f64
    }

    pub fn below(&mut self, n: usize) -> usize {
        assert!(n > 0);
        let d = n as u64;
        let skip = d.wrapping_neg() % d;
        loop {
            let x = self.next();
            if x >= skip {
                return (x % d) as usize;
            }
        }
    }

    pub fn four(&mut self, n: usize) -> [usize; 4] {
        assert!(n >= 4);
        let mut ranks = [0; 4];
        for i in 0..4 {
            let mut r = self.below(n - i);
            for &taken in &ranks[..i] {
                if taken <= r {
                    r += 1;
                }
            }
            ranks[i] = r;
            ranks[..=i].sort_unstable();
        }
        ranks
    }

    pub fn shuffle<T>(&mut self, xs: &mut [T]) {
        for j in (1..xs.len()).rev() {
            xs.swap(j, self.below(j + 1));
        }
    }
}
