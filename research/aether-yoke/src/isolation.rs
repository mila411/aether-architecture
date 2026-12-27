//! Remove the clock from the bill guide without changing the two
//! launches. The two budgets are disjoint after the first pitches.
use crate::{
    cases::{named, LEVEL},
    joint::Bearing,
    Result, Rule, Run, SOFT, STROKE,
};

pub const SETUPS: &[&str] = &[
    "locked",
    "locked-soft",
    "free",
    "free-soft",
    "mute",
    "light",
    "lighter",
    "light-held",
    "light-travel",
    "light-soft",
    "mute-locked",
    "right-muted",
];
pub struct Separated {
    pub clock: Run,
    pub posts: Run,
}

/// All feedback fractions here apply to the left end only.
pub fn experiment(name: &str, share: f64, n: usize) -> Result<Separated> {
    let mut rig = named("full", n)?;
    rig.feed = [share, 0.];
    let mut post = None;
    match name {
        "locked" | "locked-soft" => rig.bearing = LEVEL,
        "free" | "free-soft" => {}
        "mute" | "light" | "lighter" | "light-held" | "light-travel" | "light-soft"
        | "mute-locked" | "right-muted" => {
            let scale = match name {
                "mute" => 0.01,
                "lighter" => 0.0001,
                _ => 0.001,
            };
            rig.bearing = Bearing::Free {
                inertia: scale,
                drag: scale,
            };
            rig.terminate[0] = true;
            match name {
                "light-held" => rig.release[1] = false,
                "light-travel" => rig.rule = Rule::Travel,
                "mute-locked" => rig.bearing = LEVEL,
                "right-muted" => rig.terminate = [false, true],
                _ => {}
            }
        }
        _ => return Err("unknown isolated guide"),
    }
    if name.ends_with("-soft") {
        post = Some(SOFT);
    }
    rig.separate(post)
}

impl Separated {
    /// Give every remaining optical and mechanical store and all unused
    /// bridge work to a single possible event. Even the springs count.
    /// No further light can be launched by a clock after both releases.
    pub fn available(&self) -> f64 {
        let a = self.posts.account;
        a.reserve + a.upstream + a.in_spur + a.downstream + a.strain + a.spin + a.springs
    }
    fn resolved(&self, margin: f64) -> bool {
        let a = self.posts.account;
        margin.is_finite()
            && margin > 0.
            && a.overshoot.max(a.bridge_error).max(a.error.abs()) < margin
    }
    /// Bound a future *energy* closure. A signed displacement cannot
    /// be bounded in the same way over an unlimited duration.
    pub fn left_cannot_close(&self, margin: f64) -> bool {
        let r = &self.posts;
        let h = r.hands[0];
        self.resolved(margin)
            && r.rig.rule == Rule::Energy
            && h.closure.is_none()
            && h.local.dose + self.available() + margin < r.rig.fee
    }
    /// Before the first stroke no surplus is available on that shaft.
    /// If its bills are terminated and the right shaft never recycles,
    /// the same future joule cannot be counted twice on the left.
    pub fn verdict(&self, margin: f64) -> Option<bool> {
        let r = &self.posts;
        if !self.resolved(margin) {
            return None;
        }
        if r.rig.terminate[0]
            && r.rig.feed[1] == 0.
            && r.hands[0].local.shaft + self.available() + margin < STROKE
        {
            return Some(false);
        }
        r.verdict(0, margin)
    }

    pub fn right_prefix(&self, other: &Self) -> Result<usize> {
        Ok(self
            .clock
            .prefix(&other.clock, 1)?
            .min(self.posts.prefix(&other.posts, 1)?))
    }
}
