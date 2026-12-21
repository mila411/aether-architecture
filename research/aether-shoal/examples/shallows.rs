#![forbid(unsafe_code)]
use aether_shoal::{bench::*, *};

const BASE: usize = 32;
const LAG: usize = 8;

#[derive(Clone, Copy, Default)]
struct Account {
    bill: Ledger,
    peak: f64,
    dump: f64,
}
impl Account {
    fn step(&mut self, s: &mut Sheet, x: impl FnMut(usize) -> Beam) -> Ledger {
        let e = s.energy();
        let f = s.tick(x);
        let after = s.energy();
        assert!(after.is_finite() && f.spent().is_finite());
        self.peak = self.peak.max((e + f.input - after - f.spent()).abs());
        self.bill.add(f);
        f
    }
    fn dark(&mut self, s: &mut Sheet) {
        self.step(s, |_| Beam::OFF);
    }
}

#[derive(Clone, Copy)]
struct Plan {
    air: Medium,
    range: usize,
    ring: bool,
    one: bool,
    left: i32,
    right: i32,
    lag: usize,
    width: usize,
    amp: f64,
}

impl Plan {
    fn plain(ring: bool, one: bool) -> Self {
        Self {
            air: Medium::default(),
            range: BASE,
            ring,
            one,
            left: 1,
            right: 1,
            lag: LAG,
            width: 7,
            amp: 2.,
        }
    }
    fn length(self) -> usize {
        if self.ring {
            2 * self.range
        } else {
            10 * self.range + 1
        }
    }
    fn sheet(self) -> Sheet {
        Sheet::new(
            self.length(),
            self.air,
            if self.ring {
                Boundary::Ring
            } else {
                Boundary::Open
            },
        )
    }
    fn light(self, n: usize, i: usize) -> Beam {
        if n != 0 && n != self.lag {
            return Beam::OFF;
        }
        let len = self.length();
        let mid = len / 2;
        let a = if self.one { mid } else { mid - self.range };
        let slot = |x, sign| {
            Patch {
                center: x,
                radius: self.width / 2,
                beam: Beam::new(H * self.amp, (sign < 0) ^ (n > 0)),
            }
            .at(
                i,
                len,
                if self.ring {
                    Boundary::Ring
                } else {
                    Boundary::Open
                },
            )
        };
        let first = slot(a, self.left);
        if self.one || first != Beam::OFF {
            first
        } else {
            slot(mid + self.range, self.right)
        }
    }
}

#[path = "shallows/fresh.rs"]
mod fresh;
#[path = "shallows/hidden.rs"]
mod hidden;
#[path = "shallows/orders.rs"]
mod orders;
#[path = "shallows/reader.rs"]
mod reader;
#[path = "shallows/rebirth.rs"]
mod rebirth;
#[path = "shallows/shore.rs"]
mod shore;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("pulse") => rebirth::pulse(),
        Some("births") => rebirth::births(),
        Some("atlas") => shore::atlas(),
        Some("cuts") => shore::cuts(),
        Some("returns") => shore::returns(),
        Some("bound") => shore::bound(),
        Some("loaded") => reader::loaded(),
        Some("challenge") => reader::challenge(),
        Some("pilot") => reader::pilot(),
        Some("impostors") => reader::impostors(),
        Some("interiors") => orders::interiors(),
        Some("serial") => orders::serial(),
        Some("second") => orders::second(),
        Some("crossing") => hidden::crossing(),
        Some("reflection") => hidden::reflection(),
        Some("bridge") => hidden::bridge(),
        Some("buckets") => reader::buckets(),
        Some("sealed") => hidden::sealed(),
        Some("stagger") => fresh::stagger(),
        Some("virgin") => fresh::virgin(),
        Some("paths") => fresh::paths(),
        Some("residue") => orders::residue(),
        _ => {
            eprintln!("give a table stem from docs/shoal");
            std::process::exit(2)
        }
    }
}
