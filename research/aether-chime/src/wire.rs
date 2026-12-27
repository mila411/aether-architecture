//! Live transducers. A quiet interval and the end of a stream produce
//! no events. Only the right dial can advance the waiting process.
use crate::{
    arm::{self, Arm, Light, Route},
    listen::{Calibration, Reader},
    spacing, Result, CATCH,
};
use aether_yoke::joint::Bearing;
pub fn apparatus(name: &str) -> Result<Arm> {
    match name {
        "tuned" => Ok(arm::tuned()),
        "sounding" => Ok(arm::sounding()),
        "quiet" => Ok(arm::quiet()),
        "matched" => Ok(Arm::default()),
        _ => Err("use tuned, sounding, quiet or matched"),
    }
}
pub fn prepare(name: &str, use_of_power: &str) -> Result<Arm> {
    let mut post = apparatus(name)?;
    post.route = match use_of_power {
        "shaft" => Route::Shaft,
        "clutch" => Route::Clutch,
        "idle" => Route::Idle,
        "heat" => Route::Heat,
        "held" => {
            post.release = false;
            Route::Shaft
        }
        _ => return Err("use shaft, clutch, idle, heat or held"),
    };
    Ok(post)
}
/// An assumed material setting. The reader never receives a route.
pub fn calibrate(name: &str) -> Result<Calibration> {
    let post = apparatus(name)?;
    let Bearing::Free { inertia, drag } = post.bearing else {
        return Err("free bearing required");
    };
    Ok(Calibration {
        inertia,
        drag,
        load: post.load,
        muffler: post.muffler,
        ..Calibration::default()
    })
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    Echo,
    Change,
    Bill,
    Need,
    Budget,
}
pub fn rule(name: &str) -> Result<Rule> {
    match name {
        "echo" => Ok(Rule::Echo),
        "change" => Ok(Rule::Change),
        "bill" => Ok(Rule::Bill),
        "need" => Ok(Rule::Need),
        "budget" => Ok(Rule::Budget),
        _ => Err("use echo, change, bill, need or budget"),
    }
}
pub struct Meter {
    reader: Reader,
    rule: Rule,
    h: f64,
    dose: f64,
    emitted: bool,
    tick: Option<f64>,
}
impl Meter {
    pub fn new(n: usize, spec: Calibration, rule: Rule, pitch: usize) -> Result<Self> {
        if pitch == 0 {
            return Err("use a positive pitch");
        }
        Ok(Self {
            reader: Reader::new(n, spec)?,
            rule,
            h: spacing(n)?,
            dose: 0.,
            emitted: false,
            tick: Some(pitch as f64),
        })
    }
    /// A tie on one sampled strip is unresolved. End the run there.
    pub fn hear(&mut self, wave: Light, dial: f64) -> Result<Option<&'static str>> {
        if !dial.is_finite() || !wave.channels().iter().all(|x| x.abs() <= 64.) {
            return Err("invalid right sample");
        }
        let tick = self.tick.is_some_and(|p| dial >= p);
        let fire = if self.emitted {
            false
        } else if self.rule == Rule::Echo {
            self.dose += self.h * wave.received[2].powi(2);
            self.dose >= CATCH
        } else {
            let r = self.reader.hear(wave)?;
            match self.rule {
                Rule::Change => r.change(),
                Rule::Bill => r.paid(),
                Rule::Need => r.necessary(),
                Rule::Budget => r.budget(),
                Rule::Echo => unreachable!(),
            }
        };
        match (fire, tick) {
            (true, true) => Err("unresolved work and tick order"),
            (true, false) => {
                self.emitted = true;
                Ok(Some("W"))
            }
            (false, true) => {
                self.tick = None;
                Ok(Some("T"))
            }
            (false, false) => Ok(None),
        }
    }
}
