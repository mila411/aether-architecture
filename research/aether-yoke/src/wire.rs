//! Local readers alone choose which paid motion reaches the waiting process.
use crate::{order::CATCH, Result, Run};

pub const ADAPTERS: &[&str] = &["closure", "travel", "reply", "shaft"];

impl Run {
    pub fn wire(&self, i: usize, kind: &str, pitch: usize) -> Result<&'static str> {
        let h = self.hands.get(i).ok_or("no such hand")?;
        let tick = pitch as f64;
        if pitch == 0 || h.local.dial < tick {
            return Err("local tick not reached");
        }
        let at = match kind {
            "closure" => h.closure,
            "travel" => h.displacement,
            "shaft" => h.stroke,
            // A payment sent into the shaft is unavailable as a witness.
            "reply"
                if self.rig.feed[i] == 0. && h.caught > 1e-7 && h.local.reply > CATCH + 1e-9 =>
            {
                h.first_return.zip(h.closure).map(|(a, b)| a.max(b))
            }
            "reply" => None,
            _ => return Err("unknown adapter"),
        };
        let Some(t) = at else {
            return Ok("T");
        };
        let y = self.at(i, t).ok_or("missing event")?.dial;
        if (y - tick).abs() < 1e-8 {
            return Err("unresolved local order");
        }
        Ok(if y < tick { "WT" } else { "TW" })
    }

    /// Length of the common prefix of one side's entire sampled record.
    /// The laboratory makes this comparison, never a hand.
    pub fn prefix(&self, other: &Self, i: usize) -> Result<usize> {
        if self.rig.n != other.rig.n || i > 1 {
            return Err("incomparable local files");
        }
        Ok(self.log[i]
            .iter()
            .zip(&other.log[i])
            .take_while(|(x, y)| {
                let bits = |s: &&crate::hand::Local| {
                    [
                        s.dial,
                        s.mass,
                        s.shaft,
                        s.travel[0],
                        s.travel[1],
                        s.dose,
                        s.reply,
                    ]
                    .map(f64::to_bits)
                };
                bits(x) == bits(y)
            })
            .count())
    }
}
