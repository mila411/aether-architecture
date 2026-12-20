//! Counterfactual transport for Construction 02. A contact in Refrain
//! itself remains unchanged. The external comparison calls this explicitly.
use super::Medium;

impl Medium {
    /// One simultaneous exchange with the two neighbours in frequency
    /// order. A missing neighbour means an insulated end. No clock advances.
    pub fn diffuse_heat(&mut self, fraction: f64) -> Result<(), &'static str> {
        if !(0.0..=0.5).contains(&fraction) {
            return Err("invalid fraction of heat per neighbour");
        }
        if fraction == 0. || self.material.modes == 1 {
            return Ok(());
        }
        for arm in &mut self.arms {
            let mut left = arm[0].heat;
            for i in 0..arm.len() {
                let here = arm[i].heat;
                let right = arm.get(i + 1).map_or(here, |m| m.heat);
                arm[i].heat = (1. - 2. * fraction) * here + fraction * (left + right);
                left = here;
            }
        }
        Ok(())
    }

    /// Laboratory view in paired band order. No mutable access or feedback.
    pub fn heat_profiles(&self) -> impl ExactSizeIterator<Item = (f64, f64)> + '_ {
        self.arms[0]
            .iter()
            .zip(&self.arms[1])
            .map(|(a, b)| (a.heat, b.heat))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Light, Material};

    #[test]
    fn heat_is_transportable_but_motion_and_both_sums_are_unchanged() {
        for n in [1, 2, 3, 96] {
            let mut m = Medium::new(Material {
                modes: n,
                ..Material::default()
            })
            .unwrap();
            m.step(Light { x: 1., y: 0.25 }).unwrap();
            for (i, v) in m.arms[0].iter_mut().enumerate() {
                v.heat = (i as f64 + 1.).powi(2);
            }
            let before = m.snapshot();
            for f in [0., -0.01, 0.501, f64::NAN] {
                assert_eq!(m.diffuse_heat(f).is_ok(), f == 0.);
                assert_eq!(before, m.snapshot());
            }
            let sums = |m: &Medium| {
                m.heat_profiles()
                    .fold((0., 0.), |(x, y), (a, b)| (x + a, y + b))
            };
            let (x, y) = sums(&m);
            let q = m.stock().motion;
            m.diffuse_heat(0.5).unwrap();
            assert_eq!(m.stock().motion, q);
            let (a, b) = sums(&m);
            assert!((x - a).abs() < 1e-12 && (b - y).abs() < 1e-12);
            if n >= 3 {
                let profile = m.heat_profiles().map(|(a, _)| a).collect::<Vec<_>>();
                assert_eq!(profile[..2], [2.5, 5.]);
            }
        }
    }
}
