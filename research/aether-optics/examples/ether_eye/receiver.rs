//! Input is only the internal displacement at this mark. The clock hand
//! and the tilt used to detect light are components of the same motion.
use super::record::{Trace, SAMPLES};
use super::Result;
use aether_optics::matter::Clock;

pub const THRESHOLD: f64 = 1e-8;
const PER_TURN: f64 = 32.;

#[derive(Clone, Copy, Default)]
pub struct Receiver {
    previous: Option<([f64; 2], f64)>,
    turns: f64,
    filled: usize,
    samples: Trace,
}

impl Receiver {
    pub fn listen(&mut self, [x, y, z]: [f64; 3]) -> Result {
        if self.filled == SAMPLES {
            return Ok(());
        }
        let dial = [x, y];
        let tilt = z / x.hypot(y).hypot(z);
        if !tilt.is_finite() {
            return Err("invalid local tilt");
        }
        let Some((prev, old)) = self.previous.replace((dial, tilt)) else {
            Clock::start(dial)?;
            if tilt.abs() >= THRESHOLD {
                return Err("missing leading edge");
            }
            return Ok(());
        };
        // Measure an increment only. There is no accumulated dark time.
        let delta = Clock::start(prev)?.read(dial)?;
        self.integrate(old, tilt, delta);
        Ok(())
    }

    // Interpolate in local turns, including the fractional crossing.
    fn integrate(&mut self, old: f64, tilt: f64, delta: f64) {
        if self.filled == 0 {
            if tilt.abs() < THRESHOLD {
                return;
            }
            let level = THRESHOLD.copysign(tilt);
            self.turns = -delta * ((level - old) / (tilt - old));
            self.samples[0] = level;
            self.filled = 1;
        }
        let end = self.turns + delta;
        while self.filled < SAMPLES {
            let target = self.filled as f64 / PER_TURN;
            if target > end {
                break;
            }
            self.samples[self.filled] = old + (tilt - old) * ((target - self.turns) / delta);
            self.filled += 1;
        }
        self.turns = end;
    }

    pub fn trace(self) -> Option<Trace> {
        (self.filled == SAMPLES).then_some(self.samples)
    }

    pub fn incomplete(self) -> bool {
        self.filled > 0 && self.filled < SAMPLES
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn tilted(phase: f64, tilt: f64) -> [f64; 3] {
        let r = (1. - tilt * tilt).sqrt();
        [r * (TAU * phase).cos(), r * (TAU * phase).sin(), tilt]
    }

    #[test]
    fn dark_age_origin_scale_and_sampling_do_not_set_the_local_interval() {
        // A linear ramp of tilt in the observer's own phase, preceded by
        // an arbitrary dark wait. The threshold falls between two samples.
        for (wait, phase, step, scale) in [(0, 0., 0.05, 1.), (75, -0.43, 0.02, 8.)] {
            let mut eye = Receiver::default();
            for i in -wait..=50 {
                let n = i as f64 * step;
                let q = tilted(phase + n, 0.01 * n.max(0.));
                eye.listen(q.map(|q| scale * q)).unwrap();
            }
            for (i, x) in eye.trace().unwrap().into_iter().enumerate() {
                let expected = THRESHOLD + 0.01 * (i as f64 / PER_TURN);
                assert!((x - expected).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn a_dark_or_incomplete_clock_supplies_no_trace() {
        let mut eye = Receiver::default();
        for i in 0..=40 {
            eye.listen(tilted(i as f64 * 0.05, 0.)).unwrap();
        }
        assert!(!eye.incomplete());
        assert_eq!(eye.trace(), None);
        eye.listen(tilted(2.05, -0.001)).unwrap();
        assert!(eye.incomplete());
        assert_eq!(eye.trace(), None);
        assert!(eye.listen(tilted(2.04, -0.001)).is_err());
        assert!(Receiver::default().listen([0.; 3]).is_err());
        assert!(Receiver::default()
            .listen(tilted(0., THRESHOLD * 2.))
            .is_err());
    }
}
