#![forbid(unsafe_code)]
//! Standalone reader. No solver, animation or external library is linked.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    ops::Index,
    path::Path,
    rc::Rc,
};
#[path = "tether/copies.rs"]
mod copies;
#[path = "tether/fields.rs"]
mod fields;
#[path = "tether/ledger.rs"]
mod ledger;
#[path = "tether/phase.rs"]
mod phase;
const ROOT: &str = "docs/tether";
const CLEAR: f64 = 1e-5;
const PAST: [&str; 4] = ["live", "once", "late", "bare"];
const TABLES: &[(&str, usize, u64)] = &[
    ("runs", 5540, 0xdb1fd6bea56fd6a6),
    ("ledger", 5540, 0x159596760f8fca1e),
    ("windows", 1385, 0x8cb7a6449d4116dc),
    ("rest", 104, 0xbaf7a7e1c372e900),
    ("trace", 5448, 0x2242cbc5241f2d10),
    ("waves", 16134, 0xd7502d94b782e167),
    ("search", 960, 0xa4432f8083babd89),
    ("cuts", 312, 0xe928e78caf48ec6c),
    ("branches", 2232, 0xc6abe9221a7b50de),
    ("mix", 2479, 0xc2ebbef2c71d041a),
    ("calibration", 540, 0x74c7ad66b529340b),
    ("exchange", 1740, 0x3f04d7464672f770),
    ("phase", 1084, 0x2622a83a0fe1faa4),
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
    fn main(&self) -> bool {
        self.u("q") == 4 && &self["edge"] == "start"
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

fn compare(root: &Path, sample: bool) {
    let mut rows = 0;
    let mut varied = 0;
    for &(name, _, _) in TABLES {
        let raw = fs::read_to_string(root.join(format!("{name}.csv"))).unwrap();
        let h = fs::read_to_string(format!("{ROOT}/{name}.csv")).unwrap();
        assert_eq!(raw.lines().next(), h.lines().next());
        let mut a = table(name);
        let b = parse(&raw);
        if sample {
            match name {
                "runs" | "windows" | "ledger" => a.retain(Row::base),
                "search" | "calibration" => a.clear(),
                "branches" | "cuts" => a.retain(|r| &r["pass"] == "selected"),
                "phase" => a.retain(|r| r.main() && &r["pass"] != "grid"),
                "exchange" => a.retain(|r| r.main() && [48, 56].contains(&r.u("offset"))),
                _ => (),
            }
        }
        assert_eq!(a.len(), b.len(), "{name}");
        for (x, y) in a.iter().zip(&b) {
            rows += 1;
            if x.data == y.data {
                continue;
            }
            varied += 1;
            for k in x.names.keys().map(String::as_str) {
                if x[k] == y[k] {
                    continue;
                }
                // Differing libm implementations on the free flight.
                // Dates, marks, blanks and all interventions stay exact.
                match (name, k) {
                    ("ledger", "guide") | ("trace", "x" | "v") => {
                        assert_eq!(x.f(k) == 0., y.f(k) == 0.);
                        close(x.f(k), y.f(k), 1e-16)
                    }
                    _ => panic!("{name} {} changed {k}", x.key(2)),
                }
            }
        }
    }
    println!("Compared {rows} rows, {varied} with allowed last-place differences")
}
fn verify() {
    let csv = fs::read_dir(ROOT)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|p| p.ends_with(".csv"))
        .collect::<BTreeSet<_>>();
    assert_eq!(csv, TABLES.iter().map(|t| format!("{}.csv", t.0)).collect());
    ledger::verify();
    fields::verify();
    copies::verify();
    phase::verify();
    println!(
        "Verified {} tables, {} rows",
        TABLES.len(),
        TABLES.iter().map(|r| r.1).sum::<usize>()
    );
}
fn main() {
    verify();
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (),
        [p] => compare(Path::new(p), false),
        [s, p] if s == "--sample" => compare(Path::new(p), true),
        _ => panic!("check_tether [--sample] [DIRECTORY]"),
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn whole_archive() {
        super::verify()
    }
    #[test]
    #[should_panic]
    fn no_nonfinite_numbers() {
        super::parse("x\nNaN\n")[0].f("x");
    }
    #[test]
    #[should_panic]
    fn no_ragged_rows() {
        super::parse("x,y\n1\n");
    }
}
