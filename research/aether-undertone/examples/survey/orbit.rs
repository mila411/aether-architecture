//! All classification is external. The closed ring sees a monochromatic
//! supply. Only the three unused ports reach the instrument.
use super::single;
use aether_undertone::{apparatus::*, Chain};

const WIDTH: usize = 8 * PERIOD;
const WINDOWS: usize = 4096;

fn prepare(name: &str, gap: usize) -> (Ring, usize) {
    let mut histories = match name {
        "equal_one" => [1; 3],
        "equal_two" => [2; 3],
        "complement" => [2, 1, 1],
        "cold_pair" => [gap, 0, 0],
        _ => [gap, 2, 2],
    };
    if name == "rotated" {
        histories.rotate_right(1);
    }
    let early = name == "immediate";
    let lines = histories.map(|d| {
        if d == 0 {
            return Chain::cold(specimen()).unwrap();
        }
        let mut m = single::seed(d);
        if !early {
            single::alone(&mut m, 0);
        }
        if name == "fixed_links" {
            let mut law = m.material();
            law.softening = 0.;
            m = Chain::prepare(law, m.velocity(), m.strain(), m.heat()).unwrap();
        }
        m
    });
    let delay = match name {
        "short_path" => 11,
        "long_path" => 13,
        "opposite" => 27,
        _ => 12,
    };
    let amount = if name == "open" { 0. } else { 0.25 };
    (
        Ring::close(lines.into(), delay, amount).unwrap(),
        if early { 0 } else { SPAN },
    )
}

fn leader(p: [f64; 3], scale: f64) -> Option<usize> {
    (0..3).find(|&i| (0..3).all(|j| j == i || p[i] - p[j] > 1e-6 * scale))
}

fn run_case(kind: &str, name: &str, gap: usize) {
    trace(kind, name, gap, prepare(name, gap), 0.);
}
fn trace(kind: &str, name: &str, gap: usize, (mut rig, start): (Ring, usize), epsilon: f64) {
    let lamp = single_lamp();
    let mut old = None;
    let mut peak_error = 0_f64;
    for i in 0..WINDOWS {
        let t = i * WIDTH;
        let mut energy = [0.; 3];
        let (mut source, mut bath) = (0., 0.);
        let stored = rig.stored();
        let mut extra = 0.;
        for k in t..t + WIDTH {
            let x = lamp[(start + k) % PERIOD];
            source += x * x;
            let mut ports = [0.; 3];
            let mut inputs = [x; 3];
            if k == 0 && name == "lamp" {
                inputs[0] *= 1. + epsilon;
                extra = inputs[0] * inputs[0] - x * x;
            }
            bath += rig.step(&inputs, &mut ports).unwrap();
            for j in 0..3 {
                energy[j] += ports[j] * ports[j];
            }
        }
        let error =
            (stored + 3. * source + extra - energy.iter().sum::<f64>() - bath - rig.stored()).abs();
        peak_error = error.max(peak_error);
        let current = leader(energy, source);
        if kind == "orbit" || current != old || i == 0 || i == WINDOWS - 1 {
            let [a, b, c] = energy;
            let label = current.map(|x| x.to_string()).unwrap_or_default();
            if kind == "perturb" {
                print!("{epsilon:e},{extra:.14e},");
            }
            println!(
                "{name},{gap},{},{a:.14e},{b:.14e},{c:.14e},{source:.14e},{label},{peak_error:.5e}",
                t + WIDTH
            );
        }
        old = current;
    }
}

pub fn run(kind: &str) {
    println!("case,gap,end,p0,p1,p2,incident_per_line,leader,worst_error");
    match kind {
        "orbit" => run_case(kind, "mixed", 1),
        "turns" => {
            for (name, gap) in [
                ("cold_pair", 1),
                ("cold_pair", 2),
                ("equal_one", 1),
                ("equal_two", 2),
                ("mixed", 1),
                ("complement", 2),
                ("rotated", 1),
                ("immediate", 1),
                ("fixed_links", 1),
                ("open", 1),
                ("short_path", 1),
                ("long_path", 1),
                ("opposite", 1),
            ] {
                run_case(kind, name, gap);
            }
        }
        "starts" => {
            for gap in 1..=24 {
                run_case(kind, "mixed", gap);
            }
        }
        _ => unreachable!(),
    }
}

pub fn perturb() {
    println!("epsilon,extra_in_window,case,gap,end,p0,p1,p2,incident_per_line,leader,worst_error");
    for gap in [1, 2] {
        for name in ["exposure", "lamp"] {
            for epsilon in [0., 1e-12, 1e-10, 1e-8, 1e-6, 1e-4, 1e-2] {
                let lines = (0..3)
                    .map(|i| {
                        let delta = if name == "exposure" && i == 0 {
                            epsilon
                        } else {
                            0.
                        };
                        let mut m = single::adjusted(gap, delta);
                        single::alone(&mut m, 0);
                        m
                    })
                    .collect();
                let rig = Ring::close(lines, 12, 0.25).unwrap();
                trace("perturb", name, gap, (rig, SPAN), epsilon);
            }
        }
    }
}
