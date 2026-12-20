//! Two identical lines at one junction. The two reflected fields can go
//! directly to the exits, or meet once more at another balanced junction.
use super::{Chain, Exit, Light, Material, Stock};
use std::f64::consts::FRAC_1_SQRT_2 as B;

impl Light {
    pub(crate) fn validate_split(self) -> Result<Self, &'static str> {
        let split = self.mix();
        if !(0.0..=1e6).contains(&self.energy())
            || split.left.abs() > 1000.
            || split.right.abs() > 1000.
        {
            return Err("invalid incident energy");
        }
        Ok(split)
    }

    /// Balanced junction. Its own inverse apart from roundoff.
    pub fn mix(self) -> Self {
        Self {
            left: (self.left + self.right) * B,
            right: (self.left - self.right) * B,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Pair {
    arms: [Chain; 2],
    bridge: f64,
}

impl Pair {
    /// Both far ends must be closed. A bridge exchanges heat between
    /// corresponding sites once after the two longitudinal diffusion passes.
    pub fn cold(law: Material, bridge: f64) -> Result<Self, &'static str> {
        Self::from_arms([Chain::cold(law)?, Chain::cold(law)?], bridge)
    }

    pub fn from_arms(arms: [Chain; 2], bridge: f64) -> Result<Self, &'static str> {
        if arms[0].law != arms[1].law || arms[0].law.right != 0. || !(0.0..=0.5).contains(&bridge) {
            return Err("need matched lines, closed far faces and bridge in [0, 0.5]");
        }
        Ok(Self { arms, bridge })
    }

    pub fn arms(&self) -> &[Chain; 2] {
        &self.arms
    }

    pub fn stock(&self) -> Stock {
        let [a, b] = self.arms.each_ref().map(Chain::stock);
        Stock {
            motion: a.motion + b.motion,
            heat: a.heat + b.heat,
        }
    }

    /// Inputs are X and Y. Outputs are the two *direct* reflected
    /// fields. Call mix() on the light to obtain X and Y again.
    pub fn reflect(&mut self, input: Light) -> Result<Exit, &'static str> {
        let split = input.validate_split()?;
        let [a, b] = &mut self.arms;
        let l = a.step(Light {
            left: split.left,
            right: 0.,
        })?;
        let r = b.step(Light {
            left: split.right,
            right: 0.,
        })?;
        let d = self.bridge;
        if d > 0. {
            for (x, y) in a.heat.iter_mut().zip(&mut b.heat) {
                (*x, *y) = ((1. - d) * *x + d * *y, (1. - d) * *y + d * *x);
            }
        }
        Ok(Exit {
            light: Light {
                left: l.light.left,
                right: r.light.left,
            },
            cooled: l.cooled + r.cooled,
        })
    }
}
