//! Each load sees one report field and one discharging spring field.
//! Nothing in either measurement names a sender.
use crate::{
    joint::{power, Field},
    Result, Rig, Rule, STROKE,
};
use aether_reed::contact::MASS;
use aether_shuttle::combined::GAIN;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Beam {
    pub clock: [f64; 4],
    pub lines: Field,
}
impl Beam {
    pub fn power(self) -> f64 {
        self.clock.iter().map(|x| x * x).sum::<f64>() + power(self.lines)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Local {
    pub dial: f64,
    pub mass: f64,
    pub shaft: f64,
    pub travel: [f64; 2],
    pub dose: f64,
    pub reply: f64,
}

/// The numerical dates are labels for the external comparison only.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hand {
    pub local: Local,
    pub velocity: f64,
    pub clock_heat: f64,
    pub sent: f64,
    pub caught: f64,
    pub held: f64,
    pub recycled: f64,
    pub stroke: Option<f64>,
    pub closure: Option<f64>,
    pub energy: Option<f64>,
    pub displacement: Option<f64>,
    pub first_return: Option<f64>,
    pub position_at_closure: Option<f64>,
}

fn cross(t: f64, h: f64, old: f64, rate: f64, goal: f64) -> Option<f64> {
    (rate > 0. && old < goal && old + h * rate >= goal).then(|| t + ((goal - old) / rate).min(h))
}
impl Hand {
    pub(crate) fn until(self, spec: Rig, field: Field) -> f64 {
        if self.closure.is_some() {
            return f64::INFINITY;
        }
        let [x, y, _] = field;
        let (paid, rate) = match spec.rule {
            Rule::Travel => (self.local.travel[0], x),
            Rule::Energy => (self.local.dose, x * x + y * y),
        };
        if rate > 0. {
            (spec.fee - paid) / rate
        } else {
            f64::INFINITY
        }
    }

    /// Keep Reed's clock transducer and three taps. They press on
    /// the fold and bypass the angular joint.
    pub(crate) fn tick(&mut self, side: usize, incoming: [f64; 4], h: f64) -> [f64; 4] {
        let m = MASS[side];
        let [wave, second, through, third] = incoming;
        let a = GAIN * wave;
        let b = (2. * m * self.velocity + h * a) / (4. * m + h);
        let tap = (((1. - GAIN) * (1. + GAIN)) / 3.).sqrt() * wave;
        self.velocity += h * (a - b) / m;
        self.local.mass += 2. * h * b;
        self.local.dial += h * (a + b);
        self.clock_heat += h * ((a - b).powi(2) + tap * tap + second * second + third * third);
        [b, tap, tap, through]
    }

    pub(crate) fn work(
        &mut self,
        spec: Rig,
        i: usize,
        t: f64,
        h: f64,
        current: f64,
        input: Field,
    ) -> Result<Field> {
        let [x, y, z] = input;
        let recycled = spec.feed[i] * z * z;
        let power = current + recycled;
        let bill = spec.fee * power / (STROKE + spec.fee);
        if !(0.0..=1.).contains(&bill) {
            return Err("report transducer saturated");
        }
        let near = power - bill;
        let rate = x * x + y * y;
        let a = &mut self.local;
        self.energy = self.energy.or_else(|| cross(t, h, a.dose, rate, spec.fee));
        self.displacement = self
            .displacement
            .or_else(|| cross(t, h, a.travel[0], x, spec.fee));
        self.stroke = self.stroke.or_else(|| cross(t, h, a.shaft, near, STROKE));
        self.first_return = self
            .first_return
            .or_else(|| cross(t, h, a.reply, z * z, aether_shuttle::shuttle::CATCH));
        let mut discharge = 0.;
        if self.closure.is_none() {
            let closing = match spec.rule {
                Rule::Energy => self.energy,
                Rule::Travel => self.displacement,
            };
            if closing.is_some_and(|d| d < t + h - 2e-11) {
                return Err("unresolved shutter");
            }
            let open = closing.map_or(h, |d| (d - t).clamp(0., h));
            let saved =
                ((a.shaft + open * near - STROKE).max(0.) - (a.shaft - STROKE).max(0.)).max(0.);
            self.caught += saved;
            self.held += saved;
            self.closure = closing;
            self.position_at_closure = closing.map(|_| a.travel[0] + open * x);
        } else if spec.release[i] {
            let sent = -self.held * (-2. * h).exp_m1();
            discharge = (sent / h).sqrt();
            self.held -= sent;
        }
        a.shaft += h * near;
        a.dose += h * rate;
        a.reply += h * z * z;
        a.travel[0] += h * x;
        a.travel[1] += h * y;
        self.sent += h * bill;
        self.recycled += h * recycled;
        Ok([bill, (bill * (1. - bill)).sqrt(), discharge])
    }
}
