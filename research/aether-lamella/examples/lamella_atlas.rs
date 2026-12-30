#![forbid(unsafe_code)]
//! Every combination, including failed first marks and late arrivals.
#[path = "book/files.rs"]
mod files;
#[path = "book/screen.rs"]
mod screen;
use aether_lamella::{bench::Trial, Launch, Pickup};
fn main() {
    let (dir, sample) = files::output();
    let l = Launch::prepare().unwrap();
    for (name, tap) in [("face", Pickup::Face), ("bond", Pickup::Bond)] {
        let mut table = screen::header();
        let mut i = 0;
        for share in [0.125, 0.25, 0.5] {
            for bond in [8., 32., 128., 512.] {
                for shear in [8., 32., 128., 512.] {
                    for viscosity in [0.03125, 0.25] {
                        for z in [0.03125, 0.125, 0.5, 2., 8.] {
                            for length in [1, 2, 4, 7] {
                                i += 1;
                                if sample && ![1, 40, 851, 1563, 1920].contains(&i) {
                                    continue;
                                }
                                let mut t = Trial::default();
                                let a = &mut t.setup.surface;
                                a.pickup = tap;
                                a.share = share;
                                a.bond = bond;
                                a.shear = shear;
                                a.viscosity = viscosity;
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
        assert_eq!(i, 1920);
        files::save(&dir, name, table);
    }
}
