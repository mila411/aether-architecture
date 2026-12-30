//! Controlled preparations and paid reads. A world advances without
//! any of these operations. Exports cross a laboratory boundary.
use crate::{Chamber, Head, Ports, Result, Section, Setup, B};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    Whole,      // untouched state before the kick
    NoPathHeat, // intervene only on path heat
    PathHeat,   // remove all mechanics and head heat
    Pads,       // remove all mechanics and path heat
    None,
    Motion,      // all mechanical components, all heat removed
    Both,        // all heat, all mechanical components removed
    Local,       // B heat alone
    Together,    // B and both paths, no mechanical components
    NoEnds,      // all motion, B and paths, no end heat
    Level,       // export heat proportionally to a common amount on each arm
    Flat,        // same amount of heat, made uniform
    Mixed,       // homogenize each road at fixed thermal energy
    Reversed,    // reverse each temperature profile
    FixedRate,   // path heat present, disable its effect on mobility
    FixedLength, // path heat present, disable travel feedback
    Inert,       // path heat present, both thermal effects disabled
}
#[derive(Clone, Copy, Debug)]
pub struct Cost {
    pub before: f64,
    pub exported: f64,
    pub impulse: f64,
    pub after: f64,
}

pub const PER_ARM: f64 = 1.375;

impl Chamber {
    pub(crate) fn settings(&self) -> (Setup, usize) {
        let q = (1. / (64. * self.h())) as usize;
        (
            Setup {
                materials: self.materials(),
                heads: self.heads(),
                z: self.z,
                lengths: self.roads.each_ref().map(|r| 2 * r.sections.len() / q),
            },
            q,
        )
    }
    /// Laboratory preparation with two donors. Take only the heat of
    /// this chamber's paths and the other chamber's three contacts.
    /// The rest of both donors must be accounted for by the bench.
    pub fn thermal_pair(&self, contacts: &Self) -> Result<Self> {
        if self.h() != contacts.h()
            || self.materials() != contacts.materials()
            || self.z != contacts.z
            || self.fibre() != contacts.fibre()
            || self.sections().map(|line| line.len()) != contacts.sections().map(|line| line.len())
        {
            return Err("incompatible thermal donors");
        }
        let (mut w, _) = self.probe(Keep::PathHeat, 0.)?;
        let (heads, _) = contacts.probe(Keep::Pads, 0.)?;
        w.ports = heads.ports;
        Ok(w)
    }

    /// Exact velocity increment to an equal and opposite pair at B.
    /// The work on a moving pair includes the cross term.
    pub fn probe(&self, mode: Keep, speed: f64) -> Result<(Self, Cost)> {
        let (mut s, q) = self.settings();
        let mut w = self.clone();
        let before = self.total().energy();
        let preserve = matches!(
            mode,
            Keep::Whole | Keep::NoPathHeat | Keep::Motion | Keep::NoEnds
        );
        for (i, x) in s.heads.iter_mut().enumerate() {
            let retain = matches!(
                mode,
                Keep::Whole | Keep::NoPathHeat | Keep::Pads | Keep::Both
            ) || (i == B
                && matches!(mode, Keep::Local | Keep::Together | Keep::NoEnds));
            if !retain {
                x.skin = 0.;
                x.body = 0.;
            }
            if !preserve {
                *x = Head {
                    skin: x.skin,
                    body: x.body,
                    ..Head::default()
                }
            }
        }
        let h = w.h();
        for r in &mut w.roads {
            if matches!(mode, Keep::FixedRate | Keep::Inert) {
                r.fibre.soft = 0.;
            }
            if matches!(mode, Keep::FixedLength | Keep::Inert) {
                r.fibre.compliance = 0.;
                r.fibre.swell = 0.;
            }
            let mean = r.sections.iter().map(|x| x.heat).sum::<f64>() / r.sections.len() as f64;
            let length = 2. * h * r.sections.len() as f64;
            if matches!(mode, Keep::Level | Keep::Flat) && mean * length < PER_ARM {
                return Err("insufficient heat to level the arms");
            }
            for x in &mut r.sections {
                let heat = match mode {
                    Keep::None | Keep::Pads | Keep::Local | Keep::Motion | Keep::NoPathHeat => 0.,
                    Keep::Mixed => mean,
                    Keep::Level => x.heat * (PER_ARM / (mean * length)),
                    Keep::Flat => PER_ARM / length,
                    _ => x.heat,
                };
                if !preserve {
                    *x = Section::default();
                }
                x.heat = heat;
            }
            if mode == Keep::Reversed {
                r.sections.reverse()
            }
        }
        let b = s.heads[B];
        let impulse = s.materials[B].mass * speed * (b.v + 0.5 * speed);
        let old = self.total();
        let exported = match mode {
            Keep::Whole => 0.,
            Keep::Motion => old.contact_heat + old.path_heat.iter().sum::<f64>(),
            Keep::Both => old.mechanical,
            Keep::Local => before - b.heat(),
            Keep::Together => old.mechanical + old.contact_heat - b.heat(),
            Keep::NoEnds => old.contact_heat - b.heat(),
            Keep::Level | Keep::Flat => before - 2. * PER_ARM,
            Keep::NoPathHeat => old.path_heat.iter().sum(),
            Keep::Pads => old.mechanical + old.path_heat.iter().sum::<f64>(),
            Keep::None => before,
            _ => old.mechanical + old.contact_heat,
        };
        s.heads[B].v += speed;
        w.ports = Ports::new(s, q)?;
        let after = w.total().energy();
        let error = after + exported - impulse - before;
        if !error.is_finite() || error.abs() > 1e-9 * (before + impulse.abs() + 1.) {
            return Err("probe boundary imbalance");
        }
        Ok((
            w,
            Cost {
                before,
                exported,
                impulse,
                after,
            },
        ))
    }
}
