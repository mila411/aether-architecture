//! An inertial observer, a light clock and four arms made of the same matter.
//!
//! [Bench] and [Optics] are the experimental apparatus. Only a [Port]
//! reaches the [Observer]. An independent analysis can start from [Counts]
//! without having a bench, units, a wind vector or a copy of the ruler.
//!
//! ```
//! use aether_optics::{Material, Wind, observer::{Bench, Ruler}};
//! let m = Material::REFERENCE;
//! let lab = Bench::new(m, Wind::STILL, [0.6, 0.], 0., 1.)?;
//! let rigid = lab.light(Ruler::RIGID)?.expose(4095)?.rigid_fit()?;
//! assert!(rigid.bounds[0] < 0.6 && rigid.bounds[1] > 0.6);
//! let settled = lab.relax(m)?;
//! let local = lab.light(settled.ruler)?.expose(4095)?;
//! assert_eq!(local.returns, [2047; 4]);
//! assert!(local.rigid_fit()?.axis_rad.is_none());
//! # Ok::<(), &'static str>(())
//! ```

mod colours;
mod reader;
mod ruler;
pub use colours::{ColourFit, ColourScan};
pub use reader::{Counts, Observer, Port, RigidFit};
pub use ruler::{Equilibrium, Ruler};

use crate::{Material, Wind};
use std::f64::consts::FRAC_1_SQRT_2 as D;

/// The moving instrument in a homogeneous patch. In its translating axes,
/// the material passes at `wind`. The origin drops out of every flight.
#[derive(Clone, Copy, Debug)]
pub struct Bench {
    light: Material,
    wind: Wind,
    length_m: f64,
}

impl Bench {
    /// Speeds are fractions of c₀ in laboratory axes. The bearing rotates
    /// the instrument counterclockwise. The observer knows none of these.
    pub fn new(
        light: Material,
        drift: Wind,
        velocity: [f64; 2],
        bearing_rad: f64,
        length_m: f64,
    ) -> Result<Self, &'static str> {
        if !(length_m.is_finite() && length_m > 0. && bearing_rad.is_finite()) {
            return Err("expected a finite bearing and positive finite ruler length");
        }
        let [wx, wy] = drift.components();
        let [vx, vy] = velocity;
        let (s, c) = bearing_rad.sin_cos();
        let wind = Wind::new(c * (wx - vx) + s * (wy - vy), c * (wy - vy) - s * (wx - vx))?;
        if wind.speed() >= light.speed() {
            return Err("the clock needs a two-way optical path");
        }
        Ok(Self {
            light,
            wind,
            length_m,
        })
    }

    /// Clock and probes use a single mode, with ideal co-moving reflectors.
    pub fn light(self, ruler: Ruler) -> Result<Optics, &'static str> {
        self.exchange(ruler, self.light, self.light)
    }

    /// Four closed single-mode paths sharing the same local clock.
    /// Specify the intermediate reflection points of each path in the
    /// translating frame, in units of the initial ruler length. Use
    /// [Ruler::mark] to deform as much of the apparatus as required.
    /// Each path starts and ends at the central observer. Only the final
    /// return reaches that port. These arbitrary paths need not satisfy
    /// the equal-arm hypotheses of [Counts::rigid_fit].
    pub fn circuits(
        self,
        clock: Ruler,
        paths: [&[[f64; 2]]; 4],
        ticks: u16,
    ) -> Result<Counts, &'static str> {
        let mut periods = [0.; 4];
        for (period, marks) in periods.iter_mut().zip(paths) {
            let mut last = [0.; 2];
            for next in marks.iter().copied().chain([[0.; 2]]) {
                let d = [
                    (next[0] - last[0]) * self.length_m,
                    (next[1] - last[1]) * self.length_m,
                ];
                *period += self.wind.flight(self.light, d)?.seconds;
                last = next;
            }
        }
        count(self.light(clock)?.clock_seconds(), periods, ticks)
    }

    /// Optional hypothesis: two optical modes share the rest frame but
    /// can have different speeds. An ideal converter at the far mark
    /// selects the return mode. The clock always retains its own mode.
    pub fn exchange(
        self,
        ruler: Ruler,
        outbound: Material,
        inbound: Material,
    ) -> Result<Optics, &'static str> {
        let path = |mark, out, back| -> Result<[f64; 2], &'static str> {
            let d = ruler.mark(mark).map(|x| x * self.length_m);
            let go = self.wind.flight(out, d)?;
            let home = self.wind.flight(back, d.map(|x| -x))?;
            let pair = [go.seconds, home.seconds];
            if !(pair[0] + pair[1]).is_normal() {
                return Err("unrepresentable optical period");
            }
            Ok(pair)
        };
        let clock = path([0., -0.5], self.light, self.light)?;
        let mut arms = [[0.; 2]; 4];
        for (leg, mark) in arms.iter_mut().zip([[1., 0.], [D, D], [0., 1.], [-D, D]]) {
            *leg = path(mark, outbound, inbound)?;
        }
        Ok(Optics { clock, arms })
    }
}

/// External diagnostics for uniformly translating endpoints. Each pair
/// gives the outgoing and returning durations in seconds. These values
/// never enter the observer. The two legs are independent wavefront
/// intersections calculated by [Wind::flight].
#[derive(Clone, Copy, Debug)]
pub struct Optics {
    clock: [f64; 2],
    arms: [[f64; 2]; 4],
}

impl Optics {
    pub fn clock_seconds(self) -> f64 {
        self.clock[0] + self.clock[1]
    }

    pub fn legs_seconds(self) -> [[f64; 2]; 4] {
        self.arms
    }

    /// Five pulses leave together. On return, each pulse starts a new
    /// round trip along its path. The gate is closed by the observer.
    /// Scheduling the k-th arrival as k periods avoids accumulated drift.
    pub fn expose(self, ticks: u16) -> Result<Counts, &'static str> {
        count(self.clock_seconds(), self.arms.map(|[a, b]| a + b), ticks)
    }
}

fn count(clock: f64, seconds: [f64; 4], ticks: u16) -> Result<Counts, &'static str> {
    let mut observer = Observer::new(ticks)?;
    let periods = seconds.map(|t| t / clock);
    if !periods.iter().all(|p| p.is_normal()) {
        return Err("unrepresentable ratio of optical periods");
    }
    let ports = [Port::X, Port::Diagonal, Port::Y, Port::AntiDiagonal];
    let mut lap = [1_u32; 4];
    // Each detector latches a whole-cycle count once per local
    // clock click. No relative ordering within one latch is retained.
    for tick in 1..=ticks {
        let end = f64::from(tick) * (1. + 512. * f64::EPSILON);
        for i in 0..4 {
            while f64::from(lap[i]) * periods[i] <= end {
                observer.receive(ports[i])?;
                lap[i] += 1;
            }
        }
        if let Some(record) = observer.receive(Port::Clock)? {
            return Ok(record);
        }
    }
    Err("clock failed to close the exposure")
}
