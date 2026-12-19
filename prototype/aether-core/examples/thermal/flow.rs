//! Pulse trains for measuring reaction, circulation and weak probe propagation.
use super::medium;
use aether_optics::{ElasticSheet, HeatBath, ThermalFeedback, ThermalFluctuations};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const MODES: usize = 16;
pub type Sheet = ElasticSheet<MODES>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Spot,
    Split,
    Alternate,
    Line,
    Clockwise,
    Counterclockwise,
    Ring,
}

#[derive(Clone, Copy, Debug)]
pub struct Train {
    pub scale: usize,
    pub dt: f64,
    pub shape: Shape,
    pub mirror: bool,
    pub shots: usize,
    pub period: f64,
    pub work: f64,
    pub eta: f64,
    pub surface: f64,
    pub passive: bool,
    pub no_expansion: bool,
    pub relaxation: f64,
    pub noise: ThermalFluctuations,
}

impl Default for Train {
    fn default() -> Self {
        Self {
            scale: 1,
            dt: 0.08,
            shape: Shape::Spot,
            mirror: false,
            shots: 1,
            period: 8.,
            work: medium::WORK,
            eta: 0.16,
            surface: 0.002,
            passive: false,
            no_expansion: false,
            relaxation: 0.,
            noise: ThermalFluctuations::default(),
        }
    }
}

impl Train {
    pub fn parse_option(
        &mut self,
        flag: &str,
        args: &mut impl Iterator<Item = String>,
    ) -> Result<()> {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--shape" => {
                self.shape = match value()?.as_str() {
                    "spot" => Shape::Spot,
                    "split" => Shape::Split,
                    "alternate" => Shape::Alternate,
                    "line" => Shape::Line,
                    "cw" => Shape::Clockwise,
                    "ccw" => Shape::Counterclockwise,
                    "ring" => Shape::Ring,
                    _ => return Err("unknown shape".into()),
                }
            }
            "--mirror" => self.mirror = true,
            "--shots" => self.shots = value()?.parse()?,
            "--period" => self.period = value()?.parse()?,
            "--work" => self.work = value()?.parse()?,
            "--eta" => self.eta = value()?.parse()?,
            "--surface" => self.surface = value()?.parse()?,
            "--passive" => self.passive = true,
            "--no-expansion" => self.no_expansion = true,
            "--relax" => self.relaxation = value()?.parse()?,
            "--noise" => self.noise.boltzmann = value()?.parse()?,
            "--seed" => self.noise.seed = value()?.parse()?,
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
        if !(0.0..=3600.).contains(&time) || (n as f64 * self.dt - time).abs() > 1e-9 {
            return Err("times must be in [0,3600] and resolve to whole steps".into());
        }
        Ok(n)
    }

    pub fn validate(self) -> Result<()> {
        if self.dt * (self.scale as f64) < 0.01
            || !(1..=512).contains(&self.shots)
            || ![
                self.work,
                self.eta,
                self.surface,
                self.noise.boltzmann,
                self.relaxation,
            ]
            .iter()
            .all(|x| x.is_finite() && *x >= 0.)
            || self.ticks(self.period)? == 0
        {
            return Err("invalid train settings".into());
        }
        self.ticks((self.shots - 1) as f64 * self.period)?;
        Ok(())
    }

    pub fn sheet<const N: usize>(self) -> Result<ElasticSheet<N>> {
        self.validate()?;
        let law = if self.passive {
            ThermalFeedback::default()
        } else if self.no_expansion {
            ThermalFeedback {
                expansion: 0.,
                ..medium::ACTIVE
            }
        } else {
            medium::ACTIVE
        };
        let bath = HeatBath {
            surface: self.surface,
            ..HeatBath::default()
        };
        let sheet = if self.eta == 0.16 && self.relaxation == 0. {
            medium::sheet(law, self.scale, self.dt, 0.05, bath, self.mirror)?
        } else {
            medium::sheet_with_viscosity(
                law,
                self.scale,
                self.dt,
                0.05,
                bath,
                self.mirror,
                medium::Rheology {
                    mechanical: self.eta,
                    relaxation: self.relaxation,
                },
            )?
        };
        Ok(sheet
            .with_thermal_fluctuations(self.noise)?
            .with_two_stage_integrator()?)
    }

    /// Power fractions at the bottom (A), top (B), right and left.
    /// Reversing the cycle swaps A and B and leaves the last source fixed.
    fn weights(self, index: usize) -> [f64; 4] {
        let side = match self.shape {
            Shape::Split => return [0.5, 0.5, 0., 0.],
            Shape::Alternate => index % 2,
            Shape::Ring => return [0.25; 4],
            Shape::Clockwise => [1, 2, 0, 3][index % 4],
            Shape::Counterclockwise => [0, 2, 1, 3][index % 4],
            Shape::Line | Shape::Spot => 0,
        };
        let mut fractions = [0.; 4];
        fractions[side] = 1.;
        fractions
    }

    // A particular source is never mixed into another source's mode.
    // The two traveling schedules use exactly the same slot at a given tick.
    fn mode(self, index: usize, side: usize) -> usize {
        match self.shape {
            Shape::Clockwise | Shape::Counterclockwise => index % MODES,
            Shape::Ring => 4 * (index % (MODES / 4)) + side,
            _ => 2 * (index % (MODES / 2)) + side,
        }
    }

    pub fn x(self, x: f64) -> f64 {
        if self.mirror {
            24. - x
        } else {
            x
        }
    }

    pub fn profile(self, side: usize, [x, y]: [usize; 2]) -> f64 {
        let s = self.scale as f64;
        let (x, y) = (self.x(x as f64 / s), y as f64 / s);
        if self.shape == Shape::Line {
            return medium::probe(x);
        }
        match side {
            0 | 1 => medium::traffic(side, x, y),
            2 => medium::traffic(0, x - 3., y - 3.), // (13, 7)
            3 => medium::traffic(0, x + 3., y - 3.), // (7, 7)
            _ => unreachable!("unknown emitter"),
        }
    }

    pub fn emit<const N: usize>(self, sheet: &mut ElasticSheet<N>, index: usize) -> Result<()> {
        let area = (self.scale * self.scale) as f64;
        for (side, fraction) in self.weights(index).into_iter().enumerate() {
            if fraction * self.work > 0. {
                sheet.kick_with_work(self.mode(index, side), self.work * fraction * area, |p| {
                    self.profile(side, p)
                })?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversing_the_sequence_reflects_only_the_order_of_the_sources() {
        let ccw = Train {
            shape: Shape::Counterclockwise,
            ..Default::default()
        };
        let cw = Train {
            shape: Shape::Clockwise,
            ..ccw
        };
        let ring = Train {
            shape: Shape::Ring,
            ..ccw
        };
        let centers = [[10, 4], [10, 10], [13, 7], [7, 7]];
        for (side, p) in centers.into_iter().enumerate() {
            assert_eq!(ccw.profile(side, p), 1.);
        }
        let mut work = [[0.; 4]; 3];
        for i in 0..32 {
            let [a, b, r, l] = ccw.weights(i);
            assert_eq!(cw.weights(i), [b, a, r, l]);
            if i % 4 == 3 {
                assert_eq!(ccw.weights(i), [0., 0., 0., 1.]);
            }
            for (k, t) in [ccw, cw, ring].into_iter().enumerate() {
                let w = t.weights(i);
                assert_eq!(w.iter().sum::<f64>(), 1.);
                for (side, fraction) in w.into_iter().enumerate() {
                    work[k][side] += fraction;
                    assert!(t.mode(i, side) < MODES);
                }
            }
        }
        assert_eq!(work, [[8.; 4]; 3]);
    }
}
