#![forbid(unsafe_code)]
//! A common source, dark control, paid transfer and scorer for quite
//! different media. The sample receives only the two fields at this step.
mod bands;
mod controls;
mod distances;
mod guide;
mod local;
mod modes;
mod optical;
mod orbit;
mod return_path;
mod single;
mod tuning;

const LEVEL: f64 = 0.125;
const WIDTH: usize = 64;
use aether_undertone::apparatus::EXPOSURE;
const FLIGHT: usize = EXPOSURE + 1;
const COMMON: f64 = 2.04634497559503e-6;

fn eye(generation: usize) -> f64 {
    if generation == 0 {
        8.03182696315822e-5
    } else {
        5.22945460734313e-5
    }
}

#[derive(Clone, Copy)]
struct Exit {
    x: f64,
    y: f64,
    cooled: f64,
}
struct Stock {
    heat: f64,
    motion: f64,
}
impl Stock {
    fn total(&self) -> f64 {
        self.heat + self.motion
    }
}
trait Sample: Clone {
    fn step(&mut self, x: f64, y: f64) -> Exit;
    fn stock(&self) -> Stock;
}

struct Stage<M> {
    sample: M,
    initial: f64,
    source: f64,
    via_y: f64,
    escaped: f64,
    cooled: f64,
    flight: f64,
    retired: f64,
}
impl<M: Sample> Stage<M> {
    fn error(&self) -> f64 {
        (self.initial + self.source - self.via_out() - self.sample.stock().total()).abs()
    }
    fn via_out(&self) -> f64 {
        self.escaped + self.cooled + self.flight + self.retired
    }
    fn new(mut sample: M, gap: usize, [x, a, b]: [f64; 3]) -> Self {
        let mut source = 0.;
        let (mut escaped, mut cooled) = (0., 0.);
        for k in 0..EXPOSURE {
            let u = if k == 0 { x } else { 0. };
            let v = if k == gap {
                a
            } else if k == gap + 1 {
                b
            } else {
                0.
            };
            let out = sample.step(u, v);
            source += u * u + v * v;
            escaped += out.x * out.x + out.y * out.y;
            cooled += out.cooled;
        }
        Self {
            sample,
            initial: 0.,
            source,
            via_y: 0.,
            escaped,
            cooled,
            flight: 0.,
            retired: 0.,
        }
    }

    fn handoff(self, mut sample: M) -> Self {
        let mut old = self.sample;
        let initial = old.stock().total();
        let (mut x, mut y) = (0., 0.);
        let (mut via_y, mut escaped, mut cooled) = (0., 0., 0.);
        for k in 0..FLIGHT {
            let a = old.step(if k == 0 { 28_f64.sqrt() } else { 0. }, 0.);
            let b = sample.step(x, y);
            escaped += a.x * a.x + b.x * b.x + b.y * b.y;
            cooled += a.cooled + b.cooled;
            via_y += y * y;
            x = if k == 0 { 2. } else { 0. };
            y = a.y;
        }
        Self {
            sample,
            initial,
            source: 32.,
            via_y,
            escaped,
            cooled,
            flight: x * x + y * y,
            retired: old.stock().total(),
        }
    }
}

fn trace(m: &impl Sample, input: impl Fn(usize) -> f64) -> [f64; WIDTH] {
    let mut m = m.clone();
    std::array::from_fn(|k| m.step(input(k), 0.).y)
}

struct Pulse {
    peak: usize,
    largest: f64,
    at: f64,
    exact: bool,
    energy: f64,
}
fn measure(m: &impl Sample, d: usize, threshold: f64, level: f64) -> Pulse {
    let y = trace(m, |k| if k == 0 { level } else { 0. });
    let mut peak = 0;
    for k in 1..WIDTH {
        if y[k].abs() > y[peak].abs() {
            peak = k;
        }
    }
    let exact = y
        .iter()
        .enumerate()
        .all(|(k, v)| (v * v >= threshold) == (k == d));
    Pulse {
        peak,
        largest: y[peak],
        at: y[d],
        exact,
        energy: y.iter().map(|v| v * v).sum(),
    }
}

fn signed(m: &impl Sample, gap: usize) -> (String, f64) {
    let x = |i: usize| {
        LEVEL
            * [1., -0.5, 0., 0.25, -1., 1., 0.375, 0.]
                .get(i)
                .copied()
                .unwrap_or_default()
    };
    let (mut xy, mut xx, mut yy) = (0., 0., 0.);
    for (k, y) in trace(m, x).into_iter().enumerate() {
        let want = if k >= gap { x(k - gap) } else { 0. };
        xy += want * y;
        xx += want * want;
        yy += y * y;
    }
    let cosine = if yy == 0. {
        String::new()
    } else {
        format!("{:.14e}", xy / (xx * yy).sqrt())
    };
    (cosine, yy)
}

// Pack one record in chronological order, with contact 0 in bit zero.
fn words(m: &impl Sample, threshold: f64, answer: impl Fn(u64) -> u64) -> String {
    let (mut exact, mut common, mut missed, mut extra) = (0, 0, 0, 0);
    let (mut dark, mut bright) = (0_f64, f64::INFINITY);
    for input in 0..256_u64 {
        let want = answer(input);
        let (mut got, mut sensitive) = (0, 0);
        let y = trace(m, |k| if input & (1 << k) != 0 { LEVEL } else { 0. });
        for (k, v) in y.into_iter().enumerate() {
            let p = v * v;
            if p >= threshold {
                got |= 1_u64 << k;
            }
            if p >= COMMON {
                sensitive |= 1_u64 << k;
            }
            if want & (1 << k) == 0 {
                dark = dark.max(p);
            } else {
                bright = bright.min(p);
            }
        }
        exact += u32::from(got == want);
        common += u32::from(sensitive == want);
        missed += (want & !got).count_ones();
        extra += (got & !want).count_ones();
    }
    format!("{exact},{common},{missed},{extra},{dark:.14e},{bright:.14e}")
}

const SCORES: &str = "exact,common_exact,missed,extra,dark,bright";
const ENERGY: &str = "parent,source,delivered_y,escaped,cooled,flight,retired,motion,heat,error";
fn ledger<M: Sample>(s: &Stage<M>) -> String {
    let stock = s.sample.stock();
    format!(
        "{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.5e}",
        s.initial,
        s.source,
        s.via_y,
        s.escaped,
        s.cooled,
        s.flight,
        s.retired,
        stock.motion,
        stock.heat,
        s.error()
    )
}

fn survey<M: Sample>(condition: &str, cold: impl Fn() -> M) {
    for gap in 1..=24 {
        let mut state = Stage::new(cold(), gap, [1., 1., 0.]);
        let mut worst = 0_f64;
        for generation in 0..=32 {
            if generation > 0 {
                state = state.handoff(cold());
            }
            worst = worst.max(state.error());
            if !matches!(generation, 0 | 1 | 2 | 4 | 8 | 16 | 32) {
                continue;
            }
            let m = &state.sample;
            let e = eye(generation);
            let p = measure(m, gap, e, LEVEL);
            let weak = measure(m, gap, e, LEVEL / 8.);
            let dark = measure(m, gap, e, 0.);
            let (cosine, power) = signed(m, gap);
            let score = if matches!(generation, 0 | 1 | 32) {
                words(m, e, |word| word << gap)
            } else {
                ",,,,,".to_string()
            };
            println!("{condition},{gap},{generation},{},{worst:.5e},{},{:.14e},{:.14e},{},{:.14e},{},{:.14e},{},{:.14e},{cosine},{power:.14e},{score}",
                ledger(&state),p.peak,p.largest,p.at,p.exact,p.energy,weak.peak,weak.at,weak.exact,dark.energy);
        }
    }
}

fn four<M: Sample>(condition: &str, cold: impl Fn() -> M) {
    for (task, share, ratio) in [
        ("single", 0.5, 0.),
        ("opposed", 0.5, -1.3),
        ("aligned", 0.5, 1.3),
        ("faint", 0.97, 1.3),
    ] {
        let a = (2_f64 * (1. - share) / (1. + ratio * ratio)).sqrt();
        let mut state = Stage::new(cold(), 6, [(2. * share).sqrt(), a, ratio * a]);
        for g in 0..=1 {
            if g > 0 {
                state = state.handoff(cold());
            }
            let score = words(&state.sample, eye(g), |w| {
                let (a, b) = (w << 6, w << 7);
                match task {
                    "single" => a,
                    "opposed" => a ^ b,
                    "aligned" => a | b,
                    "faint" => a & b,
                    _ => unreachable!(),
                }
            });
            println!("{condition},{task},{g},{},{score}", ledger(&state));
        }
    }
}

fn header(tasks: bool) {
    if tasks {
        println!("diffusion,example,generation,{ENERGY},{SCORES}");
    } else {
        println!("diffusion,gap,generation,{ENERGY},worst_error,peak,at_peak,at_gap,pulse_exact,energy,weak_peak,weak_at_gap,weak_exact,unprompted,cosine,signed_energy,{SCORES}");
    }
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [a] if matches!(a.as_str(), "modes" | "profiles" | "traces") => modes::run(a),
        [a] if a == "return" => return_path::first(),
        [a] if a == "longer" => return_path::longer(),
        [a] if a == "distances" => distances::run(),
        [a] if a == "tuning" => tuning::grid(),
        [a] if a == "calibration" => tuning::calibration(),
        [a] if a == "candidates" => tuning::candidates(),
        [a] if a == "optical" => optical::run(),
        [a] if a == "guide" => guide::grid(),
        [a] if a == "serial" => guide::onward(a),
        [a] if a == "partition" => guide::onward(a),
        [a] if a == "parallel" => guide::onward(a),
        [a] if a == "budget" => guide::budget(),
        [a] if a == "phase" => guide::independent(true),
        [a] if a == "drift" => guide::independent(false),
        [a] if a == "controls" => controls::run(false),
        [a] if a == "bridge" => controls::run(true),
        [a] if a == "single" => single::grid(),
        [a] if a == "lineage" => single::lineage(),
        [a] if a == "ring" => single::ring(),
        [a] if a == "orbit" => orbit::run(a),
        [a] if a == "turns" => orbit::run(a),
        [a] if a == "starts" => orbit::run(a),
        [a] if a == "perturb" => orbit::perturb(),
        [a] if a == "cross" => modes::cross(),
        [a] if a == "fixed" => bands::fixed(),
        [a] if a == "ablate" => local::ablate(),
        [a] if a == "local" || a == "local_tasks" => {
            let tasks = a == "local_tasks";
            header(tasks);
            for diffusion in [0., 0.125, 0.25] {
                let cold = || {
                    local::Pair::new(aether_undertone::Material {
                        diffusion,
                        ..Default::default()
                    })
                };
                if tasks {
                    four(&diffusion.to_string(), cold);
                } else {
                    survey(&diffusion.to_string(), cold);
                }
            }
        }
        [a] if a == "bands" || a == "tasks" => {
            let tasks = a == "tasks";
            header(tasks);
            for rate in [0., 1. / 512., 1. / 128., 1. / 32., 1. / 8., 1. / 4.] {
                let cold = || bands::Bands::new(96, rate);
                if tasks {
                    four(&rate.to_string(), cold);
                } else {
                    survey(&rate.to_string(), cold);
                }
            }
        }
        _ => {
            eprintln!(
                "choose cross, perturb, orbit, turns, starts, lineage, ring, single, controls, bridge, phase, drift, budget, serial, partition, parallel, guide, optical, calibration, candidates, tuning, fixed, bands, tasks, local, local_tasks, ablate, return, longer, distances, modes, profiles or traces"
            );
            std::process::exit(1);
        }
    }
}
