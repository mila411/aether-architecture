//! An alternative source using two balanced pairs of rotors. The ordinary
//! lamp's spin is the norm of this one in exact arithmetic. No plane can
//! drive both pairs. Read the two spins and recoil at the same port.
use aether_harp::{Lamp, Reading, Result, Sum, C, SOURCE_MASS};

#[derive(Clone, Copy, Debug, Default)]
pub struct Wheels {
    pub axial: f64,
    pub reference: f64,
    pub moving: f64,
}

pub const FAINT: f64 = 1e-6;
pub const LOWER: f64 = 0.36798;
pub const UPPER: f64 = 0.368016;

impl Wheels {
    pub fn launch(start: Lamp) -> Self {
        assert!(start.axial < 0. && start.spin == 0.);
        Self {
            axial: start.axial,
            ..Self::default()
        }
    }
    pub fn energy(self) -> f64 {
        self.axial * self.axial / (2. * SOURCE_MASS)
            + self.reference * self.reference
            + self.moving * self.moving
    }
    pub fn check(self, scalar: Lamp) -> f64 {
        // Only the benchmark checks the scalar equivalent. No decision
        // receives the old spin or books it a second time.
        assert_eq!(self.axial, scalar.axial);
        let error = (self.energy() - scalar.energy()).abs();
        assert!(error < 1e-13);
        error
    }
    pub fn receive(&mut self, reading: &Reading, n: usize) -> Result<f64> {
        let e = reading.received.iter().copied().collect::<Sum>().get();
        let flux = e * n as f64;
        if e == 0. {
            return Ok(0.);
        }
        let dp = e / C;
        let store = e - dp * (self.axial + dp / 2.) / SOURCE_MASS;
        if !(flux.is_finite() && flux > 0. && store.is_finite() && store > 0.) {
            return Err("invalid absorption");
        }
        let dest = if self.moving > 0. || (self.reference >= 0.32 && flux <= FAINT) {
            &mut self.moving
        } else {
            &mut self.reference
        };
        self.axial += dp;
        *dest = (*dest * *dest + store).sqrt();
        Ok(flux)
    }

    /// Invert D + D^2/1024, using the stable expression for small D.
    pub fn dose(self) -> f64 {
        let cost = self.energy() - C * self.axial;
        2. * cost / (1. + (1. + cost / 256.).sqrt())
    }
    pub fn score(self, level: bool) -> f64 {
        let factor = if level {
            (0.25 / self.dose()).sqrt()
        } else {
            1.
        };
        factor * (self.reference.hypot(self.moving) - 3. * self.reference) + 3. * 0.32355
    }
    pub fn measure(self, flux: f64, level: bool) -> Result<Option<f64>> {
        let dose = self.dose();
        if ![self.axial, self.reference, self.moving, flux, dose]
            .into_iter()
            .all(f64::is_finite)
            || self.reference < 0.
            || self.moving < 0.
            || flux <= 0.
            || dose <= 0.
        {
            return Err("invalid source reading");
        }
        Ok((self.moving > 0. && flux <= FAINT).then(|| self.score(level)))
    }
    pub fn accepts(self, flux: f64, level: bool) -> Result<bool> {
        Ok(self
            .measure(flux, level)?
            .is_some_and(|v| (LOWER..UPPER).contains(&v)))
    }
}
