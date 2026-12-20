//! Interventions on separate specimens. None of these controls adjusts a
//! subsequent result. The full phase and drift sweeps concern the guide.
use super::{
    guide::FIELD,
    local::Pair,
    optical::{self, END, PEAK, PERIOD},
    tuning::{self, contrast, Window},
    EXPOSURE,
};
use aether_undertone::{Light, Order, Pair as Lines};

pub fn run(bridges: bool) {
    println!("case,gap,bridge,period,peak,field,initial,removed,previous,contrast,left,right,incident,heat_a,heat_b,error");
    let cases = &[
        "base",
        "mirror",
        "both_negative",
        "equal_x",
        "blank",
        "stop",
        "flat",
        "drain",
        "no_read_feedback",
        "no_feedback",
        "reverse",
        "no_diffusion",
        "more_diffusion",
        "slower",
        "shorter",
        "longer",
        "early",
        "age_matched",
        "half_cycle",
        "quarter_cycle",
        "dark_start",
        "dark_end",
        "dark",
        "low_field",
        "high_field",
        "weak",
        "strong",
        "period29",
        "period31",
        "lower_pitch",
        "higher_pitch",
        "low_loss",
        "high_loss",
    ];
    let amounts = &[
        0.,
        1. / 262144.,
        1. / 131072.,
        1. / 65536.,
        1. / 32768.,
        1. / 16384.,
        1. / 8192.,
        1. / 4096.,
        1. / 2048.,
        1. / 1024.,
        1. / 256.,
        1. / 64.,
        1. / 8.,
        0.5,
    ];
    let settings = if bridges {
        amounts.iter().map(|&d| ("bridge", d)).collect::<Vec<_>>()
    } else {
        cases.iter().map(|&name| (name, 0.)).collect()
    };
    for (case, bridge) in settings {
        for gap in [1, 2, 3, 24] {
            let mut law = optical::law();
            let mut period = PERIOD;
            let (mut field, mut peak, mut phase) = (FIELD, PEAK, 0.);
            let mut begin = 0;
            match case {
                "no_feedback" => law.softening = 0.,
                "reverse" => law.order = Order::RightFirst,
                "no_diffusion" => law.diffusion = 0.,
                "more_diffusion" => law.diffusion = 0.25,
                "low_loss" => law.loss *= 0.99,
                "high_loss" => law.loss *= 1.01,
                "slower" => law.link *= 0.99,
                "shorter" => law.sites -= 1,
                "longer" => law.sites += 1,
                "early" => begin = 1,
                "age_matched" => begin = 24 - gap,
                "half_cycle" => phase = 0.5,
                "quarter_cycle" => phase = 0.25,
                "low_field" => field *= 0.99,
                "high_field" => field *= 1.01,
                "weak" => peak *= 0.99,
                "strong" => peak *= 1.01,
                "period29" => period -= 1,
                "period31" => period += 1,
                _ => {}
            }
            let (x, y) = match case {
                "mirror" => (field, -field),
                "both_negative" => (-field, -field),
                "equal_x" => (field * 2_f64.sqrt(), 0.),
                "blank" => (0., 0.),
                _ => (field, field),
            };
            let mut lines = Lines::cold(law, bridge).unwrap();
            let mut residual = x * x + y * y;
            for k in 0..EXPOSURE {
                let r = lines
                    .reflect(Light {
                        left: if k == begin { x } else { 0. },
                        right: if k == begin + gap { y } else { 0. },
                    })
                    .unwrap();
                residual -= r.light.energy() + r.cooled;
            }
            let initial = lines.stock().total();
            let mut error = (residual - initial).abs();
            if matches!(case, "stop" | "flat" | "drain" | "no_read_feedback") {
                lines = Pair(lines).change(case).0;
            }
            let removed = initial - lines.stock().total();
            let mut tape = tuning::wave(period, peak, phase);
            if case == "lower_pitch" || case == "higher_pitch" {
                use std::f64::consts::TAU;
                let ratio = if case == "lower_pitch" { 0.99 } else { 1.01 };
                tape = (0..3000)
                    .map(|k| peak * (TAU * ratio * k as f64 / period as f64).sin())
                    .collect();
            }
            if case == "dark_start" || case == "dark" {
                tape.fill(0.);
            }
            let (prev, last, e) = optical::windows(&mut lines, &tape, END, period);
            error = error.max(e);
            emit(
                case, gap, bridge, period, peak, field, initial, removed, &prev, &last, &lines,
                error,
            );
            if case == "dark_end" || case == "dark_start" || case == "base" {
                let follow = match case {
                    "dark_end" => {
                        tape.fill(0.);
                        "light_then_dark"
                    }
                    "dark_start" => {
                        tape = tuning::wave(period, peak, phase);
                        "dark_then_light"
                    }
                    _ => "extended",
                };
                let end = if case == "base" { 4 * END } else { 2 * END };
                let start = lines.stock().total();
                let prior = Window::observe(&mut lines, &tape, END, end - 320 * period);
                let early =
                    Window::observe(&mut lines, &tape, end - 320 * period, end - 256 * period);
                let middle =
                    Window::observe(&mut lines, &tape, end - 256 * period, end - 64 * period);
                let late = Window::observe(&mut lines, &tape, end - 64 * period, end);
                let worst = prior
                    .error
                    .max(early.error)
                    .max(middle.error)
                    .max(late.error);
                emit(
                    follow, gap, bridge, period, peak, field, start, 0., &early, &late, &lines,
                    worst,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit(
    case: &str,
    gap: usize,
    bridge: f64,
    period: usize,
    peak: f64,
    field: f64,
    initial: f64,
    removed: f64,
    prev: &Window,
    last: &Window,
    m: &Lines,
    error: f64,
) {
    let [a, b] = m.arms().each_ref().map(|c| c.stock().heat);
    println!("{case},{gap},{bridge},{period},{peak},{field},{initial:.14e},{removed:.14e},{},{},{:.14e},{:.14e},{:.14e},{a:.14e},{b:.14e},{error:.5e}",contrast(prev),contrast(last),last.left,last.right,last.incident);
}
