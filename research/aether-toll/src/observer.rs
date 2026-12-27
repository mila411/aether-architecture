//! What survives at one end of an open road?
//! The sender sees two optical samples per strip, without an event label.
use crate::{
    contact::{Material, Motion},
    lab::Trial,
    width, Line, Result,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preparation {
    Together,
    Opposed,
    Dummy,
    Solo,
    Side,
    Fresh,
    Late,
    Edge,
}
impl Preparation {
    pub const ALL: [Self; 8] = [
        Self::Together,
        Self::Opposed,
        Self::Dummy,
        Self::Solo,
        Self::Side,
        Self::Fresh,
        Self::Late,
        Self::Edge,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Together => "together",
            Self::Opposed => "opposed",
            Self::Dummy => "dummy",
            Self::Solo => "solo",
            Self::Side => "side",
            Self::Fresh => "fresh",
            Self::Late => "coast",
            Self::Edge => "edge",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|x| x.name() == s)
            .ok_or("unknown source pair")
    }
    /// Independent inputs measured from launch. Both roads take the same time.
    fn lamps(self, t: f64) -> [f64; 2] {
        if !(0.0..0.25).contains(&t) {
            return [0.; 2];
        }
        match self {
            Self::Together | Self::Dummy => [0.3125, 0.125],
            Self::Opposed => [0.3125, -0.125],
            Self::Solo => [0.3125, 0.],
            Self::Side => [0., 0.125],
            Self::Fresh => [0.; 2],
            Self::Late => [0.25, 0.125],
            Self::Edge if t < 0.125 => [0., 0.25],
            Self::Edge if t < 0.15625 => [0.375, 0.],
            Self::Edge => [0.; 2],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    pub sent: f64,
    pub back: f64,
}
impl Light {
    pub fn same(self, other: Self) -> bool {
        self.sent.to_bits() == other.sent.to_bits() && self.back.to_bits() == other.back.to_bits()
    }
    pub fn quantize(self, scale: f64) -> Self {
        if scale == 0. {
            return self;
        }
        let q = |v: f64| (v * scale).round() / scale;
        Self {
            sent: q(self.sent),
            back: q(self.back),
        }
    }
}

/// A local reader at the mouth of the clamped instrument. The sum of
/// incident and outgoing amplitudes gives the mean velocity. Only the
/// previous two sums survive. Slow reversals or an unresolved fast fall
/// can defeat this exploratory rule.
#[derive(Default)]
pub struct Arrest {
    delay: [f64; 2],
}
impl Arrest {
    pub fn read(&mut self, light: Light) -> Result<bool> {
        if !(-32.0..=32.).contains(&light.sent) || !(-64.0..=64.).contains(&light.back) {
            return Err("invalid optical strip");
        }
        let [older, last] = self.delay;
        let now = light.sent + light.back;
        self.delay = [last, now];
        Ok(last > 0.005 && now <= 0.005 && last.max(older) > 0.05)
    }
}

/// The short optical delay has two cells. A new lamp can fool this edge test.
#[derive(Default)]
pub struct Eye {
    delay: [f64; 2],
}
impl Eye {
    pub fn read(&mut self, light: Light) -> Result<Option<&'static str>> {
        if !(-8.0..=8.).contains(&light.sent) || !(-32.0..=32.).contains(&light.back) {
            return Err("invalid optical strip");
        }
        let [older, last] = self.delay;
        let now = light.back;
        self.delay = [last, now];
        let fall = now < -0.125 && last >= -0.125 && last.max(older) > 0.015625;
        let tick = now >= 0.375 && last < 0.375;
        Ok(if fall {
            Some("W")
        } else if tick {
            Some("T")
        } else {
            None
        })
    }
}

pub const PING: f64 = 4.;
pub const UNTIL: f64 = 12.;

#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub n: usize,
    pub length: f64,
    pub preparation: Preparation,
    /// The second inquiry is a physical pulse at the near end.
    pub probe: f64,
}
impl Scene {
    pub fn new(n: usize, preparation: Preparation) -> Self {
        Self {
            n,
            length: 1.25,
            preparation,
            probe: -0.5,
        }
    }
    /// Each strip may elicit a new transmission on the next strip. Only
    /// the returned and outgoing light cross this boundary.
    pub fn run(self, mut reader: impl FnMut(Light) -> Result<bool>) -> Result<Visit> {
        let h = width(self.n)?;
        if !(self.probe.abs() <= 2. && (0.125..=1.5).contains(&self.length)) {
            return Err("invalid inquiry");
        }
        let mut outward = Line::new(self.n, self.length)?;
        let mut inward = Line::new(self.n, self.length)?;
        let law = Material::default();
        let die = law.contact()?;
        let mut body = Motion::default();
        let mut visit = Visit::default();
        let mut requests = Vec::new();
        for i in 0..self.n * UNTIL as usize {
            let t = i as f64 * h;
            let mut lamps = self.preparation.lamps(t);
            if (PING..PING + 0.25).contains(&t) {
                lamps[0] += self.probe;
            }
            requests.retain(|&end| t < end);
            lamps[0] += 0.5 * requests.len() as f64;
            if lamps[0].abs() > 4. {
                return Err("too many active sources");
            }
            let light = Light {
                sent: lamps[0],
                back: inward.arriving()[0],
            };
            let input = outward.arriving();
            let s = die.advance(body, input, h)?;
            body = s.after;
            visit.log.record(t, h, input, s);
            visit.source += h * (lamps[0] * lamps[0] + lamps[1] * lamps[1]);
            visit.returned += h * light.back * light.back;
            outward.send(lamps);
            inward.send([s.out[0]]);
            if reader(light)? {
                requests.push(t + h + 0.25);
                visit.retries.push(t + h);
            }
            if t + h == PING {
                visit.rest = body;
                visit.in_flight = outward.energy() + inward.energy();
            }
        }
        let r = &mut visit.log;
        r.body = body;
        r.stored = law.energy(body);
        r.flight = [outward.energy(), inward.energy()];
        if !(r.book.residual(r.stored).abs() < 1e-9
            && r.book.defect < 1e-9
            && visit.residual().abs() < 1e-9)
        {
            return Err("lost energy on the observation road");
        }
        Ok(visit)
    }
    pub fn expose(self) -> Result<(Visit, Vec<Light>)> {
        let mut light = vec![];
        let v = self.run(|s| {
            light.push(s);
            Ok(false)
        })?;
        Ok((v, light))
    }
    pub fn useful(self, r: &Visit) -> usize {
        if self.preparation == Preparation::Dummy {
            0
        } else {
            r.log.strikes.len()
        }
    }
}

#[derive(Default, Debug)]
pub struct Visit {
    pub log: Trial,
    pub rest: Motion,
    pub in_flight: f64,
    pub source: f64,
    pub returned: f64,
    pub retries: Vec<f64>,
}
impl Visit {
    pub fn residual(&self) -> f64 {
        let b = &self.log.book;
        self.source
            - self.returned
            - b.side_out
            - b.seat
            - b.die
            - b.drag
            - b.spread
            - self.log.live()
    }
}
