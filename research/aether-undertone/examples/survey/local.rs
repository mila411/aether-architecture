//! Same two optical arms as in the earlier bench. There are no spectral
//! heat stores. Every operational step touches only neighbours.
use super::{Exit, Sample, Stock};
use aether_undertone::Pair as Lines;
use aether_undertone::{Chain, Light, Material, Order};

#[derive(Clone)]
pub struct Pair(pub Lines);

impl Pair {
    pub fn new(law: Material) -> Self {
        Self(Lines::cold(law, 0.).unwrap())
    }

    pub fn change(self, name: &str) -> Self {
        self.map(name, 0.)
    }
    pub fn map(self, name: &str, bridge: f64) -> Self {
        Self(
            Lines::from_arms(
                self.0.arms().each_ref().map(|c| {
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
                }),
                bridge,
            )
            .unwrap(),
        )
    }
}

impl Sample for Pair {
    fn step(&mut self, x: f64, y: f64) -> Exit {
        let out = self.0.reflect(Light { left: x, right: y }).unwrap();
        let light = out.light.mix();
        Exit {
            x: light.left,
            y: light.right,
            cooled: out.cooled,
        }
    }
    fn stock(&self) -> Stock {
        let m = self.0.stock();
        Stock {
            motion: m.motion,
            heat: m.heat,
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
