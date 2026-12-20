//! The old material with just one new flux between successive contacts.
use super::{eye, measure, Exit, Sample, Stock, LEVEL};
use aether_refrain::{Intervention, Light, Material, Medium};
use std::f64::consts::PI;

#[derive(Clone)]
pub struct Bands {
    air: Medium,
    fraction: f64,
}
impl Bands {
    pub fn new(n: usize, fraction: f64) -> Self {
        let air = Medium::new(Material {
            modes: n,
            loss: 0.08,
            response: 12.,
            exchange: 0.75,
            ..Material::default()
        })
        .unwrap();
        Self { air, fraction }
    }
    fn coefficient(&self, gap: usize) -> f64 {
        let h = self.air.heat_profiles();
        let angle = PI * (gap as f64) / (h.len() as f64);
        h.enumerate()
            .map(|(i, (a, b))| (a - b) * (angle * (i as f64 + 0.5)).cos())
            .sum()
    }
}
impl Sample for Bands {
    fn step(&mut self, x: f64, y: f64) -> Exit {
        let o = self.air.step(Light { x, y }).unwrap();
        self.air.diffuse_heat(self.fraction).unwrap();
        Exit {
            x: o.light.x,
            y: o.light.y,
            cooled: o.cooled,
        }
    }
    fn stock(&self) -> Stock {
        let s = self.air.stock();
        Stock {
            heat: s.heat,
            motion: s.motion,
        }
    }
}

pub fn fixed() {
    println!("bands,gap,diffusion,sweeps,before,after,initial,measured,predicted,peak,at_gap,pulse_exact");
    for n in [48, 96, 192] {
        for gap in 1..=24 {
            let mut air = Bands::new(n, 0.);
            for k in 0..super::EXPOSURE {
                air.step(u8::from(k == 0) as f64, u8::from(k == gap) as f64);
            }
            air.air.intervene(Intervention::Stop);
            let before = air.stock().heat;
            let initial = air.coefficient(gap);
            let fraction = 0.125;
            let decay = 1. - 4. * fraction * (PI * gap as f64 / (2. * n as f64)).sin().powi(2);
            let mut last = 0;
            for sweeps in [0, 16, 64, 320, 1280, 5120] {
                for _ in last..sweeps {
                    air.air.diffuse_heat(fraction).unwrap();
                }
                last = sweeps;
                let after = air.stock().heat;
                let measured = air.coefficient(gap);
                let predicted = initial * decay.powi(sweeps);
                let pulse = measure(&air, gap, eye(0), LEVEL);
                println!("{n},{gap},{fraction},{sweeps},{before:.14e},{after:.14e},{initial:.14e},{measured:.14e},{predicted:.14e},{},{:.14e},{}",pulse.peak,pulse.at,pulse.exact);
            }
        }
    }
}
