#![forbid(unsafe_code)]
use aether_span::{bench::*, field::*, readout::*, witness::*};

fn flags(pair: Option<[Change; 2]>) -> String {
    pair.map(|a| a.map(Change::code).into_iter().collect())
        .unwrap_or_else(|| "??".into())
}
fn mark(m: Option<Mark>) -> String {
    m.map(|Mark([u, k, g])| format!("{u}|{k}|{g}"))
        .unwrap_or_else(|| "_".into())
}
fn state(r: Reading) -> &'static str {
    match r {
        Reading::Absent => "off",
        Reading::Present(_) => "on",
        _ => "lost",
    }
}
fn as_shape(r: Reading) -> Option<Shape> {
    if let Reading::Present(s) = r {
        Some(s)
    } else {
        None
    }
}
fn lengths(shape: Option<Shape>) -> String {
    shape
        .map(|s| format!("{},{}", s.distance, s.width))
        .unwrap_or_else(|| "-1,-1".into())
}
fn yes(b: bool) -> u8 {
    u8::from(b)
}
fn pilot() -> Vec<Setup> {
    [
        (3., 3., 4.),
        (3.2, 2.9, 4.),
        (3.1, 3., 2.),
        (3., 3., 0.),
        (0., 3., 4.),
        (3., 0., 0.),
    ]
    .into_iter()
    .map(|(a, b, c)| compact(a, b, c))
    .collect()
}
fn compact(a: f64, b: f64, c: f64) -> Setup {
    let d = Setup::default();
    Setup {
        rule: Pulse { rate: a, ..d.rule },
        eye: Pulse {
            rate: b,
            bias: c,
            ..d.eye
        },
        ..d
    }
}
fn screen() -> Vec<Setup> {
    let mut v = vec![];
    for a in [2.8, 2.9, 3., 3.05, 3.1, 3.15, 3.2] {
        for b in [2.75, 2.85, 2.95, 3.05] {
            for bias in [0., 0.5, 1., 2., 3., 4.] {
                v.push(compact(a, b, bias))
            }
        }
    }
    v
}

fn header(extra: bool) {
    if extra {
        print!("skew,drag,heat,")
    }
    println!("id,rule,eye,bias,c,dt,half,steps,angle,split,rho,offset,rule_bias,rule_radius,eye_radius,begin,finish,paid,stored,drift,formations,births,gaps,contacts,event,step,site,intervals,longest,n_rule,n_eye,left,right,peak,focus,d,w,q,sqrt_k,sqrt_g,now,estimate,read_d,read_w,close,reference,scatter,trace,exact,truth,retained,decision,debit,carried,energy");
}
fn report(id: usize, w: Setup, s: &Survey, extra: bool) {
    let prefix = if extra {
        format!("{},{},{},", w.skew, w.drag, s.heat)
    } else {
        String::new()
    };
    let base = format!(
        "{prefix}{id},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        w.rule.rate,
        w.eye.rate,
        w.eye.bias,
        w.root * w.root,
        w.dt,
        w.half,
        w.steps,
        w.angle,
        w.split,
        w.rho,
        w.offset,
        w.rule.bias,
        w.rule.radius,
        w.eye.radius,
        s.start,
        s.end,
        s.paid,
        s.stored,
        s.drift,
        s.rule_births,
        s.eye_births,
        s.blanks,
        s.visits.len()
    );
    if s.visits.is_empty() {
        println!("{base},0,-1,-1,0,0,0,0,0,0,0,0,-1,-1,0,0,0,_,lost,-1,-1,0,0,0,_,0,??,??,??,0,0,0")
    }
    let mut last: Option<Visit> = None;
    for (k, &v) in s.visits.iter().enumerate() {
        let now = v.contact.input.now;
        let previous = last.and_then(|p| p.contact.input.now);
        let ideal = Input {
            now,
            trace: previous,
        };
        let truth = flags(
            last.and_then(|p| p.physical.zip(v.physical))
                .map(|(a, b)| a.changes(b)),
        );
        let current = v.read();
        let fit = as_shape(current);
        let accurate = yes(fit.zip(v.physical).is_some_and(|(a, b)| a.close(b)));
        let z = v.rule;
        let e = v.contact.echo;
        let exact = yes(e.mark.is_some() && e.mark == previous);
        let [q, u, g] = v.sample;
        let leading = format!(
            "{base},{},{},{},{},{},{},{},{},{},{},{},{}",
            k + 1,
            v.t,
            v.j,
            v.blanks,
            v.longest,
            z.count,
            v.eye.count,
            z.left,
            z.right,
            z.peak,
            z.at,
            lengths(v.physical)
        );
        println!(
            "{leading},{q},{u},{g},{},{},{},{accurate},{},{},{},{exact},{truth},{},{},{},{},{}",
            mark(now),
            state(current),
            lengths(fit),
            e.reference,
            e.scatter,
            mark(e.mark),
            ideal.reply(),
            v.contact.input.reply(),
            v.contact.paid,
            v.carried,
            v.energy
        );
        last = Some(v)
    }
}
fn reports(setups: Vec<Setup>) {
    batch(setups, false)
}
fn batch(setups: Vec<Setup>, extra: bool) {
    header(extra);
    for (j, w) in setups.into_iter().enumerate() {
        report(j, w, &survey(w), extra)
    }
}
fn skew() -> Vec<Setup> {
    let mut v = vec![];
    for a in [2.9, 3., 3.05, 3.1, 3.2] {
        for b in [2.5, 2.65, 2.8, 2.95] {
            for skew in [0.3, 0.5, 0.7] {
                v.push(Setup {
                    skew,
                    ..compact(a, b, 0.)
                });
            }
        }
    }
    v
}
fn friction() -> Vec<Setup> {
    let screen = screen();
    let mut v = vec![];
    for id in [7, 37, 50, 67, 74, 89, 99, 151] {
        for drag in [0., 0.25, 0.5, 1., 1.5, 2., 2.5, 4.] {
            v.push(Setup { drag, ..screen[id] })
        }
    }
    v
}

#[path = "trials/cone.rs"]
mod cone;
#[path = "trials/controls.rs"]
mod controls;
#[path = "trials/endpoints.rs"]
mod endpoints;
#[path = "trials/other.rs"]
mod other;
#[path = "trials/pair.rs"]
mod pair;
#[path = "trials/path.rs"]
mod path;
#[path = "trials/shared.rs"]
mod shared;
#[path = "trials/standing.rs"]
mod standing;
#[path = "trials/stretch.rs"]
mod stretch;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("refine") => shared::refine(),
        Some("shared") => shared::sweep(),
        Some("controls") => controls::controls(),
        Some("erase") => controls::erase(),
        Some("scene") => other::scene(),
        Some("later") => other::later(),
        Some("alone") => other::alone(),
        Some("parts") => other::parts(),
        Some("endpoints") => endpoints::sweep(),
        Some("reciprocal") => pair::reciprocal(),
        Some("pair") => pair::cross(),
        Some("pilot") => reports(pilot()),
        Some("screen") => reports(screen()),
        Some("standing") => standing::test(),
        Some("path") => path::record(),
        Some("cone") => cone::search(),
        Some("twins") => cone::twins(),
        Some("stretch") => stretch::run(),
        Some("pressure") => stretch::pressure(),
        Some("friction") => batch(friction(), true),
        Some("skew") => batch(skew(), true),
        Some("cool") => batch(
            skew()
                .into_iter()
                .map(|s| Setup { drag: 1.5, ..s })
                .collect(),
            true,
        ),
        Some("holdout") => batch(holdout(), true),
        _ => panic!("unknown table"),
    }
}
