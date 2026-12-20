//! The pitch is supplied by a single external lamp. Neither arm sees
//! the clock, a score, a requested pitch or the other arm's motion.
use super::{local::Pair, Stage};
use aether_undertone::{Light, Material, Pair as Lines};
use std::f64::consts::TAU;

pub fn wave(period: usize, peak: f64, phase: f64) -> Vec<f64> {
    (0..period)
        .map(|k| peak * (TAU * (k as f64 / period as f64 + phase)).sin())
        .collect()
}

#[derive(Default)]
pub struct Window {
    pub left: f64,
    pub right: f64,
    pub incident: f64,
    pub cooled: f64,
    pub error: f64,
}
impl Window {
    pub fn contrast(&self) -> Option<f64> {
        let energy = self.left + self.right;
        (energy > 0.).then(|| (self.left - self.right) / energy)
    }
    pub fn observe(m: &mut Lines, tape: &[f64], start: usize, end: usize) -> Self {
        let before = m.stock().total();
        let mut w = Self::default();
        for t in start..end {
            let x = tape[t % tape.len()];
            let out = m.reflect(Light { left: x, right: 0. }).unwrap();
            w.incident += x * x;
            w.cooled += out.cooled;
            w.left += out.light.left * out.light.left;
            w.right += out.light.right * out.light.right;
        }
        w.error = (before + w.incident - w.left - w.right - w.cooled - m.stock().total()).abs();
        w
    }
}

pub fn grid() {
    println!("loss,face,period,peak,previous,contrast,left,right,incident,heat_a,heat_b,error");
    for loss in [1. / 256., 1. / 64., 0.08] {
        for face in [1. / 16., 0.25, 0.75] {
            let law = Material {
                sites: 12,
                loss,
                left: face,
                ..Default::default()
            };
            let seed = Stage::new(Pair::new(law), 1, [1., 1., 0.]).sample.0;
            for period in 24..=32 {
                for n in 1..=9 {
                    let peak = n as f64 / 128.;
                    let tape = wave(period, peak, 0.);
                    let mut m = seed.clone();
                    let end = 24576;
                    let start = end - 128 * period;
                    let mid = end - 64 * period;
                    let first = Window::observe(&mut m, &tape, 0, start);
                    let prev = Window::observe(&mut m, &tape, start, mid);
                    let last = Window::observe(&mut m, &tape, mid, end);
                    let error = first.error.max(prev.error).max(last.error);
                    let [a, b] = m.arms().each_ref().map(|c| c.stock().heat);
                    println!("{loss},{face},{period},{peak},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{a:.14e},{b:.14e},{error:.5e}",prev.contrast().unwrap(),last.contrast().unwrap(),last.left,last.right,last.incident);
                }
            }
        }
    }
}

pub fn material(face: f64) -> Material {
    Material {
        sites: 12,
        loss: 1. / 64.,
        left: face,
        ..Default::default()
    }
}

pub fn contrast(w: &Window) -> String {
    w.contrast()
        .map(|v| format!("{v:.14e}"))
        .unwrap_or_default()
}

pub fn candidates() {
    println!("face,period,peak,end,left,right,contrast,heat_a,heat_b,error");
    for (face, period, n) in [(1. / 16., 26, 2.), (0.25, 29, 3.), (1. / 16., 27, 3.)] {
        let peak = n / 128.;
        let mut m = Stage::new(Pair::new(material(face)), 1, [1., 1., 0.])
            .sample
            .0;
        let tape = wave(period, peak, 0.);
        for k in 1..=64 {
            let end = k * 2048;
            let w = Window::observe(&mut m, &tape, end - 2048, end);
            let [a, b] = m.arms().each_ref().map(|c| c.stock().heat);
            println!(
                "{face},{period},{peak},{end},{:.14e},{:.14e},{},{a:.14e},{b:.14e},{:.5e}",
                w.left,
                w.right,
                contrast(&w),
                w.error
            );
        }
    }
}

pub fn calibration() {
    use aether_undertone::Chain;
    println!("face,period,peak,previous,contrast,left,right,incident,heat_a,heat_b,error");
    for face in [0.0625, 0.25, 0.75] {
        let law = material(face);
        let seed = Lines::from_arms(
            [
                Chain::cold(law).unwrap(),
                Chain::prepare(law, &[0.; 12], &[0.; 11], &[0.05; 12]).unwrap(),
            ],
            0.,
        )
        .unwrap();
        for period in 24..=32 {
            for n in 1..=9 {
                let peak = n as f64 / 128.;
                let tape = wave(period, peak, 0.);
                let mut m = seed.clone();
                let end = 65536;
                let mut last = Window::default();
                let mut error = 0_f64;
                let mut prev = 0.;
                let mut t = 0;
                for length in [320, 256, 64, 0] {
                    let stop = end - length * period;
                    last = Window::observe(&mut m, &tape, t, stop);
                    if length == 256 {
                        prev = last.contrast().unwrap();
                    }
                    error = error.max(last.error);
                    t = stop;
                }
                let [a, b] = m.arms().each_ref().map(|c| c.stock().heat);
                println!("{face},{period},{peak},{prev:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{a:.14e},{b:.14e},{error:.5e}",last.contrast().unwrap(),last.left,last.right,last.incident);
            }
        }
    }
}
