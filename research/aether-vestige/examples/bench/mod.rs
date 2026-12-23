use aether_vestige::{field::*, Law, Light, Rotor};
use std::f64::consts::TAU;
mod ask;
pub use ask::ask;
mod causes;
pub use causes::causes;

const VIEW: usize = 48;
const END: usize = 112;
const LOADS: [f64; 3] = [0., 1. / 64., 1. / 16.];

fn mat(load: f64) -> Material {
    Material {
        load,
        ..Material::default()
    }
}
fn index(t: Option<usize>) -> i32 {
    t.map_or(-1, |v| v as i32)
}
fn light(l: Light, r: Light) -> bool {
    l.a.to_bits() == r.a.to_bits() && l.b.to_bits() == r.b.to_bits()
}
fn same(x: Rotor, y: Rotor) -> bool {
    light(Light::new(x.q, x.p), Light::new(y.q, y.p))
}
fn first(a: &[Meeting], b: &[Meeting], f: impl Fn(&Meeting, &Meeting) -> bool) -> i32 {
    assert_eq!(a.len(), b.len());
    index(a.iter().zip(b).position(|(x, y)| !f(x, y)))
}
fn codes(a: Light, gain: f64) -> [i64; 2] {
    [a.a, a.b].map(|v| (v * gain).round() as i64)
}
fn bits(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

#[derive(Default)]
struct Episode {
    entry: usize,
    end: Option<usize>,
    complete: Option<usize>,
    extent: f64,
    net: f64,
    peak: f64,
    payments: usize,
    work: f64,
}
/// Retrospective only. Do not count imposed displacements as rotation.
fn episodes(law: Law, hits: &[Meeting]) -> Vec<Episode> {
    let mut v = Vec::new();
    let mut current: Option<Episode> = None;
    for (t, c) in hits.iter().enumerate() {
        let e = law.energy(c.after);
        if e <= law.stiffness {
            if let Some(mut r) = current.take() {
                r.end = Some(t);
                v.push(r);
            }
            continue;
        }
        let r = current.get_or_insert_with(|| Episode {
            entry: t,
            ..Episode::default()
        });
        r.net += c.arc / TAU;
        r.extent = r.extent.max(r.net.abs());
        if r.extent >= 1. {
            r.complete.get_or_insert(t);
        }
        r.peak = r.peak.max(e);
        r.payments += usize::from(c.paid > 0.);
        r.work += c.paid;
    }
    if let Some(r) = current {
        v.push(r);
    }
    v
}
fn turn(law: Law, hits: &[Meeting], since: usize) -> i32 {
    index(
        episodes(law, hits)
            .iter()
            .filter(|r| r.entry >= since)
            .find_map(|r| r.complete),
    )
}
fn ready(hits: &[Meeting], since: usize) -> i32 {
    index(
        hits.iter()
            .enumerate()
            .skip(since)
            .find(|(_, h)| h.paid > 0.)
            .map(|(t, _)| t),
    )
}
fn peak(law: Law, hits: &[Meeting]) -> f64 {
    hits.iter().map(|c| law.energy(c.after)).fold(0., f64::max)
}
fn total(hits: &[Meeting]) -> f64 {
    hits.iter().map(|h| h.paid).sum()
}
fn invert(m: Rotor) -> Rotor {
    Rotor { q: -m.q, p: -m.p }
}
fn route(w: Wiring) -> &'static str {
    match w {
        Wiring::Ring => "ring",
        Wiring::Advance => "advance",
        Wiring::Reciprocal => "reciprocal",
        Wiring::Splice => "splice",
    }
}
const WIRES: [Wiring; 3] = [Wiring::Ring, Wiring::Advance, Wiring::Reciprocal];
fn ring(m: Material) -> World {
    World::uniform(
        Bonds {
            width: WIDTH,
            depth: 1,
            wiring: Wiring::Ring,
        },
        m,
        start(),
    )
}
fn watch(w: &mut World, steps: usize) -> Vec<Meeting> {
    let mut v = vec![];
    for _ in 0..steps {
        w.inspect(false, |i, h| {
            if i == 0 {
                v.push(h)
            }
        });
    }
    v
}
mod joined;
pub use joined::joined;
mod twins;
pub use twins::twins;
mod limits;
pub use limits::limits;
mod phase;
pub use phase::phase;
mod splice;
pub use splice::splice;
