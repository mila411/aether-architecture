#![forbid(unsafe_code)]
//! Only the laboratory holds more than one world. Plain trials end at
//! the first sampled fixed point, or after 64 mechanical time units.
#[path = "book/atlas.rs"]
mod atlas;
#[path = "../../aether-reprise/examples/book/input.rs"]
mod input;
#[path = "book/records.rs"]
mod records;
#[path = "book/retreat.rs"]
mod retreat;
#[path = "book/returning.rs"]
mod returning;
#[path = "book/search.rs"]
mod search;
#[path = "book/stability.rs"]
mod stability;
use aether_felt::{
    bench::{standard, Record, Trial, MARK},
    setups::setup,
};
use std::{env, fs, path::Path};

fn write(dir: &Path, name: &str, rows: String) {
    assert!(rows.ends_with('\n') && !rows.contains("NaN") && !rows.contains("inf,"));
    let n = rows.lines().count() - 1;
    println!("{name} {n} rows, {} bytes", rows.len());
    let file = dir.join(format!("{name}.csv"));
    assert!(!file.exists());
    fs::write(file, rows).unwrap()
}

fn trial(name: &str, case: &str, q: usize, v: f64) -> Trial {
    standard(name, case, q, v).unwrap()
}

fn pass(r: &Record, i: usize) -> bool {
    r.fixed > 0 && r.end[i].x[0] >= MARK && r.marks[i].first >= MARK && r.marks[i].leave == 0
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let sample = args.first().is_some_and(|s| s == "--sample");
    let a = &args[usize::from(sample)..];
    let (dest, base, reserve) = match a {
        [d] => (d, "docs/witness", "docs/witness/reserve"),
        [d, b, r] if !sample => (d, b.as_str(), r.as_str()),
        _ => panic!("felt_measure [--sample] NEW_DIRECTORY [BASE RESERVE]"),
    };
    let dir = Path::new(dest);
    fs::create_dir(dir).unwrap();
    let mut roads = input::read(Path::new(base));
    if sample {
        roads.retain(input::Road::base);
        assert_eq!(roads.len(), 1)
    } else {
        assert_eq!(roads.len(), 71);
        roads.extend(input::read(Path::new(reserve)));
        assert_eq!(roads.len(), 83);
    }
    let v = atlas::make(dir, &roads, sample);
    let mut book = records::Book::new();
    for &q in if sample {
        &[4][..]
    } else {
        &[2, 4, 8, 16, 32, 64, 128][..]
    } {
        for d in ["hold", "pair"] {
            for case in [
                "main", "both", "tail", "empty", "opposite", "later", "reverse", "mirror",
            ] {
                book.run(d, case, trial(d, case, q, v[3]), |_| 1.);
            }
            stability::contrast(&mut book, d, q, v[3]);
        }
        for case in ["main", "reverse"] {
            book.run("echo", case, trial("echo", case, q, v[3]), |_| 1.);
        }
        retreat::study(&mut book, q, v[3]);
        returning::replay(&mut book, q, v[3]);
    }
    book.save(dir);
    if !sample {
        returning::sweep(dir, v[3]);
        stability::sweep(dir, v[3]);
        search::sweep(dir, v[2], v[3]);
    }
}
