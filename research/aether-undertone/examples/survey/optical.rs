//! Direct optical preparation, with the geometry and lamp frozen after
//! calibration. No laboratory heat intervention belongs in this experiment.
use super::{
    local::Pair,
    tuning::{self, contrast, Window},
    Stage,
};
use aether_undertone::{Material, Pair as Lines};

pub const END: usize = 65536;
pub const PERIOD: usize = 30;
pub const PEAK: f64 = 3. / 128.;

pub fn law() -> Material {
    tuning::material(0.25)
}

pub fn inspect(m: &mut Lines, tape: &[f64], end: usize) -> (Window, Window, f64) {
    windows(m, tape, end, tape.len())
}
pub fn windows(m: &mut Lines, tape: &[f64], end: usize, p: usize) -> (Window, Window, f64) {
    let start = end - 320 * p;
    let next = end - 256 * p;
    let last = end - 64 * p;
    let a = Window::observe(m, tape, 0, start);
    let b = Window::observe(m, tape, start, next);
    let c = Window::observe(m, tape, next, last);
    let d = Window::observe(m, tape, last, end);
    let error = a.error.max(b.error).max(c.error).max(d.error);
    (b, d, error)
}

pub fn run() {
    println!("path,field,gap,previous,contrast,left,right,incident,start_a,start_b,motion,heat_a,heat_b,via_y,error");
    let tape = tuning::wave(PERIOD, PEAK, 0.);
    for path in ["expose", "handoff", "long_source"] {
        let source = if path == "long_source" {
            Material::default()
        } else {
            law()
        };
        for n in (6..=20).chain([24]) {
            if path != "expose" && n != 8 {
                continue;
            }
            let field = f64::from(n) / 8.;
            for gap in 1..=24 {
                let mut s = Stage::new(Pair::new(source), gap, [field, field, 0.]);
                let first = s.error();
                if path != "expose" {
                    s = s.handoff(Pair::new(law()));
                }
                let prep = s.error().max(first);
                let mut m = s.sample.0;
                let [x, y] = m.arms().each_ref().map(|c| c.stock().heat);
                let mot = m.stock().motion;
                let (prev, last, error) = inspect(&mut m, &tape, END);
                let [a, b] = m.arms().each_ref().map(|c| c.stock().heat);
                println!("{path},{field},{gap},{},{},{:.14e},{:.14e},{:.14e},{x:.14e},{y:.14e},{mot:.14e},{a:.14e},{b:.14e},{:.14e},{:.5e}",contrast(&prev),contrast(&last),last.left,last.right,last.incident,s.via_y,error.max(prep));
            }
        }
    }
}
