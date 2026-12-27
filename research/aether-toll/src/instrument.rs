//! The sources are prepared outside the receiver. A query is a paid
//! pulse launched alongside the writing light, on a longer guide.
use crate::{
    contact::{Material, Motion},
    lab::Pulse,
    loopback::{End, Mount},
    width, Line, Result,
};

pub const ROUND: f64 = 4.;
pub const WRITE: f64 = 7. / 16.;

pub fn repeat() -> Mount {
    Mount {
        law: Material {
            side: 2.,
            ..Material::default()
        },
        length: 2.,
        end: End::Load(1. / 7.),
    }
}
pub fn alarm() -> Mount {
    Mount {
        end: End::Load(1. / 16.),
        ..repeat()
    }
}
pub fn cavity() -> Mount {
    Mount {
        law: Material {
            side: 0.5,
            ..Material::default()
        },
        length: ROUND / 2.,
        end: End::Clamp,
    }
}

/// Observation cut shared by both run modes and the independent audit.
pub const TWIN_HORIZON: usize = 128;

/// Two launch states with the same energy, separated by the sign of velocity.
/// They share every port and boundary after launch.
pub fn twins(toward_die: bool) -> (Mount, Motion, Pulse) {
    let law = Material {
        mass: 1. / 64.,
        throw: 1. / 128.,
        side: 2.,
        ..Material::default()
    };
    let spec = Mount {
        law,
        length: 2.,
        end: End::Load(31.),
    };
    let initial = Motion {
        x: 3. / 512.,
        v: if toward_die { 4. } else { -4. },
    };
    (spec, initial, Pulse::new(0., 1. / 64., -8.))
}

pub const WORDS: [&str; 3] = ["++", "-+", "--"];
pub fn prepare(word: &str, gain: f64) -> Result<[Pulse; 2]> {
    let sign = |s| match s {
        b'+' => Ok(gain),
        b'-' => Ok(-gain),
        _ => Err("use a signed pair"),
    };
    let &[a, b] = word.as_bytes() else {
        return Err("use a signed pair");
    };
    if !(0.0..=2.).contains(&gain) {
        return Err("invalid writing light");
    }
    Ok([
        Pulse::new(0., 0.125, sign(a)?),
        Pulse::new(0.125, 0.125, sign(b)?),
    ])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe {
    pub phase: f64,
    pub span: f64,
    pub amplitude: f64,
}
impl Probe {
    pub const fn new(phase: f64, span: f64, amplitude: f64) -> Self {
        Self {
            phase,
            span,
            amplitude,
        }
    }
    pub const fn fixed(phase: f64) -> Self {
        Self::new(phase, 0.375, 23. / 128.)
    }
    pub fn light(self, lap: usize) -> Pulse {
        Pulse::new(lap as f64 * ROUND + self.phase, self.span, self.amplitude)
    }
}

/// A paid train at one phase followed by a final probe at a chosen phase.
/// The source supplies the schedule. It sees no return or collision count.
/// The listener is connected only for the final lap.
pub fn touch(
    n: usize,
    word: &str,
    prior: usize,
    phase: f64,
    mut observe: impl FnMut(crate::observer::Light) -> Result<()>,
) -> Result<()> {
    let h = width(n)?;
    if prior > 32 {
        return Err("use at most 32 previous questions");
    }
    let last = Probe::new(phase, 0.25, 1. / 32.).light(0);
    last.validate(n, ROUND)?;
    let old = Probe::new(0.375, 0.25, 1. / 32.).light(0);
    let lamps = prepare(word, WRITE)?;
    let mut cell = cavity().make(n)?;
    for lap in 0..=prior + 1 {
        for i in 0..4 * n {
            let t = i as f64 * h;
            let a = if lap == 0 {
                lamps[0].at(t) + lamps[1].at(t)
            } else if lap <= prior {
                old.at(t)
            } else {
                last.at(t)
            };
            let s = cell.step(a)?;
            if lap == prior + 1 {
                observe(crate::observer::Light {
                    sent: a,
                    back: s.step.out[0],
                })?;
            }
        }
    }
    Ok(())
}

/// A physical launch delay built of ordinary one-way segments. It carries
/// light only. A caller may keep stepping after either supply goes dark.
pub struct Road {
    segments: Vec<Line<1>>,
}
impl Road {
    pub fn new(n: usize, length: f64) -> Result<Self> {
        let h = width(n)?;
        if !((h..=64.).contains(&length) && (length / h).fract() == 0.) {
            return Err("unresolved inquiry road");
        }
        let mut left = length;
        let mut segments = vec![];
        while left > 0. {
            let span = left.min(8.);
            segments.push(Line::new(n, span)?);
            left -= span;
        }
        Ok(Self { segments })
    }
    pub fn send(&mut self, mut light: f64) -> f64 {
        for segment in &mut self.segments {
            let [back] = segment.arriving();
            segment.send([light]);
            light = back;
        }
        light
    }
    pub fn energy(&self) -> f64 {
        self.segments.iter().map(Line::energy).sum()
    }
}

/// A launcher only. It cannot see the returning wave, the mass, or a strike.
pub fn feed(
    n: usize,
    word: &str,
    delay: f64,
    mut emit: impl FnMut(f64) -> Result<()>,
) -> Result<()> {
    let h = width(n)?;
    let mut road = Road::new(n, delay)?;
    if !(ROUND..=60.).contains(&delay) {
        return Err("use a delay from 4 to 60");
    }
    let write = prepare(word, WRITE)?;
    let query = Probe::fixed(0.).light(0);
    query.validate(n, 1.)?;
    for j in 0..((delay + 2. * ROUND) * n as f64) as usize {
        let t = j as f64 * h;
        let near = write[0].at(t) + write[1].at(t);
        let far = road.send(query.at(t));
        emit(near + far)?;
    }
    if road.energy() != 0. {
        return Err("remaining illumination on the source road");
    }
    Ok(())
}
