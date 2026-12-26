//! The laboratory turns an optical trajectory into a sequence of
//! positions. The observer in arc.rs receives only the retained rows.
use super::{compose, frames, Material, Pair, Rays, Result};
use crate::{
    arc::View,
    experiment::CARRIAGE,
    eye::Pose,
    source::{Source, Stroke},
};

#[derive(Clone, Copy, Debug)]
pub enum Sampling {
    All,
    Gaps,
    Motion,
}

#[derive(Clone, Copy, Debug)]
pub struct Curve {
    pub sampling: Sampling,
    pub n: usize,
    pub span: usize,
    pub decimals: u32,
    /// The observer gets the scaled positions without the scale.
    pub scale: Pair,
}

impl Default for Curve {
    fn default() -> Self {
        Self {
            sampling: Sampling::Motion,
            n: 1024,
            span: 5,
            decimals: 16,
            scale: Pair(1., 1.),
        }
    }
}

impl Curve {
    pub fn expose(self, rig: &str, drift: f64) -> Result<Vec<View>> {
        let m = Material { drift, ..CARRIAGE };
        if self.decimals > 16
            || !(0.125..=8.).contains(&self.scale.0)
            || !(0.125..=8.).contains(&self.scale.1)
        {
            return Err("invalid precision or scale");
        }
        // Return to the original Whorl mounting without an extra
        // rotation on either launch. Only the first stroke is mirrored.
        let past = match rig {
            "closed" | "closed-minus" | "clipped" | "level" | "reversed" => Some(Source {
                stroke: match rig {
                    "clipped" => Stroke::Clipped,
                    "level" => Stroke::Level,
                    "reversed" => Stroke::Reversed,
                    _ => Stroke::Closed,
                },
                past: if rig == "closed-minus" {
                    aether_whorl::light::Past::Negative
                } else {
                    aether_whorl::light::Past::Positive
                },
                ..Source::LEVEL
            }),
            _ => None,
        };
        if let Some(source) = past {
            return self.trace(&source.prepare(512)?, m);
        }
        if rig == "replay" {
            let (still, score) = compose(m, 0.713, self.n)?;
            return self.trace(&score, still);
        }
        let (m, turn, taper) = match rig {
            "moving" => (m, 0.713, 0.),
            "twin" => (m.stationary_twin()?, 0.713, 0.),
            "taper" => (m, 0.713, 1e-8),
            "ramp" => (m, 0.713, 0.03),
            "crossed" => (m, 0., 0.),
            _ => return Err("unknown source"),
        };
        self.trace(&Source::calibration(512, 1., taper, turn)?, m)
    }

    fn trace(self, light: &dyn Rays, m: Material) -> Result<Vec<View>> {
        let mut out = vec![];
        let mut previous: Option<Pose> = None;
        let mut skip = 0;
        let factor = 10f64.powi(self.decimals as i32);
        frames(light, m, self.n, self.span, |f| {
            let pose = Pose {
                x: f.motion.x,
                angle: f.motion.angle,
            };
            match self.sampling {
                Sampling::All => (),
                Sampling::Gaps => {
                    if skip > 0 {
                        skip -= 1;
                        return Ok(());
                    }
                    skip = [1, 3, 2, 5, 2, 1, 4][out.len() % 7] - 1;
                }
                Sampling::Motion => {
                    if let Some(p) = previous {
                        let dist = (p.angle - pose.angle).norm2()
                            + (p.x[0] - pose.x[0]).norm2()
                            + (p.x[1] - pose.x[1]).norm2();
                        if dist < 1e-6 {
                            return Ok(());
                        }
                    }
                }
            }
            previous = Some(pose);
            let Pair(x, y) = f.motion.stretch;
            let v = View {
                pose,
                stretch: Pair(x * self.scale.0, y * self.scale.1),
            };
            out.push(View::from_values(
                v.values().map(|x| (x * factor).round() / factor),
            )?);
            Ok(())
        })?;
        Ok(out)
    }
}
