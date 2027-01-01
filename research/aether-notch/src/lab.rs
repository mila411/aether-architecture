//! Preparation lasts until release. The solver owns no random generator.
use super::{Design, Machine, Pair, World, TEMP};
use aether_cradle::lab::Draw;
use std::f64::consts::TAU;

// Separate deterministic streams for the line, shape and optional reader.
struct Supply(u64);
impl Supply {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (((z ^ (z >> 31)) >> 12) as f64 + 0.5) / (1_u64 << 52) as f64
    }
    fn normal(&mut self, temp: f64) -> Pair {
        let r = (-2. * temp * self.unit().ln()).sqrt();
        let (s, c) = (TAU * self.unit()).sin_cos();
        Pair { q: r * c, p: r * s }
    }
    fn shape(&mut self, d: Design, temp: f64, ready: bool) -> Pair {
        loop {
            let mut z = self.normal(temp);
            if ready {
                if z.energy() < d.barrier() {
                    return z;
                }
            } else if d.single {
                return z;
            } else {
                let side = (self.unit() * 3.).floor() as i8 - 1;
                z.q += 2. * d.ridge * f64::from(side);
                if d.well(z.q) == side {
                    return z;
                }
            }
        }
    }
}

impl Machine {
    /// Exact Cradle preparation with an additional pair. This is a
    /// controlled intervention. The line is on the old energy shell.
    pub fn old(&self, seed: u64, pair: Pair) -> World {
        let output = if self.design.reader.is_some() {
            Supply(seed ^ 0x0ac3_23a5_ae94_7c31).normal(TEMP)
        } else {
            Pair::default()
        };
        World {
            line: self.line.warm(seed, 20.),
            ink: pair,
            output,
        }
    }
    /// The same total energy T in the attachment for every phase.
    pub fn phase(&self, seed: u64, turns: f64) -> World {
        let (s, c) = (turns * TAU).sin_cos();
        let a = (2. * TEMP).sqrt();
        self.old(seed, Pair { q: c * a, p: s * a })
    }
    pub fn cold(&self) -> World {
        World {
            line: self.line.blank(),
            ink: Pair::default(),
            output: Pair::default(),
        }
    }
    /// A Gibbs draw on the entire line. Reuse Cradle's direction and
    /// both joint weights. Restore its Gaussian radius from the same
    /// unnormalized draw, prior to the two sign choices.
    pub fn warm(&self, seed: u64, temp: f64, ready: bool) -> World {
        assert!((1e-6..=4.).contains(&temp));
        let mut z = [0.; 470];
        Draw::new(seed).fill(&mut z);
        let energy = temp * aether_cradle::energy(&z);
        let line = self.line.warm(seed, energy);
        let ink = Supply(seed ^ 0x73e6_49b9_8542_1102).shape(self.design, temp, ready);
        let output = if self.design.reader.is_some() {
            Supply(seed ^ 0x0ac3_23a5_ae94_7c31).normal(temp)
        } else {
            Pair::default()
        };
        World { line, ink, output }
    }
}
