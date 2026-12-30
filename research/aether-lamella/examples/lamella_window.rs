#![forbid(unsafe_code)]
//! Exploratory transects. Revisit the only coarse-grid prevention and
//! vary the shear stiffness near a different, more strongly loaded arm.
#[path = "book/files.rs"]
mod files;
#[path = "book/screen.rs"]
mod screen;
use aether_lamella::{bench::Trial, Launch, MESHES};
fn main() {
    let (dir, sample) = files::output();
    let l = Launch::prepare().unwrap();
    let mut csv = screen::header();
    let mut id = 0;
    for q in MESHES {
        let mut visit = |t: Trial| {
            id += 1;
            if sample
                && !(q <= 8
                    && (t.setup.surface.share < 0.5 || [16., 40.].contains(&t.setup.surface.shear)))
            {
                return;
            }
            let p = t.compare(l, |_, _| {}).unwrap();
            screen::row(&mut csv, id, t, &p);
        };
        let mut t = Trial {
            q,
            ..Trial::default()
        };
        let a = &mut t.setup.surface;
        a.share = 0.125;
        a.bond = 128.;
        a.viscosity = 0.03125;
        a.shear = 32.;
        t.setup.bridge.z = 0.125;
        t.setup.bridge.length = [2; 3];
        visit(t);
        t.setup.surface.share = 0.5;
        t.setup.surface.bond = 32.;
        t.setup.surface.viscosity = 0.25;
        t.setup.bridge.z = 2.;
        t.setup.bridge.length = [1; 3];
        for full in [false, true] {
            if full {
                t.setup = t.setup.compliant(256.)
            }
            for (base, step) in [(15., 0.125), (32., 1.)] {
                for i in 0..=16 {
                    t.setup.surface.shear = base + step * f64::from(i);
                    visit(t);
                }
            }
        }
    }
    assert_eq!(id, 483);
    files::save(&dir, "window", csv);
}
