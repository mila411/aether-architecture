//! Harp's independent histories, each made on its own road. Only this
//! bench knows that it may exchange springs, or which world it made.
use aether_harp::{
    lab::{Control, Lab},
    rig::prepare,
    Reading, Result, Setup, Spring,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum History {
    Live,
    Once,
    Late,
    Bare,
}
pub const HISTORIES: [History; 4] = [History::Live, History::Once, History::Late, History::Bare];
impl History {
    pub fn name(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Once => "once",
            Self::Late => "late",
            Self::Bare => "bare",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        HISTORIES
            .into_iter()
            .find(|a| a.name() == s)
            .ok_or("invalid history")
    }
}
pub fn nominal(n: usize) -> Setup {
    prepare("duet", n).unwrap()
}
#[derive(Clone, Debug)]
pub struct Road {
    pub lab: Lab,
    pub history: History,
    pub first: Option<usize>,
    pub change: Option<usize>,
    gap: f64,
    pad: f64,
    past_gap: bool,
}
impl Road {
    pub fn new(mut s: Setup, history: History) -> Result<Self> {
        let Spring::Guarded { omega, gap, pad } = s.load.spring else {
            return Err("expected prepared stop");
        };
        if matches!(history, History::Late | History::Bare) {
            s.load.spring = Spring::Harmonic { omega }
        }
        Ok(Self {
            lab: Lab::new(s),
            history,
            first: None,
            change: None,
            gap,
            pad,
            past_gap: false,
        })
    }
    pub fn step(&mut self) -> Result<Reading> {
        let plane = self.lab.step();
        if self.first.is_some() && (self.change.is_some() || self.history == History::Live) {
            return Ok(plane);
        }
        let w = self.lab.world();
        let gap_open = w.pairs().iter().all(|p| p.q <= self.gap);
        if !gap_open {
            self.past_gap = true;
            if matches!(w.setup().load.spring, Spring::Guarded { .. }) {
                self.first.get_or_insert(self.lab.tick);
            }
        } else if self.past_gap
            && self.change.is_none()
            && matches!(self.history, History::Once | History::Late)
        {
            let before = w.receiver_energy();
            self.lab = if self.history == History::Once {
                self.lab.control(Control::Lift)?
            } else {
                self.lab.fit_slack_stop(self.gap, self.pad)?
            };
            assert_eq!(before, self.lab.world().receiver_energy());
            self.change = Some(self.lab.tick);
        }
        Ok(plane)
    }
}
