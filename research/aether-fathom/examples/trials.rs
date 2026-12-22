#![forbid(unsafe_code)]
//! Records are bench observations. No episode index enters the line.
use aether_fathom::{observe::*, *};
use std::f64::consts::PI;

fn flag(b: bool) -> u8 {
    u8::from(b)
}
fn guide(law: Law, half: f64, k: Kick) -> Line {
    let mut a = Line::new(law, (half / law.h).round() as usize);
    a.prepare(|x| k.at(x));
    a
}
fn ticks(law: Law, t: f64) -> usize {
    (t / law.dt).round() as usize
}

fn sequence(a: &mut Line, until: usize) -> (Vec<Episode>, f64) {
    let mut events = Vec::new();
    let mut heat = 0.;
    for t in 0..=until {
        record(&mut events, t, ridge(a));
        if t < until {
            heat += a.step();
        }
    }
    (events, heat)
}
fn grid() {
    println!("radius,rate,tilt,energy,drift,episodes,closed,single,forward,reverse,deep,first_x,last_x,first_t,last_t,widest,peak");
    let law = Law::new(0.2);
    let n = ticks(law, 40.);
    for radius in [3., 4., 5.] {
        for rate in [2.5, 3., 3.25, 3.5, 3.75, 4.] {
            for tilt in [0., 0.5, 1., 1.5, 2.] {
                let mut a = guide(law, 48., Kick { rate, tilt, radius });
                let energy = a.energy();
                let (mut ev, _) = sequence(&mut a, n);
                let drift = a.energy() - energy;
                let episodes = ev.len();
                ev.retain(|e| e.end <= n);
                let closed = ev.len();
                let single = ev
                    .iter()
                    .filter(|e| e.begin > 0 && e.most == 1 && e.r.peak.abs() < 3. * PI)
                    .count();
                let deep = ev.iter().filter(|e| e.r.peak.abs() >= 1.5 * PI).count();
                let forward = ev
                    .windows(2)
                    .filter(|p| p[0].r.place < p[1].r.place)
                    .count();
                let reverse = ev
                    .windows(2)
                    .filter(|p| p[0].r.place > p[1].r.place)
                    .count();
                let widest = ev.iter().map(|e| e.r.width).fold(0., f64::max);
                let peak = ev.iter().map(|e| e.r.peak.abs()).fold(0., f64::max);
                let sample = |e: Option<&Episode>| {
                    e.map_or((0., -1.), |e| (e.r.place, e.crown as f64 * law.dt))
                };
                let (x, t) = sample(ev.first());
                let (y, u) = sample(ev.last());
                println!("{radius},{rate},{tilt},{energy},{drift},{episodes},{closed},{single},{forward},{reverse},{deep},{x},{y},{t},{u},{widest},{peak}");
            }
        }
    }
}
#[path = "trials/comparisons.rs"]
mod comparisons;
#[path = "trials/controls.rs"]
mod controls;
#[path = "trials/optical.rs"]
mod optical;
#[path = "trials/passage.rs"]
mod passage;
#[path = "trials/range.rs"]
mod range;
#[path = "trials/rates.rs"]
mod rates;
#[path = "trials/scale.rs"]
mod scale;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("grid") => grid(),
        Some("episodes") => passage::episodes(),
        Some("blanks") => passage::blanks(),
        Some("profiles") => passage::profiles(),
        Some("standing") => controls::standing(),
        Some("turns") => controls::turns(),
        Some("sources") => optical::sources(),
        Some("kicks") => rates::kicks(),
        Some("twins") => rates::twins(),
        Some("taper") => optical::taper(),
        Some("calibration") => scale::calibration(),
        Some("fit") => scale::fit(),
        Some("far") => range::far(),
        Some("blind") => range::blind(),
        Some("choices") => range::choices(),
        Some("price") => range::price(),
        Some("changes") => range::changes(),
        Some("resolution") => range::resolution(),
        Some("legacy") => comparisons::legacy(),
        Some("scale") => comparisons::scale(),
        Some("aliases") => comparisons::aliases(),
        Some("crossings") => range::crossings(),
        Some("breaks") => range::breaks(),
        Some("depth") => range::depth(),
        Some("shallow") => range::shallow(),
        Some("rivals") => range::rivals(),
        Some("levels") => range::levels(),
        _ => panic!("unknown trial"),
    }
}
