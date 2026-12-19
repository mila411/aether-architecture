//! Shared light sources and material parameters. The receivers do not
//! participate in writing the sheet. See ../docs/notes/PLASTICITY.md.
use super::medium;
use aether_optics::{
    Compaction, ElasticSheet, HeatBath, ThermalFeedback, ThermalFluctuations, Viscoplasticity,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub type Sheet = ElasticSheet<2>;

pub const SETTINGS: &str = "[--shots N] [--side a|b|broad|split|alternate|ab|ba] [--spot] [--work W] \
[--period T] [--eta V] [--surface H] [--passive] [--no-expansion] \
[--constant-modulus] [--constant-viscosity] [--relax T | --transverse T] [--lambda R] [--noise K --seed S] \
[--elastic | --tau T --yield Y] [--compact [--onset C] [--limit L] [--time T]] \
[--grid] [--refine] [--wait T ...]";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    A,
    B,
    Broad,
    Split,
    Alternate,
    AB,
    BA,
}

#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub shots: usize,
    pub side: Side,
    pub spot: bool,
    pub work: f64,
    pub period: f64,
    pub eta: f64,
    pub surface: f64,
    pub feedback: ThermalFeedback,
    pub relaxation: f64,
    pub transverse: Option<f64>,
    pub lambda_ratio: f64,
    pub noise: ThermalFluctuations,
    pub scale: usize,
    pub dt: f64,
    pub elastic: bool,
    pub law: Viscoplasticity,
    pub compact: bool,
    pub compression: Compaction,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            shots: 1,
            side: Side::A,
            spot: false,
            work: medium::WORK,
            period: 8.,
            eta: 0.16,
            surface: 0.002,
            feedback: medium::ACTIVE,
            relaxation: 0.,
            transverse: None,
            lambda_ratio: 1.,
            noise: ThermalFluctuations::default(),
            scale: 1,
            dt: 0.08,
            elastic: false,
            law: Viscoplasticity::maxwell(4.),
            compact: false,
            compression: Compaction {
                time: 4.,
                yield_compression: 0.0002,
                limit: 0.12,
            },
        }
    }
}

impl Setup {
    pub fn option(
        &mut self,
        flag: &str,
        args: &mut impl Iterator<Item = String>,
        waits: &mut Vec<f64>,
    ) -> Result<()> {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--shots" => self.shots = value()?.parse()?,
            "--side" => {
                self.side = match value()?.as_str() {
                    "a" => Side::A,
                    "b" => Side::B,
                    "broad" => Side::Broad,
                    "split" => Side::Split,
                    "alternate" => Side::Alternate,
                    "ab" => Side::AB,
                    "ba" => Side::BA,
                    _ => return Err("unknown writing side".into()),
                }
            }
            "--spot" => self.spot = true,
            "--work" => self.work = value()?.parse()?,
            "--period" => self.period = value()?.parse()?,
            "--eta" => self.eta = value()?.parse()?,
            "--surface" => self.surface = value()?.parse()?,
            "--passive" => self.feedback = ThermalFeedback::default(),
            "--no-expansion" => self.feedback.expansion = 0.,
            "--constant-modulus" => self.feedback.modulus_slope = 0.,
            "--constant-viscosity" => self.feedback.viscosity_slope = 0.,
            "--relax" => self.relaxation = value()?.parse()?,
            "--transverse" => self.transverse = Some(value()?.parse()?),
            "--lambda" => self.lambda_ratio = value()?.parse()?,
            "--noise" => self.noise.boltzmann = value()?.parse()?,
            "--seed" => self.noise.seed = value()?.parse()?,
            "--elastic" => self.elastic = true,
            "--tau" => self.law.shear_time = value()?.parse()?,
            "--yield" => self.law.yield_strain = value()?.parse()?,
            "--compact" => self.compact = true,
            "--onset" => self.compression.yield_compression = value()?.parse()?,
            "--limit" => self.compression.limit = value()?.parse()?,
            "--time" => self.compression.time = value()?.parse()?,
            "--wait" => waits.push(value()?.parse()?),
            "--grid" if self.scale < 4 => {
                self.scale *= 2;
                self.dt *= 0.5;
            }
            "--refine" => self.dt *= 0.5,
            _ => return Err(format!("unknown option {flag}").into()),
        }
        Ok(())
    }

    pub fn ticks(self, time: f64) -> Result<usize> {
        let n = (time / self.dt).round() as usize;
        if !(0.0..=7200.).contains(&time) || (time - n as f64 * self.dt).abs() > 1e-9 {
            return Err("expected a whole number of steps in [0,7200]".into());
        }
        Ok(n)
    }

    pub fn schedule(self, mut waits: Vec<f64>) -> Result<Vec<usize>> {
        let defaults = Self::default();
        if (self.elastic && (self.law != defaults.law || self.compact))
            || (!self.compact && self.compression != defaults.compression)
            || (self.transverse.is_some() && self.relaxation != 0.)
        {
            return Err("incompatible elastic or compression settings".into());
        }
        if (matches!(self.side, Side::AB | Side::BA) && !self.shots.is_multiple_of(2))
            || (self.side == Side::Broad && self.spot)
            || self.shots > 512
            || self.dt * (self.scale as f64) < 0.01
            || !(self.work > 0. && self.work.is_finite())
            || self.ticks(self.period)? == 0
            || waits.len() > 128
        {
            return Err("invalid writing schedule".into());
        }
        self.ticks(self.shots.saturating_sub(1) as f64 * self.period)?;
        if waits.is_empty() {
            waits.push(8.);
        }
        let mut ticks = waits
            .into_iter()
            .map(|t| self.ticks(t))
            .collect::<Result<Vec<_>>>()?;
        ticks.sort_unstable();
        ticks.dedup();
        Ok(ticks)
    }

    pub fn sheet(self) -> Result<Sheet> {
        self.medium()
    }

    pub fn medium<const N: usize>(self) -> Result<ElasticSheet<N>> {
        let s = self.scale as f64;
        let feedback = self.feedback;
        let bath = HeatBath {
            surface: self.surface,
            ..Default::default()
        };
        let mut sheet = if self.eta == 0.16 && self.relaxation == 0. && self.lambda_ratio == 1. {
            medium::sheet(feedback, self.scale, self.dt, 0.05, bath, false)?
        } else {
            medium::sheet_with_lambda(
                feedback,
                self.scale,
                self.dt,
                0.05,
                bath,
                false,
                (
                    medium::Rheology {
                        mechanical: self.eta,
                        relaxation: self.relaxation,
                    },
                    self.lambda_ratio,
                ),
            )?
        };
        if let Some(time) = self.transverse {
            sheet = sheet.with_transverse_flow(time * s)?;
        }
        if !self.elastic {
            let mut law = self.law;
            law.shear_time *= s;
            if self.compact {
                law.compaction = Some(Compaction {
                    time: self.compression.time * s,
                    ..self.compression
                });
            }
            sheet = sheet.with_viscoplasticity(law)?;
        }
        Ok(sheet
            .with_thermal_fluctuations(self.noise)?
            .with_two_stage_integrator()?)
    }

    pub fn weights(self, shot: usize) -> [f64; 2] {
        match self.side {
            Side::Split => [0.5; 2],
            Side::A | Side::Broad => [1., 0.],
            Side::B => [0., 1.],
            Side::Alternate if shot.is_multiple_of(2) => [1., 0.],
            Side::Alternate => [0., 1.],
            Side::AB | Side::BA if (self.side == Side::AB) == (shot < self.shots / 2) => [1., 0.],
            Side::AB | Side::BA => [0., 1.],
        }
    }

    pub fn profile(self, i: usize, [x, y]: [usize; 2]) -> f64 {
        let s = self.scale as f64;
        let (x, y) = (x as f64 / s, y as f64 / s);
        if self.spot {
            medium::traffic(i, x, y)
        } else {
            beam(x, y, (self.side != Side::Broad).then_some(i))
        }
    }

    pub fn write(self, sheet: &mut Sheet, shot: usize) -> Result<()> {
        let s = self.scale as f64;
        for (i, f) in self.weights(shot).into_iter().enumerate() {
            if f > 0. {
                sheet.kick_with_work(i, f * self.work * s * s, |p| self.profile(i, p))?;
            }
        }
        Ok(())
    }

    /// Advance a single uninterrupted history. Inspection gets a read-only
    /// view, so changing the wait list cannot perturb any other observation.
    pub fn run(
        self,
        waits: &[usize],
        mut inspect: impl FnMut(&Sheet, usize) -> Result<()>,
    ) -> Result<()> {
        let mut sheet = self.sheet()?;
        let ticks = self.ticks(self.period)?;
        for i in 0..self.shots {
            if i > 0 {
                for _ in 0..ticks {
                    sheet.advance()?;
                }
            }
            self.write(&mut sheet, i)?;
        }
        let mut last = 0;
        for &t in waits {
            for _ in last..t {
                sheet.advance()?;
            }
            inspect(&sheet, t)?;
            last = t;
        }
        Ok(())
    }
}

// Compact longitudinal support. No point at or past x=6 is excited
// directly. The broad read pulse has no preference between the two sides.
pub fn beam(x: f64, y: f64, side: Option<usize>) -> f64 {
    if !(0.0..6.).contains(&x) {
        return 0.;
    }
    let envelope = (std::f64::consts::PI * x / 6.).sin().powi(2);
    let focus = side.map_or(1., |i| (-0.5 * ((y - medium::Y[i]) / 1.9).powi(2)).exp());
    medium::probe(x) * envelope * focus
}
