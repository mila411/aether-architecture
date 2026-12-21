#![forbid(unsafe_code)]
use aether_vane::*;

#[derive(Clone, Copy, Default)]
struct Book {
    dose: f64,
    out: f64,
    heat: f64,
    peak: f64,
}
impl Book {
    fn add(&mut self, before: f64, x: Front, y: Passage, after: f64) {
        self.dose += energy(x);
        self.out += energy(y.light);
        self.heat += y.heat;
        self.peak = self
            .peak
            .max((before + energy(x) - after - y.exported()).abs());
        assert!(after.is_finite() && y.exported().is_finite());
    }
    fn step(&mut self, b: &mut Vane, x: Front) -> Front {
        let before = b.energy();
        let y = b.contact(x);
        self.add(before, x, y, b.energy());
        y.light
    }
    fn frame(&mut self, t: &mut Triangle, x: Front) -> Front {
        let before = t.energy();
        let y = t.contact(x);
        self.add(before, x, y, t.energy());
        y.light
    }
}

fn mirror<T>([a, b, c]: [T; 3]) -> [T; 3] {
    [a, c, b]
}

fn gap(b: &Vane) -> f64 {
    b.mouths[1].q - b.mouths[2].q
}

#[path = "testbed/allocation.rs"]
mod allocation;
#[path = "testbed/alone.rs"]
mod alone;
#[path = "testbed/choice.rs"]
mod choice;
#[path = "testbed/encounters.rs"]
mod encounters;
#[path = "testbed/limits.rs"]
mod limits;
#[path = "testbed/load.rs"]
mod load;
#[path = "testbed/orbit.rs"]
mod orbit;
#[path = "testbed/past.rs"]
mod past;
#[path = "testbed/reader.rs"]
mod reader;
#[path = "testbed/ring.rs"]
mod ring;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("choices") => choice::choices(),
        Some("lean") => choice::lean(),
        Some("triangles") => ring::triangles(),
        Some("legacy") => past::legacy(),
        Some("drift") => past::drift(),
        Some("orders") => encounters::orders(),
        Some("alone") => alone::alone(),
        Some("range") => reader::range(),
        Some("wear") => reader::wear(),
        Some("orbit") => orbit::orbit(),
        Some("basins") => orbit::basins(),
        Some("paired") => load::paired(),
        Some("allocation") => allocation::allocation(),
        Some("margin") => allocation::margin(),
        Some("saturation") => limits::saturation(),
        Some("darkness") => limits::darkness(),
        _ => {
            eprintln!("supply a table stem from docs/vane");
            std::process::exit(2)
        }
    }
}
