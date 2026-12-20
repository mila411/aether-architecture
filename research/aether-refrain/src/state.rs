//! Laboratory interventions and an exact restart format for a single sample.
//! Neither is called during a contact.
use super::{Material, Medium, Mode};
use std::fmt::Write;
use std::str::FromStr;

/// Interventions separate the causes of a successful response. Discarded
/// energy is measured by the laboratory. Nothing is restored automatically.
#[derive(Clone, Copy, Debug)]
pub enum Intervention {
    /// Remove all coherent motion while leaving the thermal spectrum intact.
    Stop,
    /// Empty only the thermal field.
    Drain,
    /// Flatten heat within each arm while preserving its sum.
    Equilibrate,
    /// Exchange heat between the two arms at each frequency until they agree.
    Balance,
    /// Reassign heat to bands in both arms using the same fixed permutation.
    Shuffle,
    /// Rotate the motion at fixed energy by different angles in different bands.
    Dephase,
}

impl Medium {
    pub fn intervene(&mut self, operation: Intervention) {
        let n = self.material.modes;
        if let Intervention::Balance = operation {
            let [left, right] = &mut self.arms;
            for (a, b) in left.iter_mut().zip(right) {
                a.heat = (a.heat + b.heat) / 2.;
                b.heat = a.heat;
            }
            return;
        }
        for arm in &mut self.arms {
            match operation {
                Intervention::Stop => {
                    for m in arm {
                        m.q = 0.;
                        m.p = 0.;
                    }
                }
                Intervention::Drain => {
                    for m in arm {
                        m.heat = 0.;
                    }
                }
                Intervention::Equilibrate => {
                    let mean = arm.iter().map(|m| m.heat).sum::<f64>() / (n as f64);
                    for m in arm {
                        m.heat = mean;
                    }
                }
                Intervention::Shuffle => {
                    let mut j = 7;
                    for i in (1..n).rev() {
                        j = (j * 113 + 31) % (i + 1);
                        let old = arm[i].heat;
                        arm[i].heat = arm[j].heat;
                        arm[j].heat = old;
                    }
                }
                Intervention::Dephase => {
                    for (i, m) in arm.iter_mut().enumerate() {
                        let (s, c) = (i as f64 * (i + 1) as f64 * 1.357).sin_cos();
                        (m.q, m.p) = (c * m.q + s * m.p, c * m.p - s * m.q);
                    }
                }
                Intervention::Balance => unreachable!(),
            }
        }
    }

    /// Self-contained temperature and motion. No age, labels or samples.
    pub fn snapshot(&self) -> String {
        let Material {
            modes,
            loss,
            cooling,
            response,
            exchange,
            band,
            detune,
        } = self.material;
        let mut text =
            format!("refrain-1 {modes} {loss} {cooling} {response} {exchange} {band} {detune}\n");
        for m in self.arms.iter().flatten() {
            writeln!(text, "{:e} {:e} {:e}", m.q, m.p, m.heat).unwrap();
        }
        text
    }

    pub fn restore(text: &str) -> Result<Self, &'static str> {
        fn number<T: FromStr>(part: Option<&str>) -> Result<T, &'static str> {
            part.and_then(|s| s.parse().ok())
                .ok_or("invalid checkpoint value")
        }
        let mut fields = text.split_ascii_whitespace();
        if fields.next() != Some("refrain-1") {
            return Err("unknown checkpoint format");
        }
        let mut m = Self::new(Material {
            modes: number(fields.next())?,
            loss: number(fields.next())?,
            cooling: number(fields.next())?,
            response: number(fields.next())?,
            exchange: number(fields.next())?,
            band: number(fields.next())?,
            detune: number(fields.next())?,
        })?;
        for v in m.arms.iter_mut().flatten() {
            *v = Mode {
                q: number(fields.next())?,
                p: number(fields.next())?,
                heat: number(fields.next())?,
            };
            if v.heat < 0. {
                return Err("negative heat");
            }
        }
        if fields.next().is_some() || !(0.0..=1e18).contains(&m.stock().total()) {
            return Err("invalid checkpoint size or energy");
        }
        Ok(m)
    }
}
