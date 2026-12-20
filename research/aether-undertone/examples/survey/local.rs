//! Same two optical arms as in the earlier bench. There are no spectral
//! heat stores. Every operational step touches only neighbours.
use super::{Exit, Sample, Stock};
use aether_undertone::{Chain, Light, Material, Order};
use std::f64::consts::FRAC_1_SQRT_2 as B;

#[derive(Clone)]
pub struct Pair([Chain; 2]);

impl Pair {
    pub fn new(law: Material) -> Self {
        assert_eq!(law.right, 0.);
        Self(std::array::from_fn(|_| Chain::cold(law).unwrap()))
    }

    fn change(self, name: &str) -> Self {
        Self(self.0.map(|c| {
            let mut law = c.material();
            let (mut v, mut e, mut h) = (
                c.velocity().to_vec(),
                c.strain().to_vec(),
                c.heat().to_vec(),
            );
            match name {
                "original" => {}
                "stop" => {
                    v.fill(0.);
                    e.fill(0.);
                }
                "flat" => h.fill(c.stock().heat / (law.sites as f64)),
                "drain" => h.fill(0.),
                "no_read_feedback" => law.softening = 0.,
                _ => unreachable!(),
            }
            Chain::prepare(law, &v, &e, &h).unwrap()
        }))
    }
}
impl Sample for Pair {
    fn step(&mut self, x: f64, y: f64) -> Exit {
        let a = self.0[0]
            .step(Light {
                left: (x + y) * B,
                right: 0.,
            })
            .unwrap();
        let b = self.0[1]
            .step(Light {
                left: (x - y) * B,
                right: 0.,
            })
            .unwrap();
        Exit {
            x: (a.light.left + b.light.left) * B,
            y: (a.light.left - b.light.left) * B,
            cooled: a.cooled + b.cooled,
        }
    }
    fn stock(&self) -> Stock {
        let a = self.0[0].stock();
        let b = self.0[1].stock();
        Stock {
            motion: a.motion + b.motion,
            heat: a.heat + b.heat,
        }
    }
}

pub fn ablate() {
    println!("case,gap,sites,link,diffusion,softening,motion,heat,removed,peak,at_peak,at_gap,pulse_exact,energy,unprompted,cosine,signed_energy");
    for variant in [
        "original",
        "stop",
        "flat",
        "drain",
        "no_read_feedback",
        "no_feedback",
        "reverse",
        "short",
        "half",
        "slow",
        "fast",
        "uncoupled",
    ] {
        let mut law = Material::default();
        match variant {
            "no_feedback" => law.softening = 0.,
            "reverse" => law.order = Order::RightFirst,
            "short" => law.sites = 24,
            "half" => law.sites = 48,
            "slow" => law.link = 0.5,
            "fast" => law.link = 1.,
            "uncoupled" => law.link = 0.,
            _ => {}
        }
        for gap in 1..=24 {
            let first = super::Stage::new(Pair::new(law), gap, [1., 1., 0.]);
            let before = first.sample.stock().total();
            let m = match variant {
                "stop" | "flat" | "drain" | "no_read_feedback" => first.sample.change(variant),
                _ => first.sample,
            };
            let stock = m.stock();
            let removed = before - stock.total();
            let pulse = super::measure(&m, gap, super::eye(0), super::LEVEL);
            let dark = super::measure(&m, gap, super::eye(0), 0.);
            let (cosine, power) = super::signed(&m, gap);
            println!("{variant},{gap},{},{},{},{},{:.14e},{:.14e},{removed:.14e},{},{:.14e},{:.14e},{},{:.14e},{:.14e},{cosine},{power:.14e}",
                law.sites,law.link,law.diffusion,law.softening,stock.motion,stock.heat,
                pulse.peak,pulse.largest,pulse.at,pulse.exact,pulse.energy,dark.energy);
        }
    }
}
