//! Ten binary64 samples per site plus the two natural jumps on active
//! axes for a relaxing medium. Positive X, then positive Y, little endian.
//! The caller supplies the physical mesh and constitution separately.
use super::{Law, Result, Sea, Turn};

/// Size of a [Turn] alone. Use [Law::sample_bytes] for complete states.
pub const BYTES: usize = 80;
impl Turn {
    pub(crate) fn encode(&self, out: &mut Vec<u8>) {
        for v in self.n.into_iter().chain(self.p) {
            out.extend(v.to_le_bytes());
        }
    }
    pub(crate) fn decode(raw: &[u8]) -> Self {
        let mut chunks = raw.chunks_exact(8);
        let mut value = || f64::from_le_bytes(chunks.next().unwrap().try_into().unwrap());
        Self {
            n: std::array::from_fn(|_| value()),
            p: std::array::from_fn(|_| value()),
        }
    }
}

impl Law {
    /// Bytes per site, including any outgoing natural differences.
    pub fn sample_bytes(self) -> usize {
        BYTES + self.shear.map_or(0, |s| 16 * s.axes.active().len())
    }
}

impl Sea {
    pub(crate) fn encode_range(&self, range: std::ops::Range<usize>) -> Vec<u8> {
        let mut data = Vec::with_capacity(range.len() * self.law.sample_bytes());
        for i in range {
            self.cells[i].encode(&mut data);
            if let Some(s) = self.law.shear {
                for axis in &self.rest[i] {
                    for &x in &axis[s.axes.active()] {
                        data.extend(x.to_le_bytes());
                    }
                }
            }
        }
        data
    }
    /// No header, clock, configuration, label, history or trace.
    pub fn freeze(&self) -> Vec<u8> {
        self.encode_range(0..self.cells.len())
    }
    /// The laboratory is responsible for specifying the correct mesh
    /// and law. A change of law is a different continuation.
    pub fn thaw(shape: [usize; 2], h: f64, law: Law, bytes: &[u8]) -> Result<Self> {
        let size = law.sample_bytes();
        if shape[0]
            .checked_mul(shape[1])
            .and_then(|n| n.checked_mul(size))
            != Some(bytes.len())
        {
            return Err("wrong number of samples");
        }
        let mut samples = bytes.chunks_exact(size);
        let mut sea = Self::new(shape, h, law, |_, _| Turn::decode(samples.next().unwrap()))?;
        if let Some(s) = law.shear {
            for (element, sample) in sea.rest.iter_mut().zip(bytes.chunks_exact(size)) {
                let mut natural = sample[BYTES..].chunks_exact(8);
                for axis in element {
                    for x in &mut axis[s.axes.active()] {
                        *x = f64::from_le_bytes(natural.next().unwrap().try_into().unwrap());
                    }
                }
            }
            sea.validate()?;
        }
        Ok(sea)
    }
}
