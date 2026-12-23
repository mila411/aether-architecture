//! The second contact has the same local equations and a smaller energy
//! scale. The connecting bond carries only energy removed by the first.
use crate::{
    field::{Flash, Material, Meeting},
    Light, Rotor,
};
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    pub scale: f64,
    pub material: Material,
    /// Share imbalance between -1 and +1. Zero gives equal rays.
    pub imbalance: f64,
    pub reverse_second: bool,
}
impl Default for Glass {
    fn default() -> Self {
        Self {
            scale: 1. / 1024.,
            material: Material {
                load: 1. / 8.,
                ..Material::default()
            },
            imbalance: 0.,
            reverse_second: false,
        }
    }
}

/// No clock, yes/no flag or retained payment. A pulse takes one flight.
#[derive(Clone, Copy, Debug)]
pub struct Receiver {
    glass: Glass,
    motion: Rotor,
    incoming: Light,
}
pub struct Release {
    /// In the small contact's own units, for external inspection.
    pub hit: Meeting,
    /// In the parent medium's energy units.
    pub flash: Option<Flash>,
    pub lost_light: f64,
}
impl Receiver {
    pub fn cold(glass: Glass) -> Self {
        glass.material.validate();
        assert!(
            glass.scale > 0. && glass.scale.is_finite() && (-1.0..=1.0).contains(&glass.imbalance)
        );
        Self {
            glass,
            motion: Rotor::default(),
            incoming: Light::DARK,
        }
    }
    pub fn energy(&self) -> f64 {
        self.glass.scale * (self.glass.material.law.energy(self.motion) + self.incoming.energy())
    }
    pub fn step(&mut self, pulse: Option<Flash>) -> Release {
        self.try_step(pulse).expect("unresolved receiver")
    }
    pub fn try_step(&mut self, pulse: Option<Flash>) -> Option<Release> {
        let g = self.glass;
        let hit = g.material.resolved(self.motion, self.incoming)?;
        self.motion = hit.after;
        self.incoming = match pulse {
            None => Light::DARK,
            Some(f) => {
                assert!(matches!(f.port, -1 | 1) && f.work > 0. && f.work.is_finite());
                let x = f64::from(f.port) * (f.work / g.scale).sqrt();
                let y = if g.reverse_second { -x } else { x };
                Light::new(x * (1. + g.imbalance).sqrt(), y * (1. - g.imbalance).sqrt())
            }
        };
        Some(Release {
            hit,
            flash: hit.flash().map(|mut f| {
                f.work *= g.scale;
                f
            }),
            lost_light: g.scale * hit.out.energy(),
        })
    }
    pub(crate) fn swap_phase(&mut self, other: &mut Self) {
        std::mem::swap(&mut self.motion.q, &mut other.motion.q)
    }
    pub(crate) fn swap_rate(&mut self, other: &mut Self) {
        std::mem::swap(&mut self.motion.p, &mut other.motion.p)
    }

    /// External intervention. Even a queued pulse remains in flight.
    pub fn clear_motion(&mut self) -> f64 {
        self.glass.scale
            * self
                .glass
                .material
                .law
                .energy(std::mem::take(&mut self.motion))
    }
}
