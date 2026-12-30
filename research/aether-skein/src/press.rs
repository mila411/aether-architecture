//! Choose the material before the first release. The read is the
//! only subsequent operation. Nothing in the chamber labels its past.
use crate::{
    lab::{fibre, pair, Score},
    Chamber, Ports, Result, B,
};

#[derive(Clone, Copy, Debug)]
pub struct Press {
    pub mass: f64,
    pub faster: f64,
    pub weaker: f64,
    pub limit: f64,
}
/// Both readers have the same cold yield cap, weight and elastic law.
/// These two sensitivities alone differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Response {
    Mild,
    Strong,
}
pub const RESPONSES: [Response; 2] = [Response::Mild, Response::Strong];
impl Response {
    pub fn press(self) -> Press {
        let (faster, weaker) = match self {
            Self::Mild => (0.25, 0.25),
            Self::Strong => (15., 3.),
        };
        Press {
            mass: 8.,
            limit: 7.0625,
            faster,
            weaker,
        }
    }
    /// A laboratory counterfactual. Reuse all mechanical and thermal
    /// state and change the response of the centre to its own heat.
    pub fn on(self, w: &Chamber) -> Result<Chamber> {
        let mut r = w.clone();
        let (mut s, q) = w.settings();
        let b = &mut s.materials[B];
        let new = self.press();
        b.faster = new.faster;
        b.weaker = new.weaker;
        r.ports = Ports::new(s, q)?;
        Ok(r)
    }
}

impl Press {
    /// Set kinetic work, even when the pair still moves at the instant
    /// of the probe. Velocity access and sign choice are bench
    /// assumptions. This is a control for a fixed kick.
    pub fn speed_for(w: &Chamber, energy: f64) -> Result<f64> {
        let v = w.heads()[B].v;
        let v2 = 2. * energy / w.materials()[B].mass;
        if !(v2.is_finite() && v2 > 0.) {
            return Err("invalid kinetic dose");
        }
        // Fix the rounding sequence on every worker. The argument 2 W / m
        // is already squared speed. A second square root and platform
        // hypot changed a printed energy residual in the work sweep.
        let target = v.mul_add(v, v2).sqrt();
        // Rationalize when subtraction would lose a small positive kick.
        let delta = if v > 0. {
            v2 / (target + v)
        } else {
            target - v
        };
        if !(delta.is_finite() && delta > 0. && v + delta > v && target.is_finite()) {
            return Err("unrepresentable kinetic dose");
        }
        Ok(delta)
    }

    pub fn write(
        self,
        q: usize,
        law: &str,
        ends: [i8; 2],
        time: usize,
    ) -> Result<(Chamber, Score)> {
        let mut s = pair(ends[0], ends[1], 0, 0., "near")?;
        let m = &mut s.materials[B];
        m.mass = self.mass;
        m.faster = self.faster;
        m.weaker = self.weaker;
        m.limit = self.limit;
        let mut w = Chamber::new(s, q, [fibre(law)?; 2])?;
        let mut score = Score::new(&w);
        let rate = 64 * q;
        for n in 1..=time.checked_mul(rate).ok_or("duration overflow")? {
            let step = w.advance()?;
            score.observe(n, &w, &step);
            if n % rate == 0 {
                score.checkpoint(n, &w)?
            }
        }
        Ok((w, score))
    }
}
