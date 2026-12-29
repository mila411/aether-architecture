#![forbid(unsafe_code)]
//! Independent audit. Compile with rustc from the checkout root.
//! No simulator or rendering code is linked.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    ops::Index,
    path::Path,
    rc::Rc,
};
#[path = "witness/claims.rs"]
mod claims;
#[path = "witness/physics.rs"]
mod physics;
const ROOT: &str = "docs/witness";
// FNV-1a identifies accidental edits. Physical checks are independent.
#[rustfmt::skip]
const TABLES:&[(&str,usize,u64)]=&[
("bounds.csv",128,0xcaee8d09dd95e321),
("carriage.csv",996,0xa59779e1078645ec),
("cross.csv",272,0x72f738b1c6dccf78),
("flight.csv",364,0x3558bfd2292a893b),
("guide.csv",1162,0xb625f10b98ce14f5),
("hands.csv",830,0x0c8374155020e03f),
("loss.csv",415,0xa1b7c7b1c1d8d387),
("paths.csv",1504,0xbcbed688f626b48c),
("planes.csv",15349,0x12299ff8f6c827d2),
("reserve/planes.csv",5067,0x38b3df7ee5472440),
("reserve/roads.csv",48,0x75a935d914736028),
("roads.csv",284,0xe0089c6c34ac39b0),
("sharing.csv",129,0x8fa8364f83175fb4),
("slide.csv",308,0xb4708676845ec65b),
("standards.csv",83,0x83b25e9a516eb2d8),
("throws.csv",2272,0x048f97fad58d6443),
("trace.csv",2884,0xd04c01803c7d59d3),
("votes.csv",71,0xd8722997af62ab5e),
("words.csv",1456,0xbe9e94b4d320b860),
];
const PAST: [&str; 4] = ["live", "once", "late", "bare"];
type Key = (String, usize);
struct Row {
    names: Rc<BTreeMap<String, usize>>,
    fields: Vec<String>,
}
impl Index<&str> for Row {
    type Output = str;
    fn index(&self, k: &str) -> &str {
        &self.fields[self.names[k]]
    }
}
impl Row {
    fn f(&self, k: &str) -> f64 {
        let x = self[k].parse::<f64>().unwrap();
        assert!(x.is_finite());
        x
    }
    fn u(&self, k: &str) -> usize {
        self[k].parse().unwrap()
    }
    fn key(&self) -> Key {
        (self["case"].to_owned(), self.u("n"))
    }
    fn primary(&self) -> bool {
        &self["case"] == "base" && self.u("n") == 64
    }
    fn wide(&self) -> bool {
        &self["case"] != "narrow"
    }
}
fn parse(raw: &str) -> Vec<Row> {
    let mut lines = raw.lines();
    let head = lines.next().unwrap();
    let names = Rc::new(
        head.split(',')
            .enumerate()
            .map(|(i, s)| (s.to_owned(), i))
            .collect::<BTreeMap<_, _>>(),
    );
    assert!(!names.contains_key("") && head.split(',').count() == names.len());
    lines
        .map(|s| {
            let fields = s.split(',').map(String::from).collect::<Vec<_>>();
            assert_eq!(fields.len(), names.len(), "wrong number of fields in {s}");
            Row {
                names: names.clone(),
                fields,
            }
        })
        .collect()
}
fn rows(stem: &str) -> Vec<Row> {
    let path = format!("{stem}.csv");
    let raw = fs::read_to_string(Path::new(ROOT).join(&path)).unwrap();
    let (_, n, hash) = TABLES.iter().find(|e| e.0 == path).unwrap();
    assert_eq!(
        raw.bytes()
            .fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b))
                .wrapping_mul(0x100000001b3)),
        *hash,
        "changed {path}"
    );
    let v = parse(&raw);
    assert_eq!(v.len(), *n);
    v
}
fn close(a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol,
        "{a:.16e} differs from {b:.16e} beyond {tol}"
    );
}
/// In the measured platform pair, only these three diagnostic columns
/// needed a floating allowance. This comparison intentionally fails
/// closed on other changes, even changes to an event time by one cell.
fn replica(base: &Path, reserve: &Path, meters: &Path) {
    let mut exact = 0;
    let mut changed = 0;
    let mut worst = 0_f64;
    for &(name, _, _) in TABLES {
        let archived = fs::read_to_string(Path::new(ROOT).join(name)).unwrap();
        let f = match name {
            "planes.csv" | "roads.csv" => base.join(name),
            _ if name.starts_with("reserve/") => {
                reserve.join(name.strip_prefix("reserve/").unwrap())
            }
            _ => meters.join(name),
        };
        let candidate = fs::read_to_string(f).unwrap();
        if candidate == archived {
            exact += 1;
            continue;
        }
        let head = archived.lines().next().unwrap();
        assert_eq!(candidate.lines().next(), Some(head));
        let a = parse(&archived);
        let b = parse(&candidate);
        assert_eq!(a.len(), b.len());
        for (i, (r, s)) in a.iter().zip(b).enumerate() {
            if r.fields == s.fields {
                continue;
            }
            changed += 1;
            for key in head.split(',') {
                if r[key] == s[key] {
                    continue;
                }
                assert!(
                    matches!(
                        (name, key),
                        ("words.csv", "heat_end" | "energy_end") | ("flight.csv", "transfer_error")
                    ),
                    "{name} row {i} column {key}"
                );
                close(r.f(key), s.f(key), 1e-15);
                worst = worst.max((r.f(key) - s.f(key)).abs());
            }
        }
    }
    println!("{exact} byte-identical tables, {changed} differing rows, largest allowed-column difference {worst:e}")
}
fn main() {
    verify();
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if !args.is_empty() {
        assert!(args.len() == 3, "check_witness [BASE RESERVE METERS]");
        replica(
            Path::new(&args[0]),
            Path::new(&args[1]),
            Path::new(&args[2]),
        );
    }
}
fn verify() {
    let mut actual = BTreeSet::new();
    for prefix in ["", "reserve/"] {
        for item in fs::read_dir(Path::new(ROOT).join(prefix)).unwrap() {
            let name = item.unwrap().file_name().into_string().unwrap();
            if name.ends_with(".csv") {
                actual.insert(format!("{prefix}{name}"));
            }
        }
    }
    assert_eq!(actual, TABLES.iter().map(|t| t.0.to_owned()).collect());
    physics::verify();
    claims::verify();
    println!(
        "Witness verified {} tables, {} rows",
        TABLES.len(),
        TABLES.iter().map(|v| v.1).sum::<usize>()
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[should_panic]
    fn missing_column() {
        parse("one,two\n1\n");
    }
    #[test]
    #[should_panic]
    fn alias_column() {
        parse("x,x\n1,2\n");
    }
    #[test]
    #[should_panic]
    fn nonfinite_measurement() {
        parse("x\nNaN\n")[0].f("x");
    }
    #[test]
    #[should_panic]
    fn a_pause_is_not_a_number() {
        parse("x,y\n2,\n")[0].f("y");
    }
    #[test]
    fn archive() {
        verify()
    }
}
