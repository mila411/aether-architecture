//! Reproducible bench preparations shared by the local and process experiments.
//! Neither source labels nor masks are available to the physical update.
use crate::*;

pub const MID: usize = 48;
pub const SIZE: usize = 2 * MID;
pub const WEST: usize = MID - 16;
pub const EAST: usize = MID + 16;

pub const CASES: &[&str] = &[
    "pair",
    "west",
    "east",
    "neither",
    "solo",
    "bright",
    "thermal",
    "match",
    "reverse",
    "back",
    "opposed",
    "late",
    "early",
    "slow",
    "pass",
    "parked",
    "stock",
    "warm",
    "substitute",
    "unlit",
    "stagger",
    "cold",
];

pub fn prepare(name: &str) -> Sheet {
    assert!(CASES.contains(&name));
    let hops = if name == "slow" { 2 } else { 8 };
    let capture = match name {
        "thermal" => Capture::Mix(0.),
        "match" => Capture::Matched(0.5),
        "reverse" => Capture::Mix(-0.5),
        "pass" => Capture::Pass,
        _ => Capture::Mix(0.5),
    };
    let mut s = Sheet::new(
        SIZE,
        Law {
            hops,
            capture,
            ..Law::default()
        },
        0,
    );
    for i in [WEST, EAST] {
        let j = if name == "stagger" && i == EAST {
            i + 1
        } else {
            i
        };
        if matches!(name, "substitute" | "unlit") {
            s.stream[RESOLUTION * j] = Flow { right: 1, left: 1 };
        } else {
            s.sites[j].loose = DOSE;
            if name == "warm" {
                s.sites[j].heat = s.law().foam.quantum
            }
        }
    }
    if matches!(name, "parked" | "stock") {
        s.sites[MID].loose = DOSE;
    }
    s
}

pub fn input(name: &str, i: usize, t: usize) -> (Beam, bool) {
    let east = EAST + usize::from(name == "stagger");
    if i != WEST && i != east {
        return (Beam::OFF, true);
    }
    let west = i == WEST;
    let lag = match (name, west) {
        ("late", false) | ("early", true) => 1,
        _ => 0,
    };
    if t != lag {
        return (Beam::OFF, true);
    }
    let on = match name {
        "west" | "parked" => west,
        "east" => !west,
        "neither" | "bright" | "stock" => false,
        _ => true,
    };
    let power = match name {
        "unlit" => 0.,
        "solo" if !west => 0.,
        "bright" | "stock" => 6.,
        _ => 4.,
    };
    (
        Beam::new(H * power, name == "back" || (name == "opposed" && !west)),
        on,
    )
}

/// Optical bench for the separation experiment. A bit only sets the
/// initial loose mass. The drive has the same strength at every position.
#[derive(Clone, Copy)]
pub struct Comb {
    pub pitch: usize,
    pub amplitude: f64,
    pub spread: f64,
    pub sine: f64,
    pub missing: Option<usize>,
}
impl Comb {
    pub const fn clear(pitch: usize) -> Self {
        Self {
            pitch,
            amplitude: 4.,
            spread: 0.,
            sine: 0.5,
            missing: None,
        }
    }
    pub fn sheet(self, word: &[bool]) -> Sheet {
        assert!(self.pitch >= 4 && self.pitch % 4 == 0 && word.len() >= 2);
        let mut law = Law {
            hops: 8,
            capture: Capture::Mix(self.sine),
            ..Law::default()
        };
        law.foam.spread = self.spread;
        let mut s = Sheet::new(word.len() * self.pitch, law, 0);
        for (j, &bit) in word.iter().enumerate() {
            if bit {
                s.sites[j * self.pitch].loose = DOSE;
            }
        }
        s
    }
    pub fn pulse(self, i: usize) -> (Beam, bool) {
        let lit = i % self.pitch == 0 && self.missing != Some(i / self.pitch);
        (
            if lit {
                Beam::new(H * self.amplitude, false)
            } else {
                Beam::OFF
            },
            true,
        )
    }
    pub fn interval(self) -> usize {
        self.pitch / 4
    }
}
