#![forbid(unsafe_code)]
//! Is a previous slip needed? Vary only the force cap along a row of
//! otherwise identical instruments. Try all shoes compliant as well.
#[path = "book/files.rs"]
mod files;
#[path = "book/screen.rs"]
mod screen;
use aether_lamella::{bench::Trial, Launch, Pickup};
fn main() {
    let (dir, sample) = files::output();
    let l = Launch::prepare().unwrap();
    for (name, elastic) in [("strength", false), ("shoes", true)] {
        let mut table = screen::header();
        let mut i = 0;
        for tap in [Pickup::Face, Pickup::Bond] {
            for share in [0.125, 0.5] {
                for bond in [16., 64., 256.] {
                    for shear in [8., 32., 128., 512.] {
                        for z in [0.125, 1., 8.] {
                            for length in [2, 6] {
                                for strength in [1., 2., 4., 8., 16., 32.] {
                                    i += 1;
                                    if sample && ![1, 6, 317, 1112, 1728].contains(&i) {
                                        continue;
                                    }
                                    let mut t = Trial::default();
                                    if elastic {
                                        t.setup = t.setup.compliant(256.)
                                    }
                                    let a = &mut t.setup.surface;
                                    a.pickup = tap;
                                    a.share = share;
                                    a.bond = bond;
                                    a.shear = shear;
                                    a.strength = strength;
                                    t.setup.bridge.z = z;
                                    t.setup.bridge.length = [length; 3];
                                    let r = t.compare(l, |_, _| {}).unwrap();
                                    screen::row(&mut table, i, t, &r);
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(i, 1728);
        files::save(&dir, name, table);
    }
}
