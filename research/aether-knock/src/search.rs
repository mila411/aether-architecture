//! A blind grid with a fixed question. Only the bench knows the site, age,
//! whether the structure could turn and the unasked alternative.
use crate::bench::Watch;
use crate::medium::{Law, Light, Line};
use crate::record::Sample;

pub const EXPOSURES: [f64; 6] = [1. / 128., 1. / 32., 1. / 8., 0.25, 0.5, 1.];
pub const GAINS: [u32; 4] = [16, 64, 256, 4096];
pub const LOOP: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct History {
    pub site: usize,
    pub exposure: f64,
    pub amplitude: f64,
    pub age: usize,
}

#[derive(Clone, Debug)]
pub struct Passage {
    pub tape: Vec<Sample>,
    pub start: f64,
    pub impact: f64,
    pub after: f64,
    pub incident: Light,
    pub emitted: f64,
    pub spinning: bool,
    pub quiet: bool,
}
impl Passage {
    pub fn code(&self, gain: u32) -> Vec<[i32; 2]> {
        self.tape
            .iter()
            .map(|s| {
                let [_, _, a, b] = s.read(gain).expect("finite sample").0;
                [a, b]
            })
            .collect()
    }
}
#[derive(Clone, Debug)]
pub struct Fork {
    pub history: History,
    pub turn: usize,
    pub stopped: bool,
    pub flying: f64,
    pub got: Passage,
    pub dark: Passage,
    pub reverse: Passage,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Active,
    Remnant,
    Other,
}
impl Fork {
    pub fn invert(&mut self) {
        std::mem::swap(&mut self.got, &mut self.reverse);
    }
    pub fn classify(&self, gain: u32) -> Kind {
        let record = self.got.code(gain);
        let dark = self.dark.code(gain);
        let last = record.last().unwrap()[0];
        if last == 0 {
            return Kind::Other;
        }
        if !self.stopped
            && self.got.spinning
            && self.got.emitted > self.dark.emitted.max(0.)
            && last != dark.last().unwrap()[0]
        {
            Kind::Active
        } else if self.stopped && self.got.quiet && self.dark.emitted > 0. && dark == record {
            Kind::Remnant
        } else {
            Kind::Other
        }
    }
}
impl History {
    pub fn stage(self) -> (Line, Watch) {
        self.stage_at(Law::default().subdivisions)
    }
    pub fn stage_at(self, subdivisions: u32) -> (Line, Watch) {
        let law = Law {
            exposure: self.exposure,
            subdivisions,
            ..Law::default()
        };
        assert!(self.site > 0 && self.site <= LOOP / 2 && self.age > 0);
        let mut line = Line::new(LOOP, law);
        let mut w = Watch::default();
        for t in 0..LOOP - self.site - 1 + self.age {
            let x = Light::new(
                if t == LOOP - 2 * self.site {
                    self.amplitude
                } else {
                    0.
                },
                if t == 0 { self.amplitude } else { 0. },
            );
            line.observe(x, false, |i, c| {
                if i == self.site {
                    w.watch(law, t, c);
                }
            });
        }
        (line, w)
    }
    pub fn observe(self, line: &Line, x: f64) -> Passage {
        let mut line = line.clone();
        let law = line.law();
        let mut out = Passage {
            tape: vec![],
            start: law.energy(line.motion()[self.site - 1]),
            impact: 0.,
            after: 0.,
            incident: Light::DARK,
            emitted: 0.,
            spinning: true,
            quiet: true,
        };
        for t in 0..2 * self.site - 1 {
            let sent = if t == 0 {
                Light::new(x, 0.)
            } else {
                Light::DARK
            };
            let got = line.observe(sent, false, |i, c| {
                if i != self.site || t >= self.site {
                    return;
                }
                let pre = law.energy(c.before);
                out.spinning &= pre > law.stiffness;
                out.quiet &= pre < law.stiffness && law.energy(c.after) < law.stiffness;
                if t + 1 == self.site {
                    out.impact = pre;
                    out.incident = c.rays;
                    out.after = law.energy(c.after);
                    out.emitted = -c.deposit();
                }
            });
            out.tape.push(Sample { sent, got });
        }
        out
    }
    pub fn fork(self) -> Option<Fork> {
        self.fork_at(Law::default().subdivisions)
    }
    pub fn fork_at(self, subdivisions: u32) -> Option<Fork> {
        let (line, w) = self.stage_at(subdivisions);
        let turn = w.turned? - w.born? + 1;
        Some(Fork {
            history: self,
            turn,
            stopped: w.lost.is_some(),
            flying: line.flying(),
            got: self.observe(&line, 0.5),
            dark: self.observe(&line, 0.),
            reverse: self.observe(&line, -0.5),
        })
    }
}
pub fn candidates(site: usize, exposure: f64) -> Vec<Fork> {
    (40..=256)
        .flat_map(|i| {
            (4..=16).filter_map(move |age| {
                History {
                    site,
                    exposure,
                    age,
                    amplitude: f64::from(i) / 32.,
                }
                .fork()
            })
        })
        .collect()
}
