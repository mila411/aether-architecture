//! Isotropic, lossless media for out-of-plane transverse displacement.

/// Density ρ and shear modulus G relative to a stationary reference medium.
/// In these units ρ u_tt = div(G grad u) and the reference speed is one.
/// The equivalent s-polarized optical model has ε_r = ρ and μ_r = 1/G.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    density: f64,
    shear: f64,
}

impl Material {
    pub const REFERENCE: Self = Self {
        density: 1.,
        shear: 1.,
    };

    /// Both parameters, their ratio and their product must be representable.
    pub fn new(density: f64, shear: f64) -> Result<Self, &'static str> {
        if ![density, shear, shear / density, density * shear]
            .iter()
            .all(|x| *x > 0. && x.is_finite())
        {
            return Err("expected positive finite density, shear modulus, G/ρ and ρG");
        }
        Ok(Self { density, shear })
    }

    pub fn density(self) -> f64 {
        self.density
    }

    pub fn shear_modulus(self) -> f64 {
        self.shear
    }

    /// Phase velocity in units of the reference speed.
    pub fn speed(self) -> f64 {
        (self.shear / self.density).sqrt()
    }

    pub fn index(self) -> f64 {
        self.speed().recip()
    }

    /// Mechanical shear impedance. This equals the relative wave
    /// *admittance* in the equivalent optical model.
    pub fn impedance(self) -> f64 {
        (self.density * self.shear).sqrt()
    }

    /// Two half-cell springs in series. The same traction acts with
    /// opposite signs on the two cells even across a jump in G.
    pub(crate) fn face(self, other: Self) -> f64 {
        let lo = self.shear.min(other.shear);
        let hi = self.shear.max(other.shear);
        lo * (2. / (1. + lo / hi))
    }
}
