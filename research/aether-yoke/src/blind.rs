//! Two prepared sliding contacts. Only the preparation solves an inverse
//! problem. Replay receives an ordinary finite input tape and no target.
use crate::{
    joint::{Bearing, Joint},
    Result, SOFT,
};
use std::f64::consts::FRAC_PI_4;

pub const TEST: f64 = 0.5;
pub const PILOT: f64 = 0.125;
const TARGET: f64 = 0.25;
const PLATEAU: f64 = 0.5;
pub const TEETH: usize = 32;
const LENGTH: f64 = 0.125;
const GRAIN: f64 = 1e10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    Plus,
    Minus,
    Fresh,
    Lock,
}

pub const SEEDS: [Seed; 4] = [Seed::Plus, Seed::Minus, Seed::Fresh, Seed::Lock];

impl Seed {
    pub fn name(self) -> &'static str {
        match self {
            Self::Plus => "plus",
            Self::Minus => "minus",
            Self::Fresh => "fresh",
            Self::Lock => "lock",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        SEEDS
            .into_iter()
            .find(|a| a.name() == s)
            .ok_or("unknown slider preparation")
    }
    // The homing flashes reach the free joint before it is attached
    // to the soft slide. Their two outgoing waves are terminated.
    fn start(self) -> Result<(Joint, f64)> {
        let bearing = match self {
            Self::Lock => Bearing::Locked(FRAC_PI_4),
            _ => Bearing::Free {
                inertia: 0.125,
                drag: 0.08,
            },
        };
        let mut joint = bearing.start()?;
        let a = match self {
            Self::Plus => 0.125,
            Self::Minus => -0.125,
            _ => 0.,
        };
        for _ in 0..32 {
            joint.scatter([[a, 0., 0.]; 2], 1. / 64.)?;
        }
        if joint.kinetic() > 1e-24 {
            return Err("unbalanced preparation");
        }
        Ok((joint, a * a))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Load {
    pub width: f64,
    pub pump: f64,
}
#[derive(Clone, Debug)]
pub struct Tape {
    loads: Vec<Load>,
}
impl Tape {
    pub fn loads(&self) -> &[Load] {
        &self.loads
    }
}
fn beam(g: f64) -> [[f64; 3]; 2] {
    [[TEST * g, 0., 0.], [0.; 3]]
}

/// Solve for *incident* strips. The hidden pump always contributes
/// positive power. Add the same ordinary tail up to a fixed launch width.
pub fn prepare(seed: Seed, n: usize) -> Result<Tape> {
    if !n.is_power_of_two() || !(32..=4096).contains(&n) {
        return Err("unsupported optical mesh");
    }
    let (mut joint, _) = seed.start()?;
    let du = 1. / n as f64;
    let mut q = 0.;
    let mut z = 0.;
    let mut loads = Vec::new();
    for _ in 0..9 * n / 16 {
        let value = |g: f64| -> Result<f64> {
            let mut j = joint;
            Ok(j.scatter(beam(g), du)?.out[1][0])
        };
        let (mut lo, mut hi) = (0.25, 0.875);
        if !(value(lo)? < TARGET && value(hi)? > TARGET) {
            return Err("output outside the chosen bracket");
        }
        for _ in 0..50 {
            let mid = (lo + hi) / 2.;
            if value(mid)? < TARGET {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let g = (lo + hi) / 2.;
        let width = du * g;
        let dz = du - width;
        let force = SOFT.stiffness * (z + dz * 0.5) + SOFT.drag * dz / (width + 0.5 * dz);
        let pump = force / g - TEST * TEST - PILOT * PILOT;
        if !(pump > 0. && pump < 32.) {
            return Err("unphysical hidden load");
        }
        loads.push(Load { width, pump });
        joint.scatter(beam(g), du)?;
        q += width;
        z += dz;
    }
    extend(loads, q, n)
}

/// A second preparation. Follow the continuous equations with the
/// prescribed end displacement eliminated. No chord or joint solver
/// enters this integration. Average pump energy over incident width.
pub fn smooth(seed: Seed, n: usize) -> Result<Tape> {
    if !n.is_power_of_two() || !(32..=4096).contains(&n) {
        return Err("unsupported optical mesh");
    }
    let offset = match seed {
        Seed::Plus => 0.125,
        Seed::Minus => -0.125,
        _ => return Err("expected plus or minus"),
    };
    // State (angle, angular velocity, incident width, pump energy).
    let rate = |u: f64, [theta, omega, q, _]: [f64; 4]| {
        let y = offset + TARGET * u;
        let sine = (2. * theta).sin();
        let g = (TARGET - omega * y / theta.tan()) / (TEST * sine);
        let load = SOFT.stiffness * (u - q) + 2. * SOFT.drag * (1. - g) / (1. + g);
        [
            omega,
            (-2. * TARGET * y / sine - 0.08 * omega) / 0.125,
            g,
            load - g * (TEST * TEST + PILOT * PILOT),
        ]
    };
    let mut state = [FRAC_PI_4, 0., 0., 0.];
    let mut loads = Vec::new();
    let h = 1. / n as f64;
    for j in 0..9 * n / 16 {
        let u = j as f64 * h;
        let at = |k: [f64; 4], step: f64| std::array::from_fn(|i| state[i] + step * k[i]);
        let a = rate(u, state);
        let b = rate(u + 0.5 * h, at(a, 0.5 * h));
        let c = rate(u + 0.5 * h, at(b, 0.5 * h));
        let d = rate(u + h, at(c, h));
        let next = at(
            std::array::from_fn(|i| a[i] + 2. * b[i] + 2. * c[i] + d[i]),
            h / 6.,
        );
        let width = next[2] - state[2];
        let pump = (next[3] - state[3]) / width;
        if !(width > 0. && width < h && pump > 0. && pump < 32.) {
            return Err("continuous tape exceeded the apparatus");
        }
        loads.push(Load { width, pump });
        state = next;
    }
    extend(loads, state[2], n)
}

fn extend(mut loads: Vec<Load>, q: f64, n: usize) -> Result<Tape> {
    if q >= PLATEAU {
        return Err("source exhausted before the observation");
    }
    let h = PLATEAU - q;
    let m = (h * n as f64).ceil() as usize;
    loads.extend(vec![
        Load {
            width: h / m as f64,
            pump: 0.
        };
        m
    ]);
    Ok(Tape { loads })
}

/// A matched absorber punches a row whenever its own displacement
/// advances by one tooth. There is no column for laboratory time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tooth {
    pub position: f64,
    pub dose: f64,
    pub pilot: f64,
    pub pilot_dose: f64,
}
impl Tooth {
    fn advance(&mut self, dt: f64, v: f64, w: f64) {
        self.position += dt * v;
        self.dose += dt * v * v;
        self.pilot += dt * w;
        self.pilot_dose += dt * w * w;
    }
}
#[derive(Clone, Debug)]
pub struct Replay {
    pub teeth: Vec<Tooth>,
    pub preparation: f64,
    pub pump: f64,
    pub field_error: f64,
    pub after_error: f64,
    /// The following four quantities are measured at the last tooth.
    pub duration: f64,
    pub flight: f64,
    pub angle: f64,
    pub outgoing: f64,
    /// Costs for the entire finite launch, including the tail.
    pub slide: f64,
    pub bearing: f64,
    pub light: [f64; 2],
    pub reference: f64,
    pub dump: f64,
    pub residual: f64,
}

impl Tape {
    /// Replay the same mechanical pressures. Subdivision does not
    /// redesign the tape. The pilot still costs power when hidden.
    pub fn replay(&self, seed: Seed, sub: usize) -> Result<Replay> {
        self.illuminate(seed, sub, PILOT)
    }

    /// Physically remove the pilot, holding the pump tape fixed.
    pub fn unlit(&self, seed: Seed, sub: usize) -> Result<Replay> {
        self.illuminate(seed, sub, 0.)
    }

    fn illuminate(&self, seed: Seed, sub: usize, pilot: f64) -> Result<Replay> {
        if ![1, 2, 4, 8].contains(&sub) {
            return Err("invalid subdivision");
        }
        let (mut joint, preparation) = seed.start()?;
        let mut fold = SOFT.mount(0.)?;
        let mut sample = Tooth::default();
        let mut teeth = vec![sample];
        let (mut duration, mut flight, mut angle, mut outgoing) = (0., 0., 0., 0.);
        let (mut field_error, mut after_error) = (0_f64, 0_f64);
        let (mut pump, mut reference, mut dump, mut time) = (0., 0., 0., 0.);
        let mut light = [0.; 2];
        for load in &self.loads {
            let dq = load.width / sub as f64;
            for _ in 0..sub {
                let p = fold.scatter(dq, TEST * TEST + pilot * pilot + load.pump)?;
                let du = dq / p.gain;
                let before = joint.angle();
                let f = joint.scatter(beam(p.gain), du)?;
                let v = f.out[1][0];
                let w = pilot * p.gain;
                pump += load.pump * dq;
                dump += load.pump * dq * p.gain;
                reference += w * w * du;
                for (l, r) in light.iter_mut().zip(f.out) {
                    *l += r[0] * r[0] * du;
                }
                if teeth.len() <= TEETH {
                    if v <= 0. {
                        return Err("contact stopped before last tooth");
                    }
                    field_error = field_error.max((v - TARGET).abs());
                    while teeth.len() <= TEETH {
                        let goal = LENGTH * teeth.len() as f64 / TEETH as f64;
                        let part = (goal - sample.position) / v;
                        if part > du {
                            break;
                        }
                        let mut here = sample;
                        here.advance(part, v, w);
                        teeth.push(here);
                        if teeth.len() == TEETH + 1 {
                            duration = time + part;
                            flight = p.before + part * (1. - p.gain);
                            angle = before + (joint.angle() - before) * part / du;
                            outgoing = goal / (TEST * (duration - flight));
                        }
                    }
                } else {
                    after_error = after_error.max((v - TARGET).abs());
                }
                time += du;
                sample.advance(du, v, w);
            }
        }
        let slide = fold.stored() + fold.heat();
        let bearing = joint.kinetic() + joint.heat();
        let residual = PLATEAU * (TEST * TEST + pilot * pilot) + pump
            - light.iter().sum::<f64>()
            - reference
            - dump
            - slide
            - bearing;
        if !(residual.abs() < 1e-10
            && teeth.len() == TEETH + 1
            && flight >= 0.
            && duration > flight)
        {
            return Err("incomplete or unbalanced optical record");
        }
        Ok(Replay {
            teeth,
            preparation,
            pump,
            field_error,
            after_error,
            duration,
            flight,
            angle,
            outgoing,
            slide,
            bearing,
            light,
            reference,
            dump,
            residual,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    pub duration: f64,
    pub product: f64,
    pub separated: Option<(f64, f64)>,
}

/// Independent of the experiment builder. Displacement squared over
/// absorbed energy equals duration on a constant-velocity interval.
/// With nonuniform illumination this is only a lower bound.
pub fn read(teeth: &[Tooth]) -> Result<Estimate> {
    if teeth.len() != TEETH + 1 || teeth[0] != Tooth::default() {
        return Err("incomplete rack");
    }
    let mut duration = 0.;
    let with_reference = teeth[1].pilot > 0.;
    for (k, p) in teeth.windows(2).enumerate() {
        let [a, b] = [p[0], p[1]];
        let dx = b.position - a.position;
        let de = b.dose - a.dose;
        if !(dx > 0.
            && de > 0.
            && (b.position - LENGTH * (k + 1) as f64 / TEETH as f64).abs() < 1. / GRAIN
            && [b.position, b.dose, b.pilot, b.pilot_dose]
                .iter()
                .all(|x| x.is_finite())
            && (if with_reference {
                b.pilot > a.pilot && b.pilot_dose > a.pilot_dose
            } else {
                b.pilot == 0. && b.pilot_dose == 0.
            }))
        {
            return Err("invalid local record");
        }
        duration += dx * dx / de;
    }
    let last = teeth[TEETH];
    let q = last.pilot / PILOT;
    let separated = if with_reference {
        Some((duration - q, last.position / (TEST * q)))
    } else {
        None
    };
    Ok(Estimate {
        duration,
        product: last.position / (TEST * duration),
        separated,
    })
}
pub fn encode(teeth: &[Tooth], pilot: bool) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for s in teeth {
        let quant = |x: f64| (GRAIN * x).round() as i64;
        write!(out, "{} {}", quant(s.position), quant(s.dose)).unwrap();
        if pilot {
            write!(out, " {} {}", quant(s.pilot), quant(s.pilot_dose)).unwrap();
        }
        out.push('\n');
    }
    out
}
pub fn decode(input: &str) -> Result<Vec<Tooth>> {
    if input.len() > 8192 {
        return Err("rack too long");
    }
    let mut width = None;
    let mut rows = Vec::new();
    for line in input.lines() {
        let v = line
            .split_ascii_whitespace()
            .map(|s| {
                s.parse::<u64>()
                    .map(|x| x as f64 / GRAIN)
                    .map_err(|_| "invalid reading")
            })
            .collect::<Result<Vec<f64>>>()?;
        if width.is_some_and(|w| w != v.len()) {
            return Err("mixed racks");
        }
        width = Some(v.len());
        let mut t = Tooth::default();
        match v[..] {
            [x, e] => {
                t.position = x;
                t.dose = e;
            }
            [x, e, y, b] => {
                t = Tooth {
                    position: x,
                    dose: e,
                    pilot: y,
                    pilot_dose: b,
                };
            }
            _ => return Err("expected two or four readings per tooth"),
        }
        rows.push(t);
    }
    if width == Some(4) && rows.get(1).is_none_or(|t| t.pilot <= 0.) {
        return Err("missing reference signal");
    }
    read(&rows)?;
    Ok(rows)
}
