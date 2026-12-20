//! One-way optical paths between pairs. Only the difference field enters
//! the guide. Light in flight belongs in the energy balance.
use super::{Light, Pair};

#[derive(Debug, Clone)]
pub struct Cascade {
    pairs: Vec<Pair>,
    paths: Vec<Vec<f64>>,
    cursor: usize,
    transmission: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Flow {
    /// Reflection from the last pair, available at the terminal faces.
    pub light: Light,
    /// Emitted energy from all earlier pairs that did not enter a guide.
    pub escaped: f64,
    pub cooled: f64,
    /// Total energy of all the supplied lamps on this contact.
    pub incident: f64,
    /// Energy arriving through all guides. This is internal to the circuit.
    pub delivered: f64,
}

impl Cascade {
    /// The caller supplies the actual specimens. All guides start empty.
    pub fn connect(
        pairs: Vec<Pair>,
        transmission: f64,
        delay: usize,
    ) -> Result<Self, &'static str> {
        if !(2..=256).contains(&pairs.len())
            || !(0.0..=1.).contains(&transmission)
            || !(1..=4096).contains(&delay)
        {
            return Err("need 2..256 pairs, field transmission in [0, 1] and delay 1..4096");
        }
        Ok(Self {
            paths: vec![vec![0.; delay]; pairs.len() - 1],
            pairs,
            transmission,
            cursor: 0,
        })
    }

    pub fn flight(&self) -> f64 {
        self.paths.iter().flatten().map(|v| v * v).sum()
    }

    pub fn stored(&self) -> f64 {
        self.flight() + self.pairs.iter().map(|m| m.stock().total()).sum::<f64>()
    }

    /// Remove the paths. The second return value is the energy exported
    /// in them. No terminal reading or reconstruction of a state is needed.
    pub fn disconnect(self) -> (Vec<Pair>, f64) {
        let exported = self.flight();
        (self.pairs, exported)
    }

    /// Accept one field at each X port. Process downstream first so that
    /// all inputs come from the old layer, including for one-step guides.
    pub fn step(&mut self, lamps: &[f64]) -> Result<Flow, &'static str> {
        if lamps.len() != self.pairs.len() {
            return Err("supply one lamp per pair");
        }
        let input = |i: usize, paths: &[Vec<f64>]| Light {
            left: lamps[i],
            right: if i == 0 {
                0.
            } else {
                paths[i - 1][self.cursor]
            },
        };
        for i in 0..lamps.len() {
            input(i, &self.paths).validate_split()?;
        }
        let mut f = Flow::default();
        for i in (0..lamps.len()).rev() {
            let light = input(i, &self.paths);
            f.incident += light.left * light.left;
            f.delivered += light.right * light.right;
            let out = self.pairs[i].reflect(light)?;
            f.cooled += out.cooled;
            if let Some(path) = self.paths.get_mut(i) {
                let modes = out.light.mix();
                path[self.cursor] = self.transmission * modes.right;
                f.escaped += modes.left * modes.left
                    + (1. - self.transmission * self.transmission) * modes.right * modes.right;
            } else {
                f.light = out.light;
            }
        }
        self.cursor = (self.cursor + 1) % self.paths[0].len();
        Ok(f)
    }
}
