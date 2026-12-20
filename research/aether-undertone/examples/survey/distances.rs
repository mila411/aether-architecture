//! Pairwise separation with a bounded error at each detector reading.
//! The reference is exposed to X only. No spectra or state reach the eye.
use super::{local::Pair, Sample, Stage, LEVEL, WIDTH};
use aether_undertone::Material;

fn records(m: &Pair, level: f64) -> [[f64; WIDTH]; 2] {
    let mut copy = m.clone();
    let mut result = [[0.; WIDTH]; 2];
    for k in 0..WIDTH {
        let out = copy.step(if k == 0 { level } else { 0. }, 0.);
        result[0][k] = out.y * out.y;
        result[1][k] = 2. * out.x * out.y;
    }
    result
}

pub fn run() {
    println!("generation,level,instrument,error_bound,unique,distinct_pairs,closest,farthest,closest_a,closest_b");
    let cold = || Pair::new(Material::default());
    let mut stages: Vec<_> = (0..=24)
        .map(|d| Stage::new(cold(), d.max(1), [1., if d == 0 { 0. } else { 1. }, 0.]))
        .collect();
    for g in 0..=32 {
        if g > 0 {
            stages = stages.into_iter().map(|s| s.handoff(cold())).collect();
        }
        for level in [LEVEL, LEVEL / 8.] {
            let tapes: Vec<_> = stages.iter().map(|s| records(&s.sample, level)).collect();
            for (meter, label) in ["power", "balanced"].into_iter().enumerate() {
                let mut nearest = [f64::INFINITY; 25];
                let mut closest = f64::INFINITY;
                let (mut a, mut b) = (0, 0);
                let mut distances = Vec::new();
                for i in 1..tapes.len() {
                    for j in 0..i {
                        let delta = tapes[i][meter]
                            .iter()
                            .zip(&tapes[j][meter])
                            .map(|(x, y)| (x - y).abs())
                            .fold(0., f64::max);
                        distances.push(delta);
                        nearest[i] = nearest[i].min(delta);
                        nearest[j] = nearest[j].min(delta);
                        if delta < closest {
                            closest = delta;
                            a = j;
                            b = i;
                        }
                    }
                }
                let farthest = distances.iter().copied().fold(0., f64::max);
                for epsilon in [1e-5, 1e-7, 1e-9, 1e-11] {
                    let unique = nearest[1..].iter().filter(|d| **d > 2. * epsilon).count();
                    let pairs = distances.iter().filter(|d| **d > 2. * epsilon).count();
                    println!("{g},{level},{label},{epsilon:e},{unique},{pairs},{closest:.14e},{farthest:.14e},{a},{b}");
                }
            }
        }
    }
}
