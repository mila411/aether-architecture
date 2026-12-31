#![forbid(unsafe_code)]
use aether_murmur::{lab::Blank, Chamber, Material, State};
fn show(w: &Chamber, what: &str, mut z: State, time: usize) {
    let e = z.energy();
    let h = w.heat(&z);
    let marks = w.watch(&mut z, w.rate() * time);
    println!(
        "{what:16}  E {e:10.6}  bath {h:10.6}  error {:10.3e}",
        z.energy() - e
    );
    for (name, m) in ["hand", "load"].into_iter().zip(marks) {
        let at = |n: Option<usize>| {
            n.map_or("-".to_string(), |i| {
                format!("{:.5}", i as f64 / w.rate() as f64)
            })
        };
        println!(
            " {name} peak {:+10.6} at {:>10}   first {:>10}   quiet {:>10}   return {:>10}",
            m.peak,
            at(Some(m.when)),
            at(m.first.map(|p| p.0)),
            at(m.quiet),
            at(m.again)
        );
    }
}
fn main() {
    let w = Chamber::new(Material::default(), 32, false).unwrap();
    for (s, a, c) in [("like", 1, 1), ("unlike", 1, -1), ("one", 1, 0)] {
        show(&w, s, w.pair(a, c), 256);
        for stop in [16, 32, 64, 128] {
            let mut z = w.pair(a, c);
            w.run(&mut z, stop * w.rate());
            w.rest(&mut z);
            show(&w, &format!("{s} at {stop}"), z, 128);
        }
    }
    for kind in [Blank::Bath, Blank::Seated, Blank::Whole] {
        show(&w, &format!("{kind:?}"), w.sample(kind, 0, 20.), 128);
    }
}
