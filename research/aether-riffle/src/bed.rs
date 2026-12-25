//! A passive reaction at every site. The moving field and its product
//! belong to the same energy balance. The receiver sees bindings only.
use crate::{Cell, Field, Mixer};

/// Four positive motions, four negative, sixteen empty slots. At the
/// next collision the two old sites are the only empty sites.
pub const SOURCE: Field<6> = Field([
    Cell::PLUS,
    Cell::EMPTY,
    Cell::EMPTY,
    Cell::MINUS,
    Cell::EMPTY,
    Cell::EMPTY,
]);
pub const HOLES: Field<6> = Field([
    Cell::EMPTY,
    Cell::PAIR,
    Cell::PAIR,
    Cell::EMPTY,
    Cell::PAIR,
    Cell::PAIR,
]);

/// An all-alike group occupying exactly the required number of slots can
/// bind. The third setting also admits the negative species. Uniform across
/// the field. Nothing compares site identities or asks for the date.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reaction {
    Three,
    Two,
    EitherThree,
    Four,
}

impl Reaction {
    pub const ALL: [Self; 4] = [Self::Three, Self::Two, Self::EitherThree, Self::Four];
    pub fn size(self) -> u8 {
        match self {
            Self::Two => 2,
            Self::Three | Self::EitherThree => 3,
            Self::Four => 4,
        }
    }
    pub fn takes(self, c: Cell) -> bool {
        (c.plus() == self.size() && c.minus() == 0)
            || (self == Self::EitherThree && c.minus() == self.size() && c.plus() == 0)
    }
    pub fn mask(self, f: Field<6>) -> u8 {
        let mut mask = 0;
        for (i, c) in f.0.into_iter().enumerate() {
            if self.takes(c) {
                mask |= 1 << i;
            }
        }
        mask
    }
}

/// After capture each sign keeps its unit of excitation in a bound mode.
/// It no longer takes an outlet. The product can stay at the same site
/// during subsequent arrivals. There is no release or outside reservoir.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bed {
    active: Field<6>,
    bound: [[u8; 2]; 6],
    rule: Reaction,
}

impl Bed {
    pub fn new(launch: Field<6>, rule: Reaction) -> (Self, u8) {
        let mut bed = Self {
            active: launch,
            bound: [[0; 2]; 6],
            rule,
        };
        let mask = bed.capture();
        (bed, mask)
    }
    pub fn active(&self) -> Field<6> {
        self.active
    }
    pub fn product(&self) -> [[u8; 2]; 6] {
        self.bound
    }
    pub fn total(&self) -> [usize; 2] {
        let mut n = self.active.counts();
        for pair in self.bound {
            n[0] += pair[0] as usize;
            n[1] += pair[1] as usize;
        }
        n
    }
    pub fn step(&mut self, mixer: &Mixer<6>, index: u32) -> Result<u8, &'static str> {
        self.active = mixer.branch(self.active, index)?;
        Ok(self.capture())
    }

    fn capture(&mut self) -> u8 {
        let mask = self.rule.mask(self.active);
        for (i, cell) in self.active.0.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                self.bound[i][0] += cell.plus();
                self.bound[i][1] += cell.minus();
                *cell = Cell::EMPTY;
            }
        }
        mask
    }
}

/// Read one *mobile* signed frame, assuming the Three material was
/// closed with exactly four of each sign. This interface checks that
/// some six-site population has this light and budget. Reachability and
/// preparation are separate hypotheses. No product is inspected.
pub fn spent(light: [i8; 6]) -> Result<bool, &'static str> {
    let mut positive = 0;
    let mut negative = 0;
    let mut capacity = 0;
    for m in light {
        if !(-4..=4).contains(&m) {
            return Err("invalid optical level");
        }
        positive += m.max(0);
        negative += (-m).max(0);
        capacity += (4 - m.abs()) / 2;
    }
    let missing = 4 - negative;
    if missing < 0 || missing > capacity {
        return Err("incompatible excitation budget");
    }
    match positive + missing {
        4 => Ok(false),
        1 => Ok(true),
        _ => Err("unknown mobile balance"),
    }
}
