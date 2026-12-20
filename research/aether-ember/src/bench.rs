//! Experiments around an already assembled device. Only the bench sees
//! these intervention times and scores. The intact case has no intervention.
use crate::{
    device::{matched, sleeper, Ember, Reading, LIT},
    duet::Duet,
    junction::{Beams, Pair},
    transport::{Contact, Pace, UNIT},
    Source,
};

#[derive(Clone, Copy, Debug)]
pub enum Shutter {
    None,
    Exchange,
    Forward,
    Tap,
    BothTaps,
    Outgoing,
    All,
}
impl Shutter {
    pub fn fields(self, i: usize) -> [f64; 2] {
        match self {
            Self::Exchange => [0., 1.],
            Self::Forward if i == 0 => [0., 1.],
            Self::Tap if i == 0 => [1., 0.],
            Self::BothTaps => [1., 0.],
            Self::Outgoing if i == 0 => [0., 0.],
            Self::All => [0., 0.],
            _ => [1., 1.],
        }
    }
}

pub const SCENES: &[&str] = &[
    "natural",
    "shutter",
    "permanent",
    "forward",
    "tap",
    "both_taps",
    "outgoing",
    "all",
    "late_tap",
    "one_born",
    "equal",
    "opposite",
    "cold",
    "no_barrier",
    "passive",
    "early",
    "offset",
    "rough",
    "jitter",
    "local",
    "local_cut",
    "reverse",
];

#[derive(Debug, Clone, Copy)]
pub struct Trial {
    pub pair: Duet,
    pub tap_flight: [u64; 2],
    pub pace: Pace,
    pub gaps: [usize; 3],
    pub body: Source,
    pub shutter: Shutter,
    /// Start and duration in nominal contacts. Only the lab uses them.
    pub start: u64,
    pub duration: u64,
}
impl Default for Trial {
    fn default() -> Self {
        Self {
            pair: matched(64.),
            tap_flight: [UNIT; 2],
            pace: Pace::fixed(UNIT, 0),
            gaps: [1, 2, 2],
            body: sleeper(),
            shutter: Shutter::None,
            start: 4096,
            duration: 2048,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub at: u64,
    pub beams: Beams,
    pub reading: Reading,
    pub active: f64,
    pub reserve: f64,
}
#[derive(Default, Debug)]
pub struct ResultRow {
    pub first: u64,
    pub last: u64,
    pub spells: usize,
    pub lit: usize,
    pub peak: f64,
    pub used: f64,
    pub spent: [u64; 2],
    pub depleted: u64,
    pub dark: f64,
    pub bright: f64,
    pub glow: f64,
    pub late_glow: f64,
    pub after_input: f64,
    pub after_glow: f64,
    pub after_work: f64,
    pub turns: usize,
    pub initial: f64,
    pub escaped: f64,
    pub stored: f64,
    pub error: f64,
}

impl Trial {
    pub fn scene(name: &str) -> Result<Self, &'static str> {
        let mut s = Self::default();
        match name {
            "natural" => {}
            "shutter" => s.shutter = Shutter::Exchange,
            "permanent" => {
                s.shutter = Shutter::Exchange;
                s.duration = 200_000;
            }
            "forward" => s.shutter = Shutter::Forward,
            "tap" => s.shutter = Shutter::Tap,
            "both_taps" => s.shutter = Shutter::BothTaps,
            "outgoing" => s.shutter = Shutter::Outgoing,
            "all" => s.shutter = Shutter::All,
            "late_tap" => s.tap_flight[1] += UNIT,
            "one_born" => {
                s.shutter = Shutter::Outgoing;
                s.start = 0;
                s.duration = 200_000;
            }
            "opposite" => s.pair.sources[1].kick *= -1.,
            "equal" => {
                s.pair.sources[1] = s.pair.sources[0];
                s.pair.paces[1] = s.pair.paces[0];
            }
            "cold" => s.gaps = [0; 3],
            "no_barrier" => s.body.barrier = 0.,
            "passive" => {
                s.body.fuel = 0.;
                s.shutter = Shutter::Exchange;
            }
            "early" => {
                s.start = 250;
                s.shutter = Shutter::Exchange;
            }
            "offset" => s.pair.paces[1].offset += 15 * UNIT,
            "rough" | "jitter" => {
                for (p, seed) in s.pair.paces.iter_mut().zip([7, 871]) {
                    p.jitter = if name == "rough" { 120 } else { 12 };
                    p.seed = seed;
                }
            }
            "local" | "local_cut" => {
                s.pace = Pace::fixed(1019, 53);
                if name == "local_cut" {
                    s.shutter = Shutter::Exchange;
                }
            }
            "reverse" => s.pair.reverse_ties = true,
            _ => return Err("unknown scene"),
        }
        Ok(s)
    }
    pub fn path(&self, c: Contact) -> [f64; 2] {
        let k = c.end / UNIT;
        if (self.start..self.start.saturating_add(self.duration)).contains(&k) {
            self.shutter.fields(c.site)
        } else {
            [1.; 2]
        }
    }

    /// Integrate to a fixed audit horizon, independent of any detection.
    pub fn run(
        &self,
        horizon: u64,
        mut observe: impl FnMut(Sample),
    ) -> Result<ResultRow, &'static str> {
        let mut pair = Pair::new(self.pair, self.tap_flight)?;
        let mut rig = Ember::new(self.gaps, self.body)?;
        let mut c = self.pace.clock()?;
        let mut report = ResultRow {
            initial: pair.stored() + rig.stored(),
            ..Default::default()
        };
        let mut hot = false;
        let mut ports = [0.; 3];
        let mut lead = None;
        let mut contacts = 0;
        while c.end() <= horizon {
            let at = c.end();
            let beams = pair.exposure(c.start(), at, |p| self.path(p))?;
            let reading = rig.step(beams)?;
            let g = reading.glow;
            let q = g.field * g.field;
            report.escaped += reading.exported;
            report.bright += beams.bright * beams.bright;
            report.dark += beams.dark * beams.dark;
            report.glow += q;
            report.peak = report.peak.max(g.load);
            if at > horizon.saturating_sub(4096 * UNIT) {
                report.late_glow += q;
            }
            if rig.witness.fuel() == 0. && g.work > 0. && report.depleted == 0 {
                report.depleted = at;
            }
            if pair
                .spent
                .into_iter()
                .all(|s| s.is_some_and(|t| t + 1024 * UNIT < at))
            {
                report.after_input += beams.dark * beams.dark;
                report.after_glow += q;
                report.after_work += g.work;
            }
            if g.load >= LIT {
                report.lit += 1;
                if !hot {
                    report.spells += 1;
                }
                if report.first == 0 {
                    report.first = at;
                }
                report.last = at;
            }
            hot = g.load >= LIT;
            contacts += 1;
            for (p, y) in ports.iter_mut().zip(reading.ports) {
                *p += y * y;
            }
            if contacts == 240 {
                let next = (0..3)
                    .find(|&i| (0..3).all(|j| i == j || ports[i] - ports[j] > 3.2958984375e-8))
                    .filter(|_| ports.iter().sum::<f64>() > 240. * 1e-7);
                if next.is_some() && lead.is_some() && lead != next {
                    report.turns += 1;
                }
                lead = next;
                contacts = 0;
                ports = [0.; 3];
            }
            observe(Sample {
                at,
                beams,
                reading,
                active: pair.fuel(),
                reserve: rig.witness.fuel(),
            });
            c.advance();
        }
        report.spent = pair.spent.map(Option::unwrap_or_default);
        report.used = self.body.fuel - rig.witness.fuel();
        report.escaped += pair.exported;
        report.stored = pair.stored() + rig.stored();
        report.error = (report.initial - report.escaped - report.stored).abs();
        Ok(report)
    }
}
