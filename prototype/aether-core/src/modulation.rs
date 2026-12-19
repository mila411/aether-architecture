//! A spatial signal consists of a reference pair and one pair of real
//! modes per frame byte. A byte is encoded as a rotation of its pair
//! relative to the reference. No packet identity is required to decode.

use crate::{AetherError, Result, Wave};
use std::f64::consts::TAU;
use zeroize::Zeroizing;

const STEP: f64 = TAU / 256.;
const HEADER: usize = 4;
const CHECK: usize = 4;

// CRC-32/ISO-HDLC catches decoding errors from superposed pulses.
// The local experiment provides no cryptographic authentication.
fn crc(bytes: &[u8]) -> u32 {
    let mut state = u32::MAX;
    for &byte in bytes {
        state ^= u32::from(byte);
        for _ in 0..8 {
            state = (state >> 1) ^ if state & 1 == 1 { 0xedb88320 } else { 0 };
        }
    }
    !state
}

#[derive(Clone)]
pub(super) struct Modes(Zeroizing<Vec<[f64; 2]>>);

impl Modes {
    pub fn zeros(len: usize) -> Result<Self> {
        let mut v = Vec::new();
        v.try_reserve_exact(len)
            .map_err(|_| AetherError::CapacityExceeded)?;
        v.resize(len, [0.; 2]);
        Ok(Self(Zeroizing::new(v)))
    }

    /// The impulse strength multiplies the *whole* unit vector, regardless
    /// of how many zeros, ones or additional bytes the message contains.
    pub fn encode(mut wave: Wave, max_bytes: usize) -> Result<Self> {
        let phase = wave.phase().rem_euclid(TAU);
        wave.set_carrier(1., 0.);
        let mut bytes = Zeroizing::new(vec![0; HEADER]);
        serde_json::to_writer(&mut *bytes, &wave)
            .map_err(|_| AetherError::ValidationFailed("invalid spatial frame".into()))?;
        let len = u32::try_from(bytes.len() - HEADER).map_err(|_| AetherError::CapacityExceeded)?;
        bytes[..HEADER].copy_from_slice(&len.to_be_bytes());
        let sum = crc(&bytes);
        bytes.extend_from_slice(&sum.to_be_bytes());
        let n = bytes.len() + 1;
        if n > max_bytes / size_of::<[f64; 2]>() {
            return Err(AetherError::CapacityExceeded);
        }
        let scale = (n as f64).sqrt().recip();
        let mut data = Self::zeros(n)?;
        for (pair, &byte) in data
            .0
            .iter_mut()
            .zip(std::iter::once(&0).chain(bytes.iter()))
        {
            let (s, c) = (phase + STEP * f64::from(byte)).sin_cos();
            *pair = [scale * c, scale * s];
        }
        Ok(data)
    }

    /// Recover the byte stream from a local sample, using only its pilot.
    /// Every length is bounded by the available pairs, even in a collision.
    pub fn decode(&self) -> Option<(Wave, f64)> {
        let (&[x, y], data) = self.0.split_first()?;
        let pilot = x.hypot(y);
        if pilot == 0. || !pilot.is_finite() {
            return None;
        }
        let byte = |&[a, b]: &[f64; 2]| -> Option<u8> {
            // One constellation radius per pair. Discard a collapsed pair.
            if !(0.5..=1.5).contains(&(a.hypot(b) / pilot)) {
                return None;
            }
            let angle = (x * b - y * a).atan2(x * a + y * b);
            Some(((angle / STEP).round() as i32).rem_euclid(256) as u8)
        };
        let mut header = [0; HEADER];
        for (v, pair) in header.iter_mut().zip(data.get(..HEADER)?) {
            *v = byte(pair)?;
        }
        let end = HEADER.checked_add(u32::from_be_bytes(header) as usize)?;
        let frame = data.get(..end.checked_add(CHECK)?)?;
        let mut bytes = Zeroizing::new(Vec::with_capacity(frame.len()));
        for pair in frame {
            bytes.push(byte(pair)?);
        }
        if crc(&bytes[..end]).to_be_bytes() != bytes[end..] {
            return None;
        }
        let wave = serde_json::from_slice(&bytes[HEADER..end]).ok()?;
        Some((wave, y.atan2(x)))
    }

    #[cfg(test)]
    pub fn from_pairs(values: &[[f64; 2]]) -> Self {
        Self(Zeroizing::new(values.to_vec()))
    }

    #[cfg(test)]
    pub fn pairs(&self) -> &[[f64; 2]] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn storage(&self) -> usize {
        self.len() * size_of::<[f64; 2]>()
    }

    pub fn dot(&self, rhs: &Self) -> f64 {
        self.0
            .iter()
            .zip(rhs.0.iter())
            .map(|([a, b], [c, d])| a * c + b * d)
            .sum()
    }

    pub fn add(&mut self, scale: f64, rhs: &Self) {
        debug_assert!(self.len() >= rhs.len());
        for ([a, b], [c, d]) in self.0.iter_mut().zip(rhs.0.iter()) {
            *a += scale * c;
            *b += scale * d;
        }
    }

    pub fn normalize(&mut self) -> Option<f64> {
        let norm = self.dot(self).sqrt();
        if norm < 1e-12 {
            return None;
        }
        for [a, b] in self.0.iter_mut() {
            *a /= norm;
            *b /= norm;
        }
        Some(norm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_bytes_survive_gain_and_phase_but_a_damaged_pair_is_rejected() {
        assert_eq!(crc(b"123456789"), 0xcbf43926);
        let data: Vec<u8> = (0..=255).collect();
        let wave = Wave::builder("light.raw")
            .phase(-1.234)
            .payload_bytes(data.clone().into())
            .build();
        let code = Modes::encode(wave, 100_000).unwrap();
        let mut local = Modes::zeros(code.len()).unwrap();
        local.add(0.017, &code);
        let (read, phase) = local.decode().unwrap();
        assert_eq!(read.payload_bytes().unwrap().as_ref(), data.as_slice());
        assert!((phase + 1.234).abs() < 1e-12);
        local.0[33][0] *= -1.;
        local.0[33][1] *= -1.;
        assert!(local.decode().is_none());
        assert!(Modes::zeros(0).unwrap().decode().is_none());
    }
}
