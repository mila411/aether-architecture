//! Ways to pay for initial motion. No preparation remains as a label.
use crate::{
    field::{start, World},
    Light, Rotor,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Launch {
    Dark,
    Motion(Rotor),
    Light(Light),
}

impl Launch {
    pub fn twist() -> Self {
        Self::Motion(start())
    }
    pub fn pair() -> Self {
        Self::Light(Light::new(2., 2.))
    }
    pub fn reflected(self) -> Self {
        match self {
            Self::Dark => Self::Dark,
            Self::Motion(r) => Self::Motion(Rotor { q: -r.q, p: -r.p }),
            Self::Light(l) => Self::Light(Light::new(-l.a, -l.b)),
        }
    }
    pub fn fields(self) -> (Rotor, Light) {
        match self {
            Self::Dark => (Rotor::default(), Light::DARK),
            Self::Motion(r) => (r, Light::DARK),
            Self::Light(l) => (Rotor::default(), l),
        }
    }
    pub fn at(self, w: &mut World, site: usize) -> f64 {
        let (m, r) = self.fields();
        w.replace(site, m) + w.illuminate(site, r)
    }
    pub fn column(self, w: &mut World) {
        for l in 0..w.bonds.depth {
            self.at(w, w.bonds.index(l, 0));
        }
    }
}
