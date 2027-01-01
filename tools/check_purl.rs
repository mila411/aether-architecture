#![forbid(unsafe_code)]
//! Independent archive checks. No imports from the experiment.
use std::{fs, path::Path};
#[path = "purl/rk.rs"]
mod rk;
const ROOT: &str = "docs/purl";
#[track_caller]
fn close(x: f64, y: f64, tol: f64) {
    assert!((x - y).abs() <= tol, "{x:.16e} vs {y:.16e}, tol {tol:e}");
}
#[track_caller]
fn near(x: f64, y: f64) {
    close(x, y, 2e-9);
}

#[derive(Clone, Copy)]
struct Row<'a> {
    names: &'a [&'a str],
    data: &'a [&'a str],
}
impl<'a> Row<'a> {
    fn s(&self, key: &str) -> &'a str {
        self.data[self
            .names
            .iter()
            .position(|&s| s == key)
            .unwrap_or_else(|| panic!("missing column {key}"))]
    }
    fn f(&self, key: &str) -> f64 {
        let v = self.s(key).parse::<f64>().unwrap();
        assert!(v.is_finite());
        v
    }
    fn i(&self, key: &str) -> i64 {
        self.s(key).parse().unwrap()
    }
    fn u(&self, key: &str) -> usize {
        self.s(key).parse().unwrap()
    }
    fn yes(&self, key: &str) -> bool {
        self.s(key).parse().unwrap()
    }
}
fn read(dir: &str, table: &str) -> String {
    fs::read_to_string(Path::new(dir).join(format!("{table}.csv"))).unwrap()
}
fn scan(raw: &str, mut f: impl FnMut(Row<'_>)) {
    let mut it = raw.lines();
    let names: Vec<_> = it.next().unwrap().split(',').collect();
    assert!(names
        .iter()
        .enumerate()
        .all(|(i, s)| !s.is_empty() && !names[..i].contains(s)));
    for line in it {
        let data: Vec<_> = line.split(',').collect();
        assert_eq!(names.len(), data.len(), "{line}");
        assert!(!data.contains(&""));
        f(Row {
            names: &names,
            data: &data,
        });
    }
}
fn visit(name: &str, f: impl FnMut(Row<'_>)) {
    scan(&read(ROOT, name), f);
}

#[rustfmt::skip]
const TABLES:&[(&str,&str,usize,u64,usize)]=&[
("survey","free",2048,7382338276100087291,16),
("survey","still",2048,15087901481874934788,16),
("survey","warm",2048,683346864889619693,16),
("recoil","held",3015,17646093164572341665,48),
("recoil","lost",2844,6404636790046931917,42),
("twins","causes",94,8457834898904416872,2),
("twins","twins",376,1757392005463885686,8),
("lives","boundary",256,12487373717855537585,64),
("lives","lives",202,10492613322235884919,4),
("turns","turns",3999,4831518383688616032,27),
("reserved","reserved",3120,14245681466612496537,24),
("release","motion",6921,13521396490636151983,2307),
("release","release",140,14319096359310099418,10),
("release","separation",112,631958975090621296,16),
("restart","restart",189,6565069417557751310,5),
("distance","distance",8,3102303343765849739,4),
("distance","unheard",1732,16191138589098093773,1154),
("session","arrivals",160,14967098098729473558,64),
("session","exits",30,18356301643624946811,12),
("session","local",165,15920587035329589589,75),
("session","narrow",24,17789481512097690734,1),
("session","windows",1607,4597821967687093335,631),
("nearby","neighbourhood",476,4201206817396252855,2),
];
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(1099511628211)
    })
}

fn sample(name: &str, r: Row<'_>) -> bool {
    let seed = || r.u("seed");
    match name {
        "warm" | "free" | "still" => seed() < 16,
        "held" | "lost" | "restart" | "causes" | "twins" | "lives" | "boundary" => seed() < 32,
        "turns" => seed() < 96 && r.u("k").is_multiple_of(8),
        "reserved" => matches!(r.u("design"), 915 | 80) && seed() < 49154,
        "separation" | "motion" => seed() == 69,
        "release" => seed() == 69 && r.u("rate") <= 128,
        "unheard" | "distance" => r.u("n") == 128,
        "narrow" => r.u("design") == 80 && r.u("rate") == 64,
        "neighbourhood" => {
            seed() == 65536 && matches!(r.u("divisor"), 1 | 256) && r.u("rate") == 128
        }
        "arrivals" | "windows" | "exits" | "local" => r.s("case") == "triple",
        _ => panic!("{name}"),
    }
}
fn compare(name: &str, raw: &str, other: &str, small: bool) {
    let mut records = other.lines();
    assert_eq!(raw.lines().next(), records.next(), "{name} header");
    scan(raw, |r| {
        if small && !sample(name, r) {
            return;
        }
        let mut test = records.next().unwrap().split(',');
        for (&key, &x) in r.names.iter().zip(r.data) {
            let y = test.next().unwrap();
            if x == y {
                continue;
            }
            assert!(
                x.contains(['.', 'e']) && x.parse::<f64>().is_ok(),
                "{name} {key} {x} != {y}"
            );
            let a = r.f(key);
            let b = y.parse::<f64>().unwrap();
            let tol = match (name, key) {
                ("boundary", _) => 5e-8 * (1. + a.abs()),
                (
                    _,
                    "min1" | "min2" | "max1" | "max2" | "f1" | "f2" | "fa" | "fb" | "force_a"
                    | "force_b" | "margin" | "margin_a" | "margin_b" | "floor" | "gap_min",
                ) => {
                    assert_eq!(a.partial_cmp(&0.), b.partial_cmp(&0.));
                    5e-9 * (1. + a.abs())
                }
                _ => 5e-9 * (1. + a.abs()),
            };
            assert!(
                b.is_finite() && (a - b).abs() <= tol,
                "{name} {key} {a:e} vs {b:e}"
            );
        }
        assert_eq!(test.next(), None);
    });
    assert_eq!(records.next(), None);
}
fn verify(args: &[String]) {
    assert!(
        args.is_empty() || args.len() == 2 && matches!(args[0].as_str(), "--full" | "--sample"),
        "usage: check [--sample|--full DIRECTORY]"
    );
    let mut total = 0;
    let mut other_total = 0;
    for &(group, table, n, h, sample_size) in TABLES {
        let raw = read(ROOT, table);
        assert_eq!(raw.lines().count(), n + 1);
        assert_eq!(fingerprint(raw.as_bytes()), h, "{table} changed");
        total += n;
        if let [flag, dir] = args {
            let other = read(Path::new(dir).join(group).to_str().unwrap(), table);
            let small = flag == "--sample";
            let m = if small { sample_size } else { n };
            assert_eq!(other.lines().count(), m + 1, "{table}");
            compare(table, &raw, &other, small);
            other_total += m;
        }
    }
    println!(
        "Purl · {total} rows across {} tables, {other_total} regenerated rows compared",
        TABLES.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_unloaded_chord_exerts_zero_force_with_either_sign_bit() {
        compare(
            "free",
            "max1\n-0.0000000000\n",
            "max1\n0.0000000000\n",
            false,
        );
    }
    #[test]
    #[should_panic]
    fn extra_row() {
        compare("warm", "a\n1\n", "a\n1\n2\n", false);
    }
    #[test]
    #[should_panic]
    fn wrong_date() {
        compare("held", "first\n1\n", "first\n1.0\n", false);
    }
    #[test]
    #[should_panic]
    fn flipped_weak_reaction() {
        compare("warm", "f1\n-1.0e-10\n", "f1\n1.0e-10\n", false);
    }
    #[test]
    #[should_panic]
    fn changed_status() {
        compare("warm", "result\nrepeat\n", "result\nopposite\n", false);
    }
    #[test]
    #[should_panic]
    fn missing_last_field() {
        compare("warm", "x,y\n1.0,2.0\n", "x,y\n1.0\n", false);
    }
}
#[path = "purl/audit.rs"]
mod audit;
fn main() {
    verify(&std::env::args().skip(1).collect::<Vec<_>>());
    audit::check();
    rk::boundaries();
    rk::operations();
    rk::reaction();
}
