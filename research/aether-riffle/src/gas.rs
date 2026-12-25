use std::fmt;
use std::str::FromStr;

/// Four outlets at every position. The two waiting slots are distinct
/// possibilities during a draw, indistinguishable in the next state.
pub const FOUR: [isize; 4] = [-1, 0, 0, 1];
/// A second ring with two nonzero speed magnitudes and no waiting slots.
pub const SIX: [isize; 4] = [-2, -1, 1, 2];

/// Population of +1 and -1 motions. The remaining slots have zero motion.
/// Packed digits are internal to the one-step sum, never a direction tag.
#[derive(Clone, Copy, Default, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Cell(u8);

impl Cell {
    pub const EMPTY: Self = Self(0);
    pub const PLUS: Self = Self(32);
    pub const MINUS: Self = Self(4);
    pub const DARK: Self = Self(18);
    pub const PAIR: Self = Self(9);

    pub fn new(plus: u8, minus: u8) -> Result<Self, &'static str> {
        if plus > 4 || minus > 4 || plus + minus > 4 {
            return Err("at most four filled slots per site");
        }
        Ok(Self(8 * plus + minus))
    }
    pub fn plus(self) -> u8 {
        self.0 / 8
    }
    pub fn minus(self) -> u8 {
        self.0 % 8
    }
    pub fn count(self) -> u8 {
        self.plus() + self.minus()
    }
    /// The signed light multiplied by four.
    pub fn sum(self) -> i8 {
        self.plus() as i8 - self.minus() as i8
    }
    /// Optical, internal and total energies in eighths.
    pub fn energy(self) -> [u16; 3] {
        let k = i16::from(self.sum()).pow(2) as u16;
        let e = 4 * u16::from(self.count());
        [k, e - k, e]
    }
    pub fn inverted(self) -> Self {
        Self(self.minus() * 8 + self.plus())
    }
    /// Number of distinct outlet assignments.
    pub fn multiplicity(self) -> u32 {
        const F: [u32; 5] = [1, 1, 2, 6, 24];
        24 / (F[self.plus() as usize] * F[self.minus() as usize] * F[4 - self.count() as usize])
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Field<const N: usize>(pub [Cell; N]);

impl<const N: usize> Field<N> {
    pub fn inverted(self) -> Self {
        Self(self.0.map(Cell::inverted))
    }
    pub fn light(self) -> [i8; N] {
        self.0.map(Cell::sum)
    }
    pub fn counts(self) -> [usize; 2] {
        let mut m = [0; 2];
        for c in self.0 {
            m[0] += c.plus() as usize;
            m[1] += c.minus() as usize;
        }
        m
    }
    pub fn energy(self) -> [u32; 3] {
        let mut out = [0; 3];
        for c in self.0 {
            for (x, y) in out.iter_mut().zip(c.energy()) {
                *x += u32::from(y);
            }
        }
        out
    }
    pub fn multiplicity(self) -> u32 {
        assert!((1..=6).contains(&N));
        self.0.iter().map(|c| c.multiplicity()).product()
    }
}
impl<const N: usize> fmt::Display for Field<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in self.0 {
            write!(f, "{}{}", c.plus(), c.minus())?;
        }
        Ok(())
    }
}
impl<const N: usize> FromStr for Field<N> {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !(1..=6).contains(&N) || s.len() != 2 * N || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err("expected one pair of decimal counts per site");
        }
        let mut cells = [Cell::EMPTY; N];
        for (c, t) in cells.iter_mut().zip(s.as_bytes().chunks_exact(2)) {
            *c = Cell::new(t[0] - b'0', t[1] - b'0')?;
        }
        Ok(Self(cells))
    }
}

/// All labelled outlet assignments are equiprobable. Equal population
/// states are combined, counting the two waiting outlets separately.
pub struct Outcomes<const N: usize> {
    pub denominator: u32,
    pub rows: Vec<(Field<N>, u32)>,
}
impl<const N: usize> Outcomes<N> {
    pub fn count(&self, s: Field<N>) -> u32 {
        self.rows.iter().find(|r| r.0 == s).map_or(0, |r| r.1)
    }
}

/// Geometry and the local scattering rule. No state persists in the mixer.
/// Each u64 entry adds four temporary arrivals to a vector of six-bit
/// cells. Since every site receives four slots, neither digit can carry.
pub struct Mixer<const N: usize> {
    sends: [Vec<Vec<u64>>; N],
}

impl<const N: usize> Mixer<N> {
    pub fn new(offsets: [isize; 4]) -> Self {
        assert!((1..=6).contains(&N));
        let dist = offsets.map(|dx| dx.rem_euclid(N as isize) as usize);
        let sends = std::array::from_fn(|i| {
            let mut slot = vec![vec![]; 33];
            for mut d in 0..81 {
                let mut cell = 0;
                let mut addition = 0;
                for delta in dist {
                    let v = [0, 1, 8][d % 3];
                    d /= 3;
                    let dest = (i + delta) % N;
                    cell += v;
                    addition += (v as u64) << (dest * 6);
                }
                slot[cell].push(addition);
            }
            slot
        });
        Self { sends }
    }
    fn draws(&self, s: Field<N>) -> [&[u64]; N] {
        std::array::from_fn(|i| self.sends[i][s.0[i].0 as usize].as_slice())
    }
    fn unpack(x: u64) -> Field<N> {
        Field(std::array::from_fn(|i| Cell(((x >> (6 * i)) & 63) as u8)))
    }
    fn selected(&self, s: Field<N>, mut index: u32) -> Result<[u64; N], &'static str> {
        let terms = self.draws(s).map(|draws| {
            let packed = draws[index as usize % draws.len()];
            index /= draws.len() as u32;
            packed
        });
        if index != 0 {
            return Err("branch outside the current distribution");
        }
        Ok(terms)
    }
    /// Resolve a specified branch for inspection. The ordinal supplies
    /// choices, never excitation. It is not retained for the next draw.
    pub fn branch(&self, s: Field<N>, index: u32) -> Result<Field<N>, &'static str> {
        Ok(Self::unpack(self.selected(s, index)?.iter().sum()))
    }

    /// Stronger instrument. Measure net inward signed current across
    /// the boundary of a given set during a single flight, before any
    /// reaction. No link survives in the received population.
    pub fn flux(&self, s: Field<N>, index: u32, inside: [bool; N]) -> Result<i16, &'static str> {
        let mut balance = 0;
        for (here, packed) in inside.into_iter().zip(self.selected(s, index)?) {
            for (there, m) in inside.into_iter().zip(Self::unpack(packed).light()) {
                if here != there {
                    balance += if there { i16::from(m) } else { -i16::from(m) }
                }
            }
        }
        Ok(balance)
    }
    /// Enumerate the product measure exactly by summing temporary arrivals.
    pub fn scatter(&self, s: Field<N>) -> Outcomes<N> {
        let denominator = s.multiplicity();
        let mut work = Vec::with_capacity(denominator as usize);
        work.push(0u64);
        for choices in self.draws(s) {
            let count = work.len();
            for &extra in &choices[1..] {
                for i in 0..count {
                    work.push(work[i] + extra)
                }
            }
            for v in &mut work[..count] {
                *v += choices[0];
            }
        }
        assert_eq!(work.len(), denominator as usize);
        work.sort_unstable();
        let mut rows = Vec::new();
        let mut last = 0;
        for i in 1..=work.len() {
            if i == work.len() || work[i] != work[last] {
                rows.push((Self::unpack(work[last]), (i - last) as u32));
                last = i;
            }
        }
        Outcomes { denominator, rows }
    }
}
