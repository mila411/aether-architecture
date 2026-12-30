#![forbid(unsafe_code)]
//! Exploratory. Keep every shoe elastic up to yield. Separate changes
//! on a soft, unspent contact from changes after the first arrest.
#[path = "book/files.rs"]
mod files;
#[path = "book/screen.rs"]
mod screen;
use aether_lamella::{bench::Trial, Launch, MESHES};

fn material(q: usize, shear: f64) -> Trial {
    let mut t = Trial {
        q,
        ..Trial::default()
    };
    t.setup = t.setup.compliant(256.);
    let s = &mut t.setup.surface;
    s.share = 0.5;
    s.bond = 32.;
    s.shear = shear;
    t.setup.bridge.z = 2.;
    t.setup.bridge.length = [1; 3];
    t
}

fn main() {
    let (dir, sample) = files::output();
    let l = Launch::prepare().unwrap();
    let mut csv = screen::header();
    let mut id = 0;
    for q in MESHES {
        for (base, step) in [(9., 0.125), (55., 1.)] {
            for i in 0..=16 {
                id += 1;
                if sample && !(q <= 8 && [6, 12].contains(&i)) {
                    continue;
                }
                let t = material(q, base + step * f64::from(i));
                let p = t.compare(l, |_, _| {}).unwrap();
                screen::row(&mut csv, id, t, &p);
            }
        }
    }
    assert_eq!(id, 238);
    files::save(&dir, "firm", csv);
    let mut csv = screen::header();
    id = 0;
    for bond in [1., 8., 32., 128.] {
        for z in [0.125, 0.5, 1., 2., 4., 8.] {
            for length in [1, 2, 4, 8, 16] {
                for i in 1..=16 {
                    id += 1;
                    if sample && ![1, 96, 451, 915, 1014, 1360, 1920].contains(&id) {
                        continue;
                    }
                    let mut t = material(8, f64::from(i) / 32.);
                    t.setup.surface.strength = 32.;
                    t.setup.surface.bond = bond;
                    t.setup.bridge.z = z;
                    t.setup.bridge.length = [length; 3];
                    let p = t.compare(l, |_, _| {}).unwrap();
                    screen::row(&mut csv, id, t, &p);
                }
            }
        }
    }
    assert_eq!(id, 1920);
    files::save(&dir, "soft", csv);
}
