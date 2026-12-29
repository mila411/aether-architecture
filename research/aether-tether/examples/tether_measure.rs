#![forbid(unsafe_code)]
//! Laboratory records. Only this bench sees labels, section numbers,
//! the observation horizon and the clearance of the measuring scale.
#[path = "bench/cuts.rs"]
mod cuts;
#[path = "../../aether-reprise/examples/book/input.rs"]
mod input;
#[path = "bench/trials.rs"]
mod trials;
use aether_harp::Reading;
use aether_tether::{setups::DEVICES, Tether};
use input::Road;
use std::{env, fs, path::Path};

const MARK: f64 = 1e-5;

fn at(
    a: &mut Tether,
    t: &Road,
    past: usize,
    j: usize,
    q: usize,
    light: &mut Reading,
) -> aether_tether::Step {
    if (j - 1) % q == 0 {
        light.received[0] = t.planes[1 + (j - 1) / q][past];
        a.absorb(light, t.n).unwrap()
    }
    a.step().unwrap()
}
fn lamp() -> Reading {
    Reading {
        received: vec![0.],
        ..Reading::default()
    }
}
fn edge(end: bool) -> &'static str {
    if end {
        "end"
    } else {
        "start"
    }
}
fn main() {
    let a: Vec<_> = env::args_os().skip(1).collect();
    let small = a.first().is_some_and(|s| s == "--sample");
    let args = &a[usize::from(small)..];
    assert!(
        matches!(args.len(), 1 | 3),
        "tether_measure [--sample] NEW_DIR [BASE RESERVE]"
    );
    let root = Path::new(&args[0]);
    assert!(!root.exists(), "use a new directory");
    let mut list = input::read(args.get(1).map_or(Path::new("docs/witness"), Path::new));
    if small {
        list.retain(Road::base);
        assert_eq!(list.len(), 1)
    } else {
        assert_eq!(list.len(), 71);
        list.extend(input::read(
            args.get(2)
                .map_or(Path::new("docs/witness/reserve"), Path::new),
        ));
        assert_eq!(list.len(), 83)
    }
    let mut book = trials::Book::new();
    for t in &list {
        for name in DEVICES {
            book.group(t, name, 4, false);
        }
        if t.name == "base" && matches!(t.n, 32 | 64 | 128 | 256) {
            for name in ["echo", "short", "pure", "phantom", "duet"] {
                for q in [2, 4, 8, 16] {
                    for end in [false, true] {
                        if q != 4 || end {
                            book.group(t, name, q, end)
                        }
                    }
                }
            }
        }
    }
    let t = list.iter().find(|t| t.base()).unwrap();
    let tests = cuts::study(t, small);
    fs::create_dir(root).unwrap();
    for (name, rows) in [
        ("runs", book.runs),
        ("ledger", book.ledger),
        ("windows", book.windows),
        ("trace", book.trace),
        ("waves", book.waves),
        ("rest", book.rest),
        ("search", tests.search),
        ("cuts", tests.cuts),
        ("branches", tests.branches),
        ("mix", tests.mix),
    ] {
        println!("{name} {}", rows.lines().count() - 1);
        fs::write(root.join(format!("{name}.csv")), rows).unwrap()
    }
}
