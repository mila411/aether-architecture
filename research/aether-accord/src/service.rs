//! Put the deforming sample inside Vigil's one-aperture receiver.
//! The location of one balanced splitter distinguishes Early and Late.
use crate::{eye::compare, *};
use aether_vigil::circulation::ROUTE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Straight,
    Early,
    Late,
}
impl Mode {
    pub const ALL: [Self; 3] = [Self::Straight, Self::Early, Self::Late];
    pub fn name(self) -> &'static str {
        match self {
            Self::Straight => "straight",
            Self::Early => "early",
            Self::Late => "late",
        }
    }
    pub fn transmit(self, s: &mut Section, x: Ray) -> (Ray, f64) {
        match self {
            Self::Straight => (x, 0.),
            _ => {
                let p = s.pass(x, DARK);
                (p.through, p.loss())
            }
        }
    }
}

pub struct Receiver {
    pub mode: Mode,
    pub line: Guide,
    pub sample: Section,
    pub body: Witness,
}

pub const WIDTH: usize = ROUTE + 16;
impl Receiver {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            line: Guide::new(ROUTE),
            sample: Section::default(),
            body: Witness::default(),
        }
    }
    pub fn energy(&self) -> f64 {
        self.line.energy() + self.sample.energy() + self.body.motion.energy()
    }
    /// The only live input is a signed field. Rows 14 and 15 report the
    /// cavity and mechanical state to an auditor after the encounter.
    pub fn contact(&mut self, mouth: Ray) -> [Ray; WIDTH] {
        let (raw, heat) = self.mode.transmit(&mut self.sample, self.line.exit());
        let (reference, late) = if self.mode == Mode::Late {
            raw.mix(DARK, 0.5)
        } else {
            (raw, DARK)
        };
        let visit = compare(&mut self.body, reference, mouth);
        let y = visit.body;
        let (a, b) = DARK.mix(y.report, 0.5);
        let (sent, routed) = DARK.mix(a, 0.5);
        let (c, u) = DARK.mix(b, 0.5);
        let (kept, v) = if self.mode == Mode::Late {
            (c, late)
        } else {
            DARK.mix(c, 0.5)
        };
        self.line.advance(kept);
        let mut frame = [DARK; WIDTH];
        frame[..16].copy_from_slice(&[
            sent,
            routed,
            visit.load,
            reference,
            visit.sum,
            visit.input,
            y.reflection,
            y.tap,
            y.report,
            y.dump,
            u,
            v,
            self.body.motion.near,
            self.body.motion.far,
            self.sample.held,
            Ray(Pair(self.sample.q, self.sample.p), Pair(heat, 0.)),
        ]);
        frame[16..].copy_from_slice(self.line.fields());
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_vigil::{optics::Vigil, returning::listen};
    #[test]
    fn straight_matches_the_original_vigil_record() {
        let mut old = Vigil::new(ROUTE);
        let mut new = Receiver::new(Mode::Straight);
        for i in 0..384 {
            let light = phase(H + V.turn(1.), i as f64);
            let o = listen(&mut old, light);
            let n = new.contact(light);
            assert_eq!(o[..14], n[..14]);
            assert_eq!(o[14..], n[16..]);
        }
    }
}
