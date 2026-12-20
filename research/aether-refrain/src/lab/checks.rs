use super::{
    source, Bounds, Example, Eye, Light, Medium, Setup, Trial, EXAMPLES, GAP, LEVEL, SAMPLES,
};
use aether_refrain::Intervention::{self, *};

#[derive(Default)]
struct Summary {
    exact: u32,
    count_ok: u32,
    first: Option<String>,
    missed: u32,
    extra: u32,
    paid: f64,
}
/// A new instrument gets only one terminal energy per contact. The whole
/// history is supplied solely to the scorer after measurement.
fn summary(m: &Medium, example: Example, level: f64, threshold: f64) -> (Summary, Bounds) {
    let mut tally = Summary::default();
    let mut bounds = Bounds::new();
    let eye = Eye::new(threshold).unwrap();
    for bits in 0..256 {
        let word = format!("{bits:08b}");
        let tape = super::probe(&mut m.clone(), &word, level);
        let t = Trial::score(tape, eye, |k| super::target(example, &word, k));
        tally.exact += u32::from(t.wanted == t.seen);
        tally.count_ok += u32::from(t.wanted.count_ones() == t.seen.count_ones());
        tally.missed += t.lost();
        tally.extra += t.extra();
        tally.paid += t.total;
        if t.wanted != t.seen && tally.first.is_none() {
            tally.first = Some(word);
        }
        bounds.dark = bounds.dark.max(t.bounds.dark);
        bounds.bright = bounds.bright.min(t.bounds.bright);
    }
    (tally, bounds)
}

fn control(
    name: &str,
    value: f64,
    example: Example,
    modify: impl FnOnce(&mut Setup),
    op: Option<Intervention>,
) {
    let mut setup = Setup::selected();
    modify(&mut setup);
    let mut pulses = example.pulses(setup);
    let mut m = Medium::new(setup.material).unwrap();
    match name {
        "x_only" => pulses = [2f64.sqrt(), 0., 0.],
        "y_only" => pulses = [0., 2f64.sqrt(), 0.],
        "cold" => pulses = [0.; 3],
        "teach_error" => pulses[2] *= 1. + value,
        _ => {}
    }
    let level = if name == "level" { value } else { LEVEL };
    let wait = if name == "wait" {
        value as usize
    } else {
        source::WAIT
    };
    let mut exposed = 0.;
    let mut lost = 0.;
    let mut escaped = 0.;
    let mut removed = 0.;
    for (k, u) in source::exposure(pulses, GAP, wait).enumerate() {
        if name == "early_dephase" && k == GAP {
            m.intervene(Dephase);
        }
        exposed += u.energy();
        let o = m.step(u).unwrap();
        lost += o.cooled;
        escaped += o.light.energy();
    }
    if let Some(intervention) = op {
        let before = m.stock().total();
        m.intervene(intervention);
        removed = before - m.stock().total();
    }
    let stock = m.stock();
    let residual = (exposed - lost - escaped - removed - stock.total()).abs();
    let (s, b) = summary(&m, example, level, source::EYE);
    println!("{name},{value},{},{wait},{level},{:.14e},{escaped:.14e},{lost:.14e},{removed:.14e},{:.14e},{:.14e},{residual:.5e},{},{},{},{},{},{:.14e},{:.14e},{:.14e}",
        example.name(),exposed,stock.motion,stock.heat,s.exact,s.count_ok,s.missed,s.extra,s.first.unwrap_or_default(),b.dark,b.bright,s.paid);
}

pub(super) fn controls() {
    println!("case,value,example,wait,level,incoming,escaped,cooled,removed,motion,heat,error,exact,count_ok,missed,extra,first_wrong,dark,bright,y_energy");
    for e in EXAMPLES {
        for name in ["reference", "cold", "x_only", "y_only", "early_dephase"] {
            control(name, 0., e, |_| {}, None);
        }
        for (name, op) in [
            ("stop", Stop),
            ("drain", Drain),
            ("equilibrate", Equilibrate),
            ("balance", Balance),
            ("shuffle", Shuffle),
            ("late_dephase", Dephase),
        ] {
            control(name, 0., e, |_| {}, Some(op));
        }
        control("no_response", 0., e, |s| s.material.response = 0., None);
        control("no_loss", 0., e, |s| s.material.loss = 0., None);
        control("one_frequency", 0., e, |s| s.material.band = 0., None);
        for n in [8, 16, 32, 64, 96, 192] {
            control("modes", n as f64, e, |s| s.material.modes = n, None);
        }
        for detune in [0.25, 0.5, 1.] {
            control("detune", detune, e, |s| s.material.detune = detune, None);
        }
        for band in [0.99, 0.95, 0.9, 0.75] {
            control("band", band, e, |s| s.material.band = band, None);
        }
        for wait in [0, 16, 64, 160, 640, 1280, 2560, 4096, 8192, 16384, 32768] {
            control("wait", wait as f64, e, |_| {}, None);
        }
        for level in [0.0625, 0.10, 0.115, 0.135, 0.15, 0.20] {
            control("level", level, e, |_| {}, None);
        }
        if e != Example::Single {
            for error in [-0.1, -0.01, 0.01, 0.1] {
                control("teach_error", error, e, |_| {}, None);
            }
        }
    }
}

/// Every row begins from the previous row's *end*. The control twin has
/// the same age, but all its preceding probes were replaced by darkness.
pub(super) fn wear() {
    println!("example,word,round,prior_contacts,motion,heat,seen,wanted,missed,extra,exact,energy,twin_exact,twin_energy");
    let eye = Eye::new(source::EYE).unwrap();
    for example in EXAMPLES {
        for word in ["00111010", "11111111", "01010101"] {
            let mut m = source::prepare(Setup::selected(), example);
            let mut twin = m.clone();
            for n in 0..128 {
                let stock = m.stock();
                let run = |m: &mut Medium| {
                    Trial::score(super::probe(m, word, LEVEL), eye, |k| {
                        super::target(example, word, k)
                    })
                };
                let t = run(&mut m);
                let c = run(&mut twin.clone());
                println!(
                    "{},{word},{},{},{:.14e},{:.14e},{:016x},{:016x},{},{},{},{:.14e},{},{:.14e}",
                    example.name(),
                    n + 1,
                    n * SAMPLES,
                    stock.motion,
                    stock.heat,
                    t.seen,
                    t.wanted,
                    t.lost(),
                    t.extra(),
                    t.wanted == t.seen,
                    t.total,
                    c.wanted == c.seen,
                    c.total
                );
                for _ in 0..SAMPLES {
                    twin.step(Light::DARK).unwrap();
                }
            }
        }
    }
}

/// One exposure, no change of receiver settings, no shift search.
/// Energy-weighted similarity is a laboratory reading of signed fields.
pub(super) fn echoes() {
    println!("gap,polarity,probe,peak,at_gap,ratio,energy,cosine,off_target,remaining,heat,error");
    for gap in [3, 6, 9, 12] {
        for polarity in [-1., 1.] {
            let mut m = Medium::new(Setup::selected().material).unwrap();
            for u in source::exposure([1., polarity, 0.], gap, source::WAIT) {
                m.step(u).unwrap();
            }
            for name in ["pulse", "signed", "absent"] {
                let mut copy = m.clone();
                let start = copy.stock().total();
                let wave: &[f64] = match name {
                    "pulse" => &[1.],
                    "signed" => &[1., -0.5, 0., 0.25, -1., 1., 0.375, 0.],
                    _ => &[],
                };
                let input = |i: usize| level(wave.get(i));
                let mut dot = 0.;
                let mut power = 0.;
                let mut incident = 0.;
                let mut out = 0.;
                let mut bath = 0.;
                let mut outside = 0.;
                let mut at_gap = 0.;
                let mut peak = 0;
                let mut max = 0.;
                for k in 0..SAMPLES {
                    let u = Light { x: input(k), y: 0. };
                    let o = copy.step(u).unwrap();
                    let y = o.light.y;
                    if y.abs() > max {
                        peak = k;
                        max = y.abs();
                    }
                    if k == gap {
                        at_gap = y;
                    }
                    let target = if k >= gap {
                        polarity * input(k - gap)
                    } else {
                        0.
                    };
                    if target == 0. {
                        outside += y * y;
                    }
                    incident += u.energy();
                    dot += y * target;
                    power += y * y;
                    bath += o.cooled;
                    out += o.light.energy();
                }
                let residual = (start + incident - out - bath - copy.stock().total()).abs();
                let ratio = if incident > 0. {
                    format!("{:.14e}", at_gap / LEVEL)
                } else {
                    String::new()
                };
                let similarity = if incident * power > 0. {
                    format!("{:.14e}", dot / (incident * power).sqrt())
                } else {
                    String::new()
                };
                println!("{gap},{polarity},{name},{peak},{at_gap:.14e},{ratio},{power:.14e},{similarity},{outside:.14e},{:.14e},{:.14e},{residual:.5e}",m.stock().motion,m.stock().heat);
            }
        }
    }
}

fn level(x: Option<&f64>) -> f64 {
    LEVEL * x.copied().unwrap_or_default()
}

/// One continuous history per example, from cold to the last exit. No
/// copy between exposure and probe. Energy columns describe the end of
/// each contact, and the final column audits the cumulative balance.
pub(super) fn ledger() {
    println!("example,contact,x,y,out_x,out_y,cooled,motion,heat,error");
    let setup = Setup::selected();
    for e in EXAMPLES {
        let mut m = Medium::new(setup.material).unwrap();
        let mut balance = 0.;
        let train = (0..SAMPLES).map(|k| source::sample("00111010", k, LEVEL));
        let history = source::exposure(e.pulses(setup), GAP, source::WAIT).chain(train);
        for (k, u) in history.enumerate() {
            let o = m.step(u).unwrap();
            let stock = m.stock();
            balance += u.energy() - o.light.energy() - o.cooled;
            let residual = (balance - stock.total()).abs();
            println!(
                "{},{k},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{residual:.5e}",
                e.name(),
                u.x,
                u.y,
                o.light.x,
                o.light.y,
                o.cooled,
                stock.motion,
                stock.heat
            );
        }
    }
}
