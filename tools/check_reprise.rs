#![forbid(unsafe_code)]
//! Standalone reader. No solver, animation or external library is linked.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    ops::Index,
    path::Path,
    rc::Rc,
};
#[path = "reprise/ledger.rs"]
mod ledger;
#[path = "reprise/limits.rs"]
mod limits;
#[path = "reprise/observation.rs"]
mod observation;
const ROOT: &str = "docs/reprise";
const PAST: [&str; 4] = ["live", "once", "late", "bare"];
const CLEAR: f64 = 1e-5;
const TABLES: &[(&str, usize, u64)] = &[
    ("runs", 3768, 0xe71360920e987380),
    ("contacts", 19309, 0x775016d636e412f2),
    ("trace", 4988, 0x4307de1eadf2b2f9),
    ("windows", 942, 0x5f5b54f343073bd3),
    ("cross", 20, 0xac94bab483fc12e9),
    ("changes", 3720, 0x875a27ee72915d42),
    ("residue", 664, 0xe0a48156506972fc),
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
        self.u("steps") == 1 && &self["edge"] == "start"
    }
    fn key(&self, n: usize) -> String {
        self.data[..n].join(",")
    }
}
fn parse(raw: &str) -> Vec<Row> {
    read_table(raw, false)
}
fn read_table(raw: &str, old_throws: bool) -> Vec<Row> {
    let mut it = raw.lines();
    let mut names = BTreeMap::new();
    for (i, k) in it.next().unwrap().split(',').enumerate() {
        assert!(!k.is_empty() && names.insert(k.to_owned(), i).is_none());
    }
    let names = Rc::new(names);
    it.map(|s| {
        let data = s.split(',').map(str::to_string).collect::<Vec<_>>();
        assert_eq!(data.len(), names.len());
        assert!(data
            .iter()
            .enumerate()
            .all(|(i, t)| !t.is_empty() || old_throws && i == names["margin"]));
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
fn relative(x: f64, y: f64, t: f64) {
    close(x, y, x.abs().max(y.abs()) * t)
}

fn same_column(a: &Row, b: &Row, k: &str) {
    if a[k] == b[k] {
        return;
    }
    assert!(
        !(k == "drag" && a.names.contains_key("mass")),
        "changed material"
    );
    match k {
        "impulse" | "error" => assert!(a.f(k).abs() < 1e-12 && b.f(k).abs() < 1e-12),
        "at" | "seat" | "first_pass" | "back" | "return" => {
            assert_eq!(a.f(k).ceil(), b.f(k).ceil());
            close(a.f(k), b.f(k), 1e-8);
        }
        "y" | "u" | "work" | "strain" | "received" | "work_back" | "speed" | "seat_heat"
        | "stored" | "drag" | "impact" | "rub" | "margin" | "v" | "x" | "heat" | "axial"
        | "x1967" | "v1967" | "x1973" | "x2020" | "R2020" | "delivered" | "incoming" | "R"
        | "T" | "x_R" | "v_R" | "x_T" | "v_T" => relative(a.f(k), b.f(k), 2e-8),
        _ => panic!("changed field {k}"),
    }
}
fn compare(dir: &Path, sample: bool) {
    let mut compared = 0;
    let mut changed = 0;
    for &(name, _, _) in TABLES {
        let mut a = table(name);
        let b = parse(&fs::read_to_string(dir.join(format!("{name}.csv"))).unwrap());
        if sample {
            match name {
                "runs" | "contacts" | "windows" => a.retain(Row::base),
                "changes" | "residue" => {
                    let pick = if name == "changes" { 3 } else { 6 };
                    let mut pairs = a
                        .into_iter()
                        .map(|x| (x.key(pick), x))
                        .collect::<BTreeMap<_, _>>();
                    a = b
                        .iter()
                        .map(|v| pairs.remove(&v.key(pick)).unwrap())
                        .collect();
                    assert_eq!(a.len(), if pick == 3 { 60 } else { 48 });
                }
                _ => (),
            }
        }
        assert_eq!(a.len(), b.len(), "{name}");
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x.names, y.names);
            for k in x.names.keys() {
                same_column(x, y, k)
            }
            compared += 1;
            changed += usize::from(x.data != y.data);
        }
    }
    println!("Reproduction matched {compared} rows, {changed} with allowed floating differences");
}
fn verify() {
    let csv = fs::read_dir(ROOT)
        .unwrap()
        .map(|p| p.unwrap().file_name().into_string().unwrap())
        .filter(|p| p.ends_with(".csv"))
        .collect::<BTreeSet<_>>();
    assert_eq!(csv, TABLES.iter().map(|t| format!("{}.csv", t.0)).collect());
    ledger::verify();
    observation::verify();
    limits::verify();
    println!(
        "Verified {} tables, {} data rows",
        TABLES.len(),
        TABLES.iter().map(|t| t.1).sum::<usize>()
    );
}
fn main() {
    verify();
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (),
        [p] => compare(Path::new(p), false),
        [s, p] if s == "--sample" => compare(Path::new(p), true),
        _ => panic!("check_reprise [--sample] [DIRECTORY]"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive() {
        verify()
    }
    #[test]
    #[should_panic]
    fn no_duplicate_headers() {
        parse("x,x\n1,2\n");
    }
    #[test]
    #[should_panic]
    fn no_truncated_rows() {
        parse("x,y\n1\n");
    }
    #[test]
    #[should_panic]
    fn no_nan() {
        parse("x\nNaN\n")[0].f("x");
    }
    #[test]
    #[should_panic]
    fn no_change_of_contact_section() {
        let r = parse("at\n1\n1.0000000001\n");
        same_column(&r[0], &r[1], "at")
    }
    #[test]
    #[should_panic]
    fn tiny_changes_of_sign_matter() {
        let r = parse("y\n1e-16\n-1e-16\n");
        same_column(&r[0], &r[1], "y")
    }
}
