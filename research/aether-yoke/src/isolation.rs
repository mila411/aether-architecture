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

/// The fixed-flight silent arm with the two bearing constants varied
/// independently. The right load always absorbs its return separately.
pub fn bearing_pair(inertia: f64, drag: f64, n: usize) -> Result<[Separated; 2]> {
    let mut rig = named("full", n)?;
    rig.bearing = Bearing::Free { inertia, drag };
    rig.terminate[0] = true;
    let on = rig.separate(None)?;
    rig.feed[0] = 0.;
    Ok([rig.separate(None)?, on])
}

impl Separated {
    /// Give every remaining optical and mechanical store and all unused
    /// bridge work to a single possible event. Even the springs count.
    /// No further light can be launched by a clock after both releases.
    pub fn available(&self) -> f64 {
        self.before_release() + self.posts.account.springs
    }
    fn before_release(&self) -> f64 {
        let a = self.posts.account;
        a.reserve + a.upstream + a.in_spur + a.downstream + a.strain + a.spin
    }
    fn resolved(&self, margin: f64) -> bool {
        let a = self.posts.account;
        margin.is_finite()
            && margin > 0.
            && a.overshoot.max(a.bridge_error).max(a.error.abs()) < margin
    }
    /// Before a first closure, neither spring can emit. Even an
    /// arbitrarily long wait cannot supply the triggering dose if
    /// the better funded hand cannot buy it from every other store.
    pub fn first_blocked(&self, margin: f64) -> bool {
        let r = &self.posts;
        self.resolved(margin)
            && r.rig.rule == Rule::Energy
            && r.hands.iter().all(|h| {
                h.closure.is_none() && h.local.dose + self.before_release() + margin < r.rig.fee
            })
    }

    /// A conservative future bound. Keep even inaccessible stores
    /// unless we have excluded both shutters' first closure.
    pub fn reachable(&self, margin: f64) -> f64 {
        if self.first_blocked(margin) {
            self.before_release()
        } else {
            self.available()
        }
    }

    /// Bound a future *energy* closure. A signed displacement cannot
    /// be bounded in the same way over an unlimited duration.
    pub fn left_cannot_close(&self, margin: f64) -> bool {
        let r = &self.posts;
        let h = r.hands[0];
        self.resolved(margin)
            && r.rig.rule == Rule::Energy
            && h.closure.is_none()
            && h.local.dose + self.reachable(margin) + margin < r.rig.fee
    }
    /// No spring light can ever enter the initially dark spring mode
    /// if both closures are excluded. Otherwise require a terminated
    /// left bill and a non-recycling right load. There is no surplus
    /// on the left before its first stroke, hence no double spending.
    pub fn verdict(&self, margin: f64) -> Option<bool> {
        let r = &self.posts;
        if !self.resolved(margin) {
            return None;
        }
        if (self.first_blocked(margin) || (r.rig.terminate[0] && r.rig.feed[1] == 0.))
            && r.hands[0].local.shaft + self.reachable(margin) + margin < STROKE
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
