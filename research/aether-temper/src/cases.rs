//! Fixed preparations chosen after the screens. Only the laboratory
//! controls have a fork time. The live trajectory cannot consult it.
use crate::{
    bench::poised,
    pulse::{Ends, Pulse},
    Result, Setup, A, B,
};
pub const NAMES: [&str; 14] = [
    "cross", "edge", "far", "faint", "warm", "yield", "hard", "quiet", "stop", "veto", "narrow",
    "unequal", "both", "elastic",
];

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub setup: Setup,
    pub cut: usize,
    pub time: usize,
}

pub fn get(name: &str, kick: f64) -> Result<Case> {
    let loaded = |load: f64, flight: usize| {
        let mut s = poised(kick, -load);
        s.lengths = [64 * flight; 2];
        s
    };
    let (setup, cut, time) = match name {
        "unwind" => {
            // C supplies the sole initial velocity. B is closer to A.
            // The comparison ends just before a second A round trip.
            let mut s = poised(0., 0.);
            s.lengths = [256, 768];
            s.z = 4.;
            s.heads[2].v = kick;
            s.materials[2].mass = 4.;
            s.materials[2].spring = 0.25;
            s.materials[A].rate = 2.;
            s.materials[A].spring = 2.;
            s.materials[B].spring = 2.;
            s.materials[B].rate = 1.;
            (s, 19 * 64 + 32, 28)
        }
        "cross" => (loaded(8., 3), 0, 6),
        "edge" => (loaded(8., 5), 0, 10),
        "far" => (loaded(8., 6), 0, 12),
        "faint" => (loaded(4.5, 8), 0, 16),
        "warm" => (loaded(5., 64), 0, 128),
        "yield" | "hard" => {
            let mut s = loaded(10., 4);
            s.materials[A].rate = 1. / 32.;
            if name == "hard" {
                for m in &mut s.materials {
                    m.weaker = 0.;
                }
            }
            (s, 0, 8)
        }
        "quiet" | "stop" => {
            let s = Ends {
                mass: 0.25,
                rate: 4.,
                z: 2.,
                spring_b: if name == "quiet" { 0.5 } else { 1. },
                rate_b: if name == "quiet" { 0.5 } else { 2. },
            }
            .setup(kick);
            (s, if name == "quiet" { 280 } else { 256 }, 32)
        }
        "veto" => {
            let s = Pulse {
                origin: A,
                speed: kick,
                flight: 1,
                z: 1.,
                rate: 2.,
                spring: 0.125,
                drag: 0.0625,
                cap: 2.,
            }
            .setup()?;
            (s, 128, 14)
        }
        "narrow" => {
            let s = Pulse {
                origin: A,
                speed: 3. * kick,
                flight: 8,
                z: 0.25,
                rate: 0.5,
                spring: 0.125,
                drag: 0.0625,
                cap: 2.,
            }
            .setup()?;
            (s, 1024, 56)
        }
        "both" | "unequal" => {
            let mut s = loaded(8., 3);
            s.heads[2] = s.heads[A];
            if name == "unequal" {
                s.lengths[1] += 64
            }
            (s, 0, 6)
        }
        "elastic" => {
            let mut s = loaded(8., 3);
            s.materials[B].limit = 256.;
            s.materials[B].rate = 0.;
            (s, 0, 6)
        }
        _ => return Err("unknown preparation"),
    };
    Ok(Case { setup, cut, time })
}
