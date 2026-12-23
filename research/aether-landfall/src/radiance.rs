//! A second opportunity law with no empty places, even in the carrier.
//! One unordered quartet competes with weight proportional to the product
//! of its incident energies. Only moving exits can meet again.
use crate::{energy, Draw, Encounter, Material};

#[derive(Clone, Debug, PartialEq)]
pub struct Radiance(Vec<f64>);

impl Radiance {
    pub fn new(mut light: Vec<f64>) -> Self {
        assert!(energy(&light).is_finite());
        light.retain(|&x| x != 0.);
        light.sort_unstable_by(f64::total_cmp);
        Self(light)
    }
    pub fn light(&self) -> &[f64] {
        &self.0
    }

    pub fn admit(&mut self, x: f64) {
        assert!((energy(&self.0) + x * x).is_finite());
        if x != 0. {
            self.0.push(x);
            self.0.sort_unstable_by(f64::total_cmp);
        }
    }

    /// None means fewer than four moving fronts. Keep numerical failure
    /// distinct from physical silence. Ranks expire with this meeting.
    pub fn take(&mut self, draw: &mut Draw) -> Result<Option<[f64; 4]>, &'static str> {
        if self.0.len() < 4 {
            return Ok(None);
        }
        let pick = weighted(&self.0, draw)?;
        let x = pick.map(|r| self.0[r]);
        for i in pick.into_iter().rev() {
            self.0.remove(i);
        }
        Ok(Some(x))
    }

    pub fn stir(
        &mut self,
        kind: Material,
        draw: &mut Draw,
    ) -> Result<Option<([f64; 4], Encounter)>, &'static str> {
        let Some(x) = self.take(draw)? else {
            return Ok(None);
        };
        let e = kind.meet(x);
        self.0.extend(e.light().into_iter().filter(|&v| v != 0.));
        self.0.sort_unstable_by(f64::total_cmp);
        Ok(Some((x, e)))
    }
}

// z[i][k] sums all products of k energies in the suffix beginning
// at i. The common scale cancels. No enumeration of all quartets.
fn sums(v: &[f64]) -> Result<(Vec<[f64; 5]>, f64), &'static str> {
    let scale = v.iter().map(|x| x.abs()).fold(0., f64::max);
    let mut z = vec![[1., 0., 0., 0., 0.]; v.len() + 1];
    for i in (0..v.len()).rev() {
        let w = (v[i] / scale).powi(2);
        for k in 1..=4.min(v.len() - i) {
            let term = w * z[i + 1][k - 1];
            if !term.is_normal() {
                return Err("quartet weight outside numerical range");
            }
            z[i][k] = z[i + 1][k] + term;
        }
    }
    Ok((z, scale))
}

fn weighted(v: &[f64], draw: &mut Draw) -> Result<[usize; 4], &'static str> {
    let (z, scale) = sums(v)?;
    let mut pick = [0; 4];
    let mut left = 4;
    for (i, x) in v.iter().enumerate() {
        let with = (x / scale).powi(2) * z[i + 1][left - 1];
        if v.len() - i == left || draw.unit() * z[i][left] < with {
            pick[4 - left] = i;
            left -= 1;
            if left == 0 {
                return Ok(pick);
            }
        }
    }
    Err("incomplete quartet")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rate_matches_literal_products() {
        let v = [-1., -0.35, -0.25, 0.01, 0.5, 0.7, 1.5];
        let (z, scale) = sums(&v).unwrap();
        let mut products = 0.;
        for i in 0..7 {
            for j in i + 1..7 {
                for k in j + 1..7 {
                    for l in k + 1..7 {
                        products += (v[i] * v[j] * v[k] * v[l]).powi(2);
                    }
                }
            }
        }
        assert!((products - z[0][4] * scale.powi(8)).abs() < 1e-13);
    }
    #[test]
    fn residual_motion_can_be_stranded() {
        for x in [vec![0.; 8], vec![-0., 0., 0.2, 0.3, -0.1]] {
            let mut pool = Radiance::new(x);
            let before = pool.clone();
            assert!(pool
                .stir(crate::NORMAL, &mut Draw::new(1))
                .unwrap()
                .is_none());
            assert_eq!(pool, before);
        }
        let mut pool = Radiance::new(vec![-0.5, 0.5, 0.5, 0.5]);
        let mut draws = Draw::new(1);
        pool.stir(crate::NORMAL, &mut draws).unwrap().unwrap();
        assert_eq!(pool.light(), [1.]);
        assert!(pool.stir(crate::NORMAL, &mut draws).unwrap().is_none());
        assert!(Radiance::new(vec![1., 1., 1., 1e-200])
            .stir(crate::NORMAL, &mut draws)
            .is_err());
    }
    #[test]
    fn no_capacity_left_by_silence() {
        let mut a = Radiance::new(vec![0.4, 0.4, 0.4, 0.4, 1.]);
        let mut b = Radiance::new(vec![1., 0., 0.4, 0., 0.4, 0., 0.4, 0.4, 0.]);
        let (mut left, mut right) = (Draw::new(23), Draw::new(23));
        for _ in 0..128 {
            assert_eq!(
                a.stir(crate::NORMAL, &mut left),
                b.stir(crate::NORMAL, &mut right)
            );
            assert_eq!(a, b);
            b.admit(-0.);
        }
    }
}
