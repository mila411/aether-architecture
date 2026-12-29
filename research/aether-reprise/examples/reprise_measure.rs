#![forbid(unsafe_code)]
//! Emit the paired bench records from the exact absorbed optical planes.
//! The ordinary CLI instead propagates a new field on every invocation.
#[path = "book/changes.rs"]
mod changes;
#[path = "book/cross.rs"]
mod cross;
#[path = "book/input.rs"]
mod input;
#[path = "book/run.rs"]
mod run;
use run::{Tables, Trial};
use std::{env, fs, path::Path};
fn main() {
    let a: Vec<_> = env::args_os().skip(1).collect();
    let small = a.first().is_some_and(|s| s == "--sample");
    let args = &a[usize::from(small)..];
    assert!(
        matches!(args.len(), 1 | 3),
        "reprise_measure [--sample] NEW_DIR [BASE RESERVE]"
    );
    let out = Path::new(&args[0]);
    let mut list = input::read(args.get(1).map_or(Path::new("docs/witness"), Path::new));
    if small {
        list.retain(|r| r.base());
        assert_eq!(list.len(), 1);
    } else {
        assert_eq!(list.len(), 71);
        list.extend(input::read(
            args.get(2)
                .map_or(Path::new("docs/witness/reserve"), Path::new),
        ));
        assert_eq!(list.len(), 83);
    }
    let mut tables = Tables::new();
    for t in &list {
        for name in [
            "recall", "linear", "hold", "stiff", "open", "absorber", "heavy", "light", "mixed",
            "soft",
        ] {
            tables.add(t, Trial::new(name))
        }
        if t.name == "base" && matches!(t.n, 32 | 64 | 128 | 256) {
            for name in ["recall", "hold", "stiff", "heavy"] {
                for sub in [1, 2, 4, 8] {
                    for end in [false, true] {
                        if sub != 1 || end {
                            tables.add(
                                t,
                                Trial {
                                    sub,
                                    end,
                                    ..Trial::new(name)
                                },
                            )
                        }
                    }
                }
            }
        }
    }
    let t = list.iter().find(|t| t.base()).unwrap();
    let crossed = cross::cross(t);
    let sweep = changes::sweep(t, small);
    let residue = changes::residue(&list, small);
    fs::create_dir(out).unwrap();
    for (name, s) in [
        ("runs", tables.runs),
        ("contacts", tables.log),
        ("windows", tables.scores),
        ("trace", tables.trace),
        ("cross", crossed),
        ("changes", sweep),
        ("residue", residue),
    ] {
        println!("{name} {} rows", s.lines().count() - 1);
        fs::write(out.join(format!("{name}.csv")), s).unwrap()
    }
}
