//! Laboratory times are integer multiples of 1/20. The material knows
//! neither these times nor the preparation, recording protocol or topology.
use super::*;

pub(super) const FIRST: usize = 150;
pub(super) const LAST: usize = 170;
pub(super) const READ: usize = 175;
pub(super) const END: usize = 400;
pub(super) const GATE: f64 = 2.5;
pub(super) const PROBE: f64 = 1. / 16.;

pub(super) fn time(frame: usize) -> f64 {
    frame as f64 / 20.
}
pub(super) fn instant(frame: Option<usize>) -> String {
    frame.map(|v| time(v).to_string()).unwrap_or_default()
}

pub(super) fn angle(i: usize, n: usize) -> f64 {
    TAU * if 2 * i <= n {
        i as f64
    } else {
        i as f64 - n as f64
    } / n as f64
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(super) struct Form {
    pub regions: usize,
    pub peaks: usize,
    pub raw: usize,
    pub high: f64,
}

impl Form {
    pub fn of(field: &[f64], gate: f64) -> Self {
        let mut out = Self::default();
        let mut left = field[field.len() - 1];
        for (i, &x) in field.iter().enumerate() {
            out.high = out.high.max(x);
            out.regions += usize::from(left <= gate && gate < x);
            if left < x && x >= field[(i + 1) % field.len()] {
                out.raw += 1;
                out.peaks += usize::from(gate < x);
            }
            left = x;
        }
        out
    }
    pub fn one(self) -> bool {
        self.regions == 1 && self.raw == 1 && self.peaks == 1
    }
    pub fn two(self) -> bool {
        self.regions == 2 && self.peaks == 2
    }
    pub fn bridge(self) -> bool {
        self.regions == 1 && self.peaks == 2
    }
    pub fn eyes(self) -> usize {
        if self.two() {
            2
        } else {
            usize::from(self.one())
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Events {
    pub start: bool,
    pub fused: Option<usize>,
    pub divided: Option<usize>,
    pub solo: Option<usize>,
    pub multi: Option<usize>,
    pub pairs: usize,
    pub singles: usize,
    pub bridges: usize,
    pub dim: usize,
    pub episodes: usize,
    pub last_pair: Option<usize>,
    was_single: bool,
}

impl Events {
    pub fn new(pre: Form) -> Self {
        Self {
            start: pre.two(),
            ..Self::default()
        }
    }
    pub fn add(&mut self, k: usize, f: Form) {
        self.pairs += usize::from(f.two());
        self.singles += usize::from(f.one());
        self.bridges += usize::from(f.bridge());
        self.dim += usize::from(f.regions == 0);
        if f.two() {
            self.last_pair = Some(k);
        }
        if !self.start {
            return;
        }
        if f.raw == 1 {
            self.solo.get_or_insert(k);
        }
        if self.solo.is_some() && f.raw >= 2 {
            self.multi.get_or_insert(k);
        }
        if f.one() {
            self.fused.get_or_insert(k);
            self.episodes += usize::from(!self.was_single);
        }
        self.was_single = f.one();
        if self.fused.is_some() && f.two() {
            self.divided.get_or_insert(k);
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Audit {
    pub work: f64,
    pub heat: f64,
    pub stopped: f64,
    pub limited: usize,
    pub activity_error: f64,
    pub light_error: f64,
    pub strain_error: f64,
    pub initial: f64,
}

impl Audit {
    pub fn check(&mut self, b: Budget) -> Result {
        self.activity_error = self.activity_error.max((b.activity - 1.).abs());
        self.light_error = self.light_error.max((b.light + b.stored - 1.).abs());
        self.strain_error = self
            .strain_error
            .max((b.mechanical - self.initial + self.stopped + self.heat - self.work).abs());
        if self
            .activity_error
            .max(self.light_error)
            .max(self.strain_error)
            > 1e-9
        {
            return Err("lost activity, optical energy or oscillator work");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub(super) struct Run {
    pub sea: Medium,
    pub audit: Audit,
    pub frame: usize,
    pub birth: Option<usize>,
    pub pair: Option<usize>,
    pub at_stroke: [usize; 2],
}

#[derive(Clone, Copy)]
pub(super) struct Prep {
    pub law: Law,
    pub ripple: f64,
    pub impulse: f64,
}

impl Prep {
    pub fn new(law: Law) -> Self {
        Self {
            law,
            ripple: 0.02,
            impulse: 0.08,
        }
    }
    pub fn start(self, code: &str) -> Result<Run> {
        self.prepare(code, [true; 2])
    }
    pub fn prepare(self, code: &str, second: [bool; 2]) -> Result<Run> {
        let law = self.law;
        if !law.rate.is_multiple_of(20) {
            return Err("off-cadence law");
        }
        let sea = Medium::new(law, |x| {
            let stream = 0.5 * (1. + self.ripple * x.cos());
            Cell {
                activity: [stream; 2],
                light: [stream; 2],
                ..Cell::default()
            }
        })?;
        let mut run = Run::bare(sea, 0);
        let [a, b] = super::super::fusion::signs(code)?;
        // Compact support and a finite bias replace the old instantaneous
        // displacement. Each window integrates to a peak angular input of
        // +/- 0.08 over 0.1 units of time. Actual transport is dynamical.
        let beam = |x: f64| {
            if x.abs() < 0.8 {
                (0.5 * PI * x / 0.8).cos().powi(2)
            } else {
                0.
            }
        };
        let pulse: Vec<_> = (0..law.cells)
            .map(|i| {
                let x = angle(i, law.cells);
                self.impulse * 10. * (b * beam(x - 0.85) - a * beam(x + 0.85))
            })
            .collect();
        let reverse: Vec<_> = pulse
            .iter()
            .enumerate()
            .map(|(i, x)| {
                if second[usize::from(i * 2 < law.cells)] {
                    -x
                } else {
                    0.
                }
            })
            .collect();
        for k in 1..=READ {
            let input: &[f64] = if k == FIRST || k == FIRST + 1 {
                &pulse
            } else if k == LAST || k == LAST + 1 {
                &reverse
            } else {
                &[]
            };
            run.next(input)?;
            let (f, _) = run.forms();
            if f.one() {
                run.birth.get_or_insert(k);
            }
            if f.two() {
                run.pair.get_or_insert(k);
            }
            if k == FIRST || k == LAST {
                run.at_stroke[usize::from(k == LAST)] = f.eyes();
            }
        }
        Ok(run)
    }
}

impl Run {
    pub fn bare(sea: Medium, frame: usize) -> Self {
        let audit = Audit {
            initial: sea.budget().mechanical,
            ..Audit::default()
        };
        Self {
            sea,
            audit,
            frame,
            birth: None,
            pair: None,
            at_stroke: [0; 2],
        }
    }

    pub fn tick(&mut self, drive: &[f64]) -> Result {
        let balance = self.sea.step(drive)?;
        self.audit.work += balance.work;
        self.audit.heat += balance.heat;
        self.audit.limited += balance.limited;
        self.audit.check(self.sea.budget())
    }
    pub fn next(&mut self, drive: &[f64]) -> Result {
        for _ in 0..self.sea.law().rate / 20 {
            self.tick(drive)?;
        }
        self.frame += 1;
        Ok(())
    }
    pub fn to(&mut self, frame: usize) -> Result {
        if frame < self.frame {
            return Err("cannot undo an observation");
        }
        while self.frame < frame {
            self.next(&[])?;
        }
        Ok(())
    }
    pub fn forms(&self) -> (Form, Form) {
        (
            form(self.sea.cells(), Cell::density, GATE),
            form(self.sea.cells(), Cell::intensity, GATE),
        )
    }

    pub fn stop(&mut self) {
        self.audit.stopped += self.sea.stop();
    }
}

pub(super) fn form(cells: &[Cell], get: fn(Cell) -> f64, gate: f64) -> Form {
    let field: Vec<_> = cells.iter().copied().map(get).collect();
    Form::of(&field, gate)
}
