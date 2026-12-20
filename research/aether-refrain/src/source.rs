//! External preparations of light. Only the two amplitudes cross into the medium.
use aether_refrain::{Light, Material, Medium};

pub const GAP: usize = 6;
pub const WAIT: usize = 320;
/// Include both flight paths. The final in-flight field stays with the parent.
pub const HANDOFF: usize = GAP + 2 + WAIT + 1;
pub const LEVEL: f64 = 0.125;
pub const SAMPLES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Example {
    Single,
    Opposed,
    Aligned,
    Faint,
}
pub const EXAMPLES: [Example; 4] = [
    Example::Single,
    Example::Opposed,
    Example::Aligned,
    Example::Faint,
];

impl Example {
    pub fn name(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Opposed => "opposed",
            Self::Aligned => "aligned",
            Self::Faint => "faint",
        }
    }

    pub fn pulses(self, setup: Setup) -> [f64; 3] {
        let share = if self == Self::Faint {
            setup.x_share
        } else {
            0.5
        };
        let ratio = match self {
            Self::Single => 0.,
            Self::Opposed => -setup.ratio,
            _ => setup.ratio,
        };
        let first = (2. * (1. - share) / (1. + ratio * ratio)).sqrt();
        [(2. * share).sqrt(), first, ratio * first]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Setup {
    pub material: Material,
    pub ratio: f64,
    pub x_share: f64,
}

impl Setup {
    pub fn pilot() -> Self {
        Self {
            material: Material::default(),
            ratio: 1.,
            x_share: 0.94,
        }
    }
}

/// The laboratory can stretch the example or flip its orientation. There are
/// no optical switches. These are incident samples for the two external ports.
pub fn exposure([x, a, b]: [f64; 3], gap: usize, wait: usize) -> impl Iterator<Item = Light> {
    (0..gap + 2 + wait).map(move |k| Light {
        x: if k == 0 { x } else { 0. },
        y: if k == gap {
            a
        } else if k == gap + 1 {
            b
        } else {
            0.
        },
    })
}

pub fn prepare(setup: Setup, example: Example) -> Medium {
    let mut air = Medium::new(setup.material).unwrap();
    for u in exposure(example.pulses(setup), GAP, WAIT) {
        air.step(u).unwrap();
    }
    air
}

pub fn sample(word: &str, k: usize, level: f64) -> Light {
    Light {
        x: if word.as_bytes().get(k) == Some(&b'1') {
            level
        } else {
            0.
        },
        y: 0.,
    }
}

// Frozen on the short examples in docs/refrain/FOLLOWUP.md.
pub const EYE: f64 = 8.03182696315822e-5;
impl Setup {
    pub fn selected() -> Self {
        Self {
            material: Material {
                loss: 0.08,
                response: 12.,
                exchange: 0.75,
                ..Material::default()
            },
            ratio: 1.30,
            x_share: 0.97,
        }
    }
}

// Frozen on the original short examples after optical transfer.
pub const FROZEN_ENERGY: f64 = 32.;
pub const FROZEN_SHARE: f64 = 0.125;
pub const STUDENT_EYE: f64 = 5.22945460734313e-5;
pub const SECOND_EYE: f64 = 2.04634497559503e-6;
pub const FIRST_GUESS: f64 = 4.50484409737899e-5;

/// Keep the length of the exposure independent of the interval.
pub fn interval(gap: usize, invert: bool) -> Result<impl Iterator<Item = Light>, &'static str> {
    let length = HANDOFF - 1;
    if !(1..=length - 2).contains(&gap) {
        return Err("gap outside the exposure");
    }
    Ok(exposure(
        [1., if invert { -1. } else { 1. }, 0.],
        gap,
        length - gap - 2,
    ))
}

/// An unbroken train with a single tail. The odd stride visits every
/// eight-bit word once. Neither the material nor the eye sees the grouping.
pub fn train(reverse: bool) -> Vec<Light> {
    let mut stream = Vec::with_capacity(256 * 8 + SAMPLES);
    for i in 0..256 {
        let j = if reverse { 255 - i } else { i };
        let word = (73 * j + 58) % 256;
        for bit in (0..8).rev() {
            stream.push(Light {
                x: if word & (1 << bit) == 0 { 0. } else { LEVEL },
                y: 0.,
            });
        }
    }
    stream.extend([Light::DARK; SAMPLES]);
    stream
}
