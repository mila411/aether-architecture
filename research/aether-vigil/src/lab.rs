//! These instruments can see contact ordinals. None feed the update.
use crate::*;
pub const END: usize = 320;

#[derive(Clone, Copy, Default, Debug)]
pub struct Account {
    pub input: f64,
    pub reflected: f64,
    pub report: f64,
    pub dumped: f64,
    pub error: f64,
}
impl Account {
    pub fn charge(&mut self, inc: Ray, out: Output, m: Motion) {
        self.input += inc.energy();
        self.reflected += out.reflection.energy();
        self.report += out.report.energy();
        self.dumped += out.dump.energy();
        let err = (self.input - self.reflected - self.report - self.dumped - m.energy()).abs();
        self.error = self.error.max(err);
        assert!(err < 1e-9);
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Log {
    pub first: usize,
    pub last: usize,
    pub positive: usize,
    pub negative: usize,
    pub runs: usize,
    pub plus: f64,
    pub minus: f64,
    pub peak: f64,
    pub at: usize,
    previous: i8,
}
impl Log {
    pub fn see(&mut self, at: usize, out: Output) {
        let arm = out.arm();
        if arm != 0 {
            if self.first == 0 {
                self.first = at;
            }
            self.last = at;
            self.runs += usize::from(self.previous != arm);
            self.positive += usize::from(arm == 1);
            self.negative += usize::from(arm == -1);
        }
        self.previous = arm;
        self.plus += out.report.0.power();
        self.minus += out.report.1.power();
        if out.report.energy() > self.peak {
            self.peak = out.report.energy();
            self.at = at;
        }
    }
    pub fn label(&self) -> &'static str {
        match (self.positive > 0, self.negative > 0) {
            (true, false) => "hv",
            (false, true) => "vh",
            (true, true) => "both",
            (false, false) => "quiet",
        }
    }
}
pub fn run(
    mut w: Witness,
    beam: impl Fn(usize) -> Ray,
    len: usize,
    mut note: impl FnMut(usize, Ray, Output, Motion, Account),
) -> (Log, Account, Motion) {
    let mut ledger = Account {
        input: w.motion.energy(),
        ..Account::default()
    };
    let mut log = Log::default();
    for t in 1..=len {
        let input = beam(t);
        let out = w.contact(input);
        log.see(t, out);
        ledger.charge(input, out, w.motion);
        note(t, input, out, w.motion, ledger);
    }
    (log, ledger, w.motion)
}
pub fn packet(t: usize, first: usize, gap: usize, a: Ray, b: Ray) -> Ray {
    let x = if t == first { a } else { DARK };
    let y = if t == first + gap { b } else { DARK };
    x + y
}
pub fn both() -> [(&'static str, Ray, Ray); 2] {
    [("hv", H, V), ("vh", V, H)]
}
