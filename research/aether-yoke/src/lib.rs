#![forbid(unsafe_code)]
//! Two line ends share a moving constraint. The outputs pay for its motion.
pub mod blind;
pub mod cases;
mod drive;
pub mod hand;
pub mod isolation;
pub mod joint;
pub mod order;
mod transport;
pub mod wire;
pub use aether_reed::{contact::Rule, fold::Slide, Result};
pub use aether_shuttle::shuttle::{CUT, STROKE};
use joint::Bearing;
pub use transport::{Account, Frame, Prefix, Run};

/// The material used in Reed's premature receipt experiment.
pub const SOFT: Slide = Slide {
    stiffness: 0.25,
    drag: 0.75,
    skew: 0.,
};
pub const DRIFT: f64 = 0.25;
pub const COST: f64 = 0.0095;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rig {
    pub n: usize,
    pub bearing: Bearing,
    pub slide: Option<Slide>,
    pub rule: Rule,
    pub fee: f64,
    /// Release each spring on its own closure. A false entry holds the charge.
    pub release: [bool; 2],
    /// Fraction of received spring power that each local shaft accepts.
    pub feed: [f64; 2],
    /// Terminate the named shaft's paid bill at launch. Its fee is
    /// still spent. The spring remains free to use its own line.
    pub terminate: [bool; 2],
    pub reverse: bool,
    reflected: bool,
}

impl Rig {
    pub fn new(n: usize, bearing: Bearing) -> Self {
        Self {
            n,
            bearing,
            slide: Some(SOFT),
            rule: Rule::Energy,
            fee: COST,
            release: [true; 2],
            feed: [1.; 2],
            terminate: [false; 2],
            reverse: false,
            reflected: false,
        }
    }
    pub(crate) fn arm(self, i: usize) -> usize {
        i ^ usize::from(self.reflected)
    }

    /// Reflect the assembled rig. The slide spur turns with its support,
    /// so its drift relative to its own outward direction is unchanged.
    /// The matched source is wired to the exchanged physical ends.
    pub fn mirrored(mut self) -> Self {
        self.reflected = !self.reflected;
        self.feed.swap(0, 1);
        self.terminate.swap(0, 1);
        self.release.swap(0, 1);
        if let Bearing::Locked(a) = self.bearing {
            self.bearing = Bearing::Locked(if a < -std::f64::consts::FRAC_PI_2 {
                -std::f64::consts::FRAC_PI_2 - a
            } else {
                std::f64::consts::FRAC_PI_2 - a
            });
        }
        self
    }
    fn clock(self) -> Result<Run> {
        if !self.n.is_power_of_two()
            || !(64..=4096).contains(&self.n)
            || !(1e-5..=0.125).contains(&self.fee)
            || !self.feed.iter().all(|f| (0.0..=1.).contains(f))
        {
            return Err("unsupported mesh, fee or feedback");
        }
        transport::sweep(self, None, true)
    }
    /// Keep the launching clock on its own slide. The second run carries
    /// bills and replies only. It has no local clock of its own. The two
    /// physical accounts are kept separate.
    pub fn separate(self, report: Option<Slide>) -> Result<isolation::Separated> {
        let clock = self.clock()?;
        let drive = drive::from_lamps(self, clock.triggers()?)?;
        let posts = transport::sweep(
            Self {
                slide: report,
                ..self
            },
            Some(&drive),
            false,
        )?;
        Ok(isolation::Separated { clock, posts })
    }
    pub fn run(self) -> Result<Run> {
        let lamps = self.clock()?.triggers()?;
        let drive = drive::from_lamps(self, lamps)?;
        let run = transport::sweep(self, Some(&drive), true)?;
        if run.triggers()? != lamps {
            return Err("a release moved its own trigger");
        }
        Ok(run)
    }
}
