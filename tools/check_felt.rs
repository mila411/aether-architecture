#![forbid(unsafe_code)]
//! An independent ledger and causal check using only the CSV archive.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    ops::Index,
    path::Path,
    rc::Rc,
};
#[path = "felt/envelope.rs"]
mod envelope;
#[path = "felt/limits.rs"]
mod limits;
#[path = "felt/material.rs"]
mod material;
#[path = "felt/timing.rs"]
mod timing;
const ROOT: &str = "docs/felt";
const MARK: f64 = 1e-5;
const Q: [usize; 7] = [2, 4, 8, 16, 32, 64, 128];
const TABLES: &[(&str, usize, u64)] = &[
    ("budgets", 189, 0xf257a2a4cc8620fc),
    ("contrast", 42, 0xdb939eba5f4094d9),
    ("fork", 7, 0xfb77e6076220c36b),
    ("fork_checks", 77, 0x68fe43b1a228502d),
    ("fork_search", 2441, 0x2a52c4e5b54cff1e),
    ("fork_trace", 1855, 0x83edacd51493870d),
    ("marks", 567, 0x3edf9b7f46ea21b5),
    ("neighbours", 296, 0x398f0ed5f2906b5f),
    ("prefix", 552, 0xd187e2b17c59632d),
    ("pulse", 942, 0x826b0fa4da76bd09),
    ("approach", 576, 0x78323c81d1e29ce2),
    ("future", 1992, 0x280e620e0105a084),
    ("range", 1992, 0x02634181783cca48),
    ("release", 7, 0x3c8341aef00e1a2c),
    ("replay", 7, 0x00999d87485a217c),
    ("retreat", 2048, 0xd4d509d68614130e),
    ("return", 168, 0x2f5dc90f85de6d6e),
    ("roads", 1392, 0xc2d143aab90540fb),
    ("route", 4032, 0x7702230d4552e8b6),
    ("search", 6945, 0x60b88930dc87ca47),
    ("traces", 20072, 0xc583284e3c867656),
];
struct Row {
    names: Rc<BTreeMap<String, usize>>,
    data: Vec<String>,
}
impl Index<&str> for Row {
    type Output = str;
    fn index(&self, k: &str) -> &str {
        &self.data[self.names[k]]
    }
}
impl Row {
    fn f(&self, k: &str) -> f64 {
        let v = self[k].parse::<f64>().unwrap();
        assert!(v.is_finite());
        v
    }
    fn u(&self, k: &str) -> usize {
        self[k].parse().unwrap()
    }
    fn base(&self) -> bool {
        &self["case"] == "base" && self.u("n") == 64
    }
    fn key(&self, n: usize) -> String {
        self.data[..n].join(",")
    }
}
fn parse(raw: &str) -> Vec<Row> {
    let mut it = raw.lines();
    let mut names = BTreeMap::new();
    for (i, k) in it.next().unwrap().split(',').enumerate() {
        assert!(!k.is_empty() && names.insert(k.to_owned(), i).is_none());
    }
    let names = Rc::new(names);
    it.map(|s| {
        let data = s.split(',').map(str::to_string).collect::<Vec<_>>();
        assert_eq!(data.len(), names.len());
        assert!(data.iter().all(|t| !t.is_empty()));
        Row {
            names: Rc::clone(&names),
            data,
        }
    })
    .collect()
}
fn table(name: &str) -> Vec<Row> {
    let raw = fs::read_to_string(format!("{ROOT}/{name}.csv")).unwrap();
    let (_, n, hash) = TABLES.iter().find(|v| v.0 == name).unwrap();
    let fp = raw.bytes().fold(0xcbf29ce484222325u64, |a, b| {
        (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    assert_eq!(fp, *hash, "changed {name}.csv");
    let v = parse(&raw);
    assert_eq!(v.len(), *n);
    v
}
fn close(x: f64, y: f64, t: f64) {
    assert!(
        (x - y).abs() <= t,
        "{x:.16e} versus {y:.16e}, tolerance {t:e}"
    );
}

fn single<'a>(rows: &'a [Row], d: &str, case: &str, q: usize, site: &str) -> &'a Row {
    let mut found = rows.iter().filter(|r| {
        &r["device"] == d
            && &r["case"] == case
            && r.u("q") == q
            && (site.is_empty() || &r["site"] == site)
    });
    let one = found.next().unwrap();
    assert!(found.next().is_none());
    one
}

/// Compare a regenerated sample or both full runs, keeping all dates
/// and all floating point columns byte-for-byte.
fn compare(measure: &Path, limit: &Path, future: &Path, small: bool) {
    let mut count = 0;
    for &(name, _, _) in TABLES {
        let ext = name.starts_with("fork") || name == "prefix";
        if small
            && matches!(
                name,
                "neighbours" | "return" | "pulse" | "search" | "route" | "fork_search"
            )
        {
            continue;
        }
        let p = if matches!(name, "future" | "approach") {
            future
        } else if ext {
            limit
        } else {
            measure
        };
        let other = fs::read_to_string(p.join(format!("{name}.csv"))).unwrap();
        let raw = fs::read_to_string(format!("{ROOT}/{name}.csv")).unwrap();
        if !small {
            assert!(other == raw, "{name} differs");
            continue;
        }
        assert_eq!(other.lines().next(), raw.lines().next());
        let mut saved = table(name);
        saved.retain(|r| match name {
            "future" => r.base(),
            "approach" => true,
            "range" | "roads" => r.base() && r.u("q") == 4,
            "retreat" | "traces" | "fork_trace" => true,
            "prefix" => r.u("q") == 4 && [750, 785, 786, 821, 822, 890, 891].contains(&r.u("k")),
            _ => r.u("q") == 4,
        });
        let made = parse(&other);
        assert_eq!(saved.len(), made.len(), "{name}");
        for (x, y) in saved.iter().zip(made) {
            assert_eq!(x.data, y.data, "{name}");
            count += 1
        }
    }
    if small {
        println!("Regenerated {count} sample rows")
    } else {
        println!("All three runs match the archive")
    }
}

fn main() {
    for &(t, _, _) in TABLES {
        table(t);
    }
    material::check();
    timing::check();
    limits::check();
    envelope::check();
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (),
        [flag, d, e, f] if matches!(flag.as_str(), "--sample" | "--full") => {
            compare(Path::new(d), Path::new(e), Path::new(f), flag == "--sample")
        }
        _ => panic!("check_felt [--sample|--full MEASUREMENT_DIR LIMIT_DIR FUTURE_DIR]"),
    }
    println!(
        "Felt · {} tables · {} rows",
        TABLES.len(),
        TABLES.iter().map(|r| r.1).sum::<usize>()
    )
}
