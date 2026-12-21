use super::FRAME;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry {
    pub key: u8,
    pub value: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    Empty,
    New,
    Cached,
}

#[derive(Clone, Copy, Debug)]
pub struct Answer {
    pub action: Effect,
    pub position: usize,
    pub value: u8,
    pub signal: f64,
}
impl Answer {
    pub(super) fn refused(signal: f64) -> Self {
        Self {
            action: Effect::Empty,
            position: 0,
            value: 0,
            signal,
        }
    }
}

/// Ordinary application memory. The medium cannot inspect it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ledger(Vec<Entry>);
impl Ledger {
    pub fn entries(&self) -> &[Entry] {
        &self.0
    }
    pub fn lookup(&self, key: u8) -> Option<(usize, u8)> {
        self.0
            .iter()
            .enumerate()
            .find(|(_, e)| e.key == key)
            .map(|(i, e)| (i + 1, e.value))
    }
    pub(super) fn record(&mut self, input: Entry, signal: f64) -> Answer {
        if let Some((position, value)) = self.lookup(input.key) {
            return Answer {
                action: Effect::Cached,
                position,
                value,
                signal,
            };
        }
        // A key alone cannot reconstruct its result. Include an old
        // private value and the preceding committed reply in this toy job.
        let past = self.0.last().map_or(0, |r| r.value);
        let value = input.value.wrapping_add(input.key).wrapping_add(past) & 7;
        self.0.push(Entry {
            key: input.key,
            value,
        });
        Answer {
            action: Effect::New,
            position: self.0.len(),
            value,
            signal,
        }
    }

    pub fn encode(&self) -> Option<[i8; FRAME]> {
        if self.0.len() != 3 || self.0.iter().any(|e| e.key > 3 || e.value > 7) {
            return None;
        }
        let mut data = 1u16;
        for e in &self.0 {
            data = (data << 5) | (u16::from(e.key) << 3) | u16::from(e.value);
        }
        Some(std::array::from_fn(|j| {
            let bit = (data >> (15 - j / 2)) & 1;
            if bit as usize == j % 2 {
                -1
            } else {
                1
            }
        }))
    }
    pub fn read(symbols: [i8; FRAME]) -> Option<Self> {
        let mut data = 0u16;
        for b in symbols.chunks_exact(2) {
            data = (data << 1)
                | match b {
                    [1, -1] => 1,
                    [-1, 1] => 0,
                    _ => return None,
                };
        }
        if data >> 15 == 0 {
            return None;
        }
        let mut out = Self::default();
        for shift in [10, 5, 0] {
            let v = (data >> shift) as u8;
            let key = (v >> 3) & 3;
            if out.lookup(key).is_some() {
                return None;
            }
            out.0.push(Entry { key, value: v & 7 });
        }
        Some(out)
    }
}
