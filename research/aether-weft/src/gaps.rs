//! Records with an unknown beginning and arbitrary omissions. The
//! monitor consumes a subsequence of site zero in a four-triple ring.
//! It has no tick, end condition, sign preference or bound on a gap.
use crate::Result;

fn magnitude(x: i32) -> Result<u32> {
    match x.unsigned_abs() {
        a @ (0 | 2 | 4) => Ok(a),
        _ => Err("outside the four-site observation alphabet"),
    }
}

/// Local transducer. The initial preparation is dark. Only a physical
/// dark input can re-arm it. Silence on a pipe is never such an input.
#[derive(Default)]
pub struct Onset {
    lit: bool,
}
impl Onset {
    pub fn sample(&mut self, x: i32) -> Result<Option<i32>> {
        let on = magnitude(x)? != 0;
        let emit = on && !self.lit;
        self.lit = on;
        Ok(emit.then_some(x))
    }
}

/// Quotients of two languages of closed records. In absolute values
/// the first is {0,4}* union (empty | 0 | 4) 2*. If each message
/// attests a separate dark-to-light transition it becomes 4* union {2}.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Memory {
    #[default]
    Empty,
    First,
    Many,
    Twos,
    Single,
    Excluded,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Record {
    Level,
    Rise,
}
impl Memory {
    pub fn hear(self, record: Record, level: i32) -> Result<Self> {
        use Memory::*;
        let m = magnitude(level)?;
        Ok(match record {
            Record::Level => match (self, m) {
                (Excluded, _) | (Many, 2) | (Twos, 0 | 4) => Excluded,
                (Single, _) => return Err("incompatible reader"),
                (_, 2) => Twos,
                (Empty, _) => First,
                _ => Many,
            },
            Record::Rise => match (self, m) {
                (_, 0) => return Err("a rise must carry light"),
                (Twos | First, _) => return Err("incompatible reader"),
                (Empty, 2) => Single,
                (Empty | Many, 4) => Many,
                _ => Excluded,
            },
        })
    }
    pub fn verdict(self) -> &'static str {
        if self == Self::Excluded {
            "ruled-out"
        } else {
            "possible"
        }
    }
}
