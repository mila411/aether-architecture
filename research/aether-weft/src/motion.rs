//! Two slow motions can exchange with a fast motion of the other sign.
//! "Slow" and "fast" refer to transverse amplitude. Both move at most
//! one lattice spacing in a contact.
use crate::Result;
use std::{fmt, str::FromStr};

/// Counts for +1, -1, +2, -2. The total number of components in any
/// experiment is bounded by u16::MAX, including the ones tied down.
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cell([u16; 4]);

pub const EMPTY: Cell = Cell([0; 4]);
pub const PAIR: Cell = Cell([1, 1, 0, 0]);
pub const HEAD: Cell = Cell([1, 1, 1, 1]);
pub const A: Cell = Cell([2, 0, 0, 1]);
pub const B: Cell = Cell([0, 2, 1, 0]);
pub const UNIT: Cell = Cell([1, 0, 0, 0]);
const WEIGHT: Cell = Cell([0, 0, 1, 1]);

impl Cell {
    pub fn new(v: [u16; 4]) -> Result<Self> {
        let cell = Self(v);
        if cell.count() > u32::from(u16::MAX) {
            Err("population exceeds budget")
        } else {
            Ok(cell)
        }
    }
    pub fn counts(self) -> [u16; 4] {
        self.0
    }
    pub fn count(self) -> u32 {
        self.0.into_iter().map(u32::from).sum()
    }
    pub fn light(self) -> i32 {
        let [x, y, z, w] = self.0.map(i32::from);
        x - y + 2 * (z - w)
    }
    pub fn energy2(self) -> u32 {
        let [x, y, z, w] = self.0.map(u32::from);
        x + y + 4 * (z + w)
    }
    pub fn third(self) -> i32 {
        let [x, y, z, w] = self.0.map(i32::from);
        x - y + 8 * (z - w)
    }
    pub fn optical(self) -> f64 {
        if self == EMPTY {
            0.
        } else {
            f64::from(self.light()).powi(2) / (2. * f64::from(self.count()))
        }
    }
    pub fn inverted(self) -> Self {
        let [x, y, z, w] = self.0;
        Self([y, x, w, z])
    }
    pub fn join(self, rhs: Cell) -> Result<Cell> {
        if self.count() + rhs.count() > u32::from(u16::MAX) {
            return Err("population exceeds budget");
        }
        Ok(Self(std::array::from_fn(|i| self.0[i] + rhs.0[i])))
    }
    fn remove(self, packet: Cell) -> Option<Cell> {
        (0..4)
            .all(|i| self.0[i] >= packet.0[i])
            .then(|| Self(std::array::from_fn(|i| self.0[i] - packet.0[i])))
    }
    /// Exchange *all* disjoint (1,1,-2) and (-1,-1,2) triples at once.
    /// Neither the signed level nor its vanishing triggers this rule.
    pub fn turn(self) -> Self {
        let [x, y, z, w] = self.0;
        let a = (x / 2).min(w);
        let b = (y / 2).min(z);
        Self([x - 2 * a + 2 * b, y - 2 * b + 2 * a, z - b + a, w - a + b])
    }
    /// (Retained, sent to EACH neighbour). No directional outlet state.
    pub fn split(self) -> (Cell, Cell) {
        (Self(self.0.map(|v| v % 2)), Self(self.0.map(|v| v / 2)))
    }
    pub fn active(self) -> bool {
        self.0.into_iter().any(|v| v >= 2)
    }
}
impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [x, y, z, w] = self.0;
        write!(f, "{x}.{y}.{z}.{w}")
    }
}
impl FromStr for Cell {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self> {
        let mut fields = s.split('.');
        let mut v = [0; 4];
        for a in &mut v {
            let p = fields.next().ok_or("missing population")?;
            if !p.bytes().all(|b| b.is_ascii_digit()) {
                return Err("expected decimal counts");
            }
            *a = p.parse().map_err(|_| "invalid population")?;
        }
        if fields.next().is_some() {
            return Err("too many populations");
        }
        Self::new(v)
    }
}

/// Mouths are material parameters. A taking mouth is always receptive,
/// including after a payment. No consulted flag or election.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub enum Material {
    #[default]
    Free,
    Through,
    Clasp,
    Compare,
    Take,
}
impl FromStr for Material {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self> {
        match s {
            "free" => Ok(Self::Free),
            "through" => Ok(Self::Through),
            "clasp" => Ok(Self::Clasp),
            "compare" => Ok(Self::Compare),
            "take" => Ok(Self::Take),
            _ => Err("unknown material"),
        }
    }
}

/// Order is physical in a tied pair. The orientation is the transverse
/// sign at contact. These extra degrees of freedom belong to the eye.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub enum Pocket {
    #[default]
    Bare,
    Tied(i8),
    Heavy(i8),
    Both {
        heavy: i8,
        slow: i8,
    },
}
impl Pocket {
    pub fn bound(self) -> Cell {
        match self {
            Self::Bare => EMPTY,
            Self::Heavy(_) => WEIGHT,
            Self::Tied(_) | Self::Both { .. } => HEAD,
        }
    }
    pub fn parallel(self) -> bool {
        matches!(self,Self::Both{heavy,slow} if heavy==slow)
    }
    pub fn code(self) -> i16 {
        match self {
            Self::Bare => 0,
            Self::Tied(s) => i16::from(s),
            Self::Heavy(s) => 2 * i16::from(s),
            Self::Both { heavy, slow } => {
                if heavy == slow {
                    4 * i16::from(slow)
                } else {
                    3 * i16::from(slow)
                }
            }
        }
    }
    fn inverted(self) -> Self {
        match self {
            Self::Bare => self,
            Self::Tied(s) => Self::Tied(-s),
            Self::Heavy(s) => Self::Heavy(-s),
            Self::Both { heavy, slow } => Self::Both {
                heavy: -heavy,
                slow: -slow,
            },
        }
    }
}
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub struct Site {
    mobile: Cell,
    pocket: Pocket,
    units: u16,
}
impl Site {
    pub fn new(mobile: Cell, law: Material) -> Self {
        Self {
            mobile,
            ..Self::default()
        }
        .settle(law)
    }
    pub fn mobile(self) -> Cell {
        self.mobile
    }
    pub fn pocket(self) -> Pocket {
        self.pocket
    }
    pub fn units(self) -> u16 {
        self.units
    }
    pub fn energy2(self) -> u32 {
        self.mobile.energy2() + self.pocket.bound().energy2() + u32::from(self.units)
    }
    pub fn count(self) -> u32 {
        self.mobile.count() + self.pocket.bound().count() + u32::from(self.units)
    }
    pub fn signed(self) -> i32 {
        self.mobile.light() + i32::from(self.units)
    }
    pub(crate) fn inverted(self) -> Self {
        debug_assert_eq!(self.units, 0);
        Self {
            mobile: self.mobile.inverted(),
            pocket: self.pocket.inverted(),
            units: 0,
        }
    }
    /// Run once on arrival, including the remainder of the last sender.
    /// A dark release makes the entire local population available again.
    fn settle(mut self, law: Material) -> Self {
        use Pocket::*;
        let sense = self.mobile.light().signum() as i8;
        match (law, self.pocket) {
            (Material::Take, _) if self.mobile.light() == 4 => {
                if let Some(left) = self.mobile.remove(UNIT) {
                    self.mobile = left;
                    self.units += 1;
                }
            }
            (Material::Clasp | Material::Compare, Bare) if sense != 0 => {
                if let Some(left) = self.mobile.remove(HEAD) {
                    self.mobile = left;
                    self.pocket = if law == Material::Clasp {
                        Tied(sense)
                    } else {
                        Both {
                            heavy: -sense,
                            slow: sense,
                        }
                    };
                }
            }
            (Material::Clasp, Tied(_)) if self.mobile == EMPTY => {
                self.mobile = HEAD;
                self.pocket = Bare;
            }
            (Material::Compare, Heavy(previous)) if sense != 0 => {
                if let Some(left) = self.mobile.remove(PAIR) {
                    self.mobile = left;
                    self.pocket = Both {
                        heavy: previous,
                        slow: sense,
                    };
                }
            }
            (Material::Compare, Both { heavy, slow }) if self.mobile == EMPTY && heavy != slow => {
                self.mobile = PAIR;
                self.pocket = Heavy(slow);
            }
            _ => {}
        }
        self
    }
    pub fn offer(mut self, law: Material) -> (Self, Cell) {
        let c = if law == Material::Through {
            self.mobile
        } else {
            self.mobile.turn()
        };
        let (stay, send) = c.split();
        self.mobile = stay;
        (self, send)
    }
    pub fn arrive(mut self, flow: Cell, law: Material) -> Result<Self> {
        self.mobile = self.mobile.join(flow)?;
        if self.count() > u32::from(u16::MAX) {
            return Err("site exceeds budget");
        }
        Ok(self.settle(law))
    }
}
