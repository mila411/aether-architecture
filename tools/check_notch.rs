#![forbid(unsafe_code)]
//! No imports from the experiments. Run at the repository root.
use std::{fs, path::Path};
#[path = "notch/bench.rs"]
mod bench;
#[path = "cradle/physical.rs"]
#[allow(dead_code)]
mod physical;
#[path = "notch/prepare.rs"]
mod prepare;
#[path = "notch/replay.rs"]
mod replay;
const ROOT: &str = "docs/notch";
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
const TABLES:&[(&str,&str,usize,u64,usize)] = &[
    ("atlas","atlas",5440,14750838244865950766,20),
    ("bath","balance",17,7475979427507789733,17),
    ("bath","bath",2048,4661657405278304626,4),
    ("bath","paired",3072,16190104996360274876,24),
    ("fit","fit",192,6996269276689423943,3),
    ("echo","twins",512,3648157318536758389,4),
    ("paths","resolution",453,549608613517754669,18),
    ("paths","fork",9,9988078244796834594,4),
    ("paths","passage",15507,4278840497165704798,7749),
    ("paths","aging",736,4394557321302211566,6),
    ("pair","distance",633,5589190865838996034,633),
    ("pair","windows",56,7806942855850111258,56),
    ("pair","states",236,16275612027855582242,236),
    ("pair","witness",518,7291751758884639463,70),
    ("loads","loads",3590,13359984600053584298,27),
    ("ceiling","ceiling",1426,5640961161150417149,14),
    ("relay","after",1081,8628332390727746617,6),
    ("relay","relay",1550,13214364645330758237,1550),
];

fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(1099511628211)
    })
}
fn normalized(raw: &str) -> u64 {
    use std::fmt::Write;
    let mut s = String::new();
    for word in raw.lines().flat_map(|v| v.split(',')) {
        if let Ok(mut n) = word.parse::<f64>() {
            assert!(n.is_finite());
            if word.contains(['.', 'e']) {
                if n.abs() < 5e-10 {
                    n = 0.;
                }
                write!(s, "{n:.8},").unwrap();
                continue;
            }
        }
        s.push_str(word);
        s.push(',');
    }
    fingerprint(s.as_bytes())
}
fn sample(table: &str, raw: &str) -> String {
    let mut out = raw.lines().next().unwrap().to_owned() + "\n";
    scan(raw, |r| {
        let common = || matches!(r.s("scene"), "edge" | "dust" | "past" | "cold" | "lit");
        let standard = || r.u("rate") == 32 && !r.yes("probe") && !r.yes("inside");
        let keep = match table {
            "atlas" => r.f("lever") == 0.5 && r.f("omega") == 1. && r.i("phase") <= 2,
            "bath" | "paired" => r.u("seed") < 4,
            "twins" => r.u("seed") == 16384,
            "fork" | "passage" => common(),
            "aging" => matches!(r.u("seed"), 0 | 1206 | 1978) && r.u("time") <= 256,
            "resolution" => common() && standard() && r.s("ends") == "Turned",
            "witness" => {
                r.u("tick") % 64 == 0 || matches!(r.u("tick"), 370 | 1049 | 1226 | 1322 | 2116)
            }
            "loads" => r.yes("cold") || r.u("seed") < 8195,
            "ceiling" => match r.s("case") {
                "focus" | "free" => matches!(r.u("seed"), 0 | 8 | 16 | 24),
                _ => matches!(r.u("seed"), 0 | 1206 | 1978),
            },
            "after" => standard() && matches!(r.u("seed"), 8230 | 8487 | 8635),
            _ => true,
        };
        if keep {
            out.push_str(&r.data.join(","));
            out.push('\n');
        }
    });
    out
}
fn compare(name: &str, raw: &str, actual: &str) {
    assert_eq!(raw.lines().next(), actual.lines().next(), "{name}");
    assert_eq!(raw.lines().count(), actual.lines().count(), "{name}");
    let names: Vec<_> = raw.lines().next().unwrap().split(',').collect();
    for (i, (a, b)) in raw.lines().zip(actual.lines()).enumerate() {
        if a == b {
            continue;
        }
        let row: Vec<_> = a.split(',').collect();
        let new: Vec<_> = b.split(',').collect();
        assert_eq!(new.len(), names.len());
        for (j, (&x, &y)) in row.iter().zip(&new).enumerate() {
            if x == y {
                continue;
            }
            let col = names[j];
            let msg = || format!("{name} line {} {col} {x} vs {y}", i + 1);
            if name == "windows" && row[2] == "0" && row[1] != "whole" && j >= 3 {
                // The first changed floating-point bit depends on libm.
                // Positive-resolution channels still require exact dates.
                let date = |v: &str| v.parse::<i64>().unwrap();
                assert!(
                    date(new[3]) == date(new[4]) + 1 && (date(x) - date(y)).abs() <= 8,
                    "{}",
                    msg()
                );
                continue;
            }
            assert!(x.contains(['.', 'e']), "{}", msg());
            let u = x.parse::<f64>().unwrap();
            let v = y.parse::<f64>().unwrap();
            let limit = match col {
                "lever" | "omega" | "ridge" | "epsilon" | "nu" | "ratio" => 0.,
                "error" | "delta" => 2e-9,
                _ => 2e-10 * (1. + u.abs()),
            };
            assert!(
                u.is_finite() && v.is_finite() && (u - v).abs() <= limit,
                "{}",
                msg()
            );
        }
    }
}
fn verify(args: &[String]) {
    assert!(
        args.is_empty() || args.len() == 2 && matches!(args[0].as_str(), "--full" | "--sample"),
        "usage: check [--sample|--full DIRECTORY]"
    );
    let mut total = 0;
    let mut checked = 0;
    for &(group, name, n, hash, small) in TABLES {
        let raw = read(ROOT, name);
        assert_eq!(raw.lines().count(), n + 1);
        assert_eq!(fingerprint(raw.as_bytes()), hash, "{name} changed");
        total += n;
        if let [flag, base] = args {
            let path = Path::new(base).join(group);
            let other = read(path.to_str().unwrap(), name);
            let count = if flag == "--sample" { small } else { n };
            assert_eq!(other.lines().count(), 1 + count, "{name}");
            checked += count;
            if flag == "--full" {
                compare(name, &raw, &other);
            } else if matches!(name, "balance" | "fit") {
                assert_eq!(other.lines().next(), raw.lines().next());
                let expected = if name == "balance" {
                    8319806102857907162
                } else {
                    10534421433394000679
                };
                assert_eq!(normalized(&other), expected, "reduced {name}");
            } else {
                compare(name, &sample(name, &raw), &other);
            }
        }
    }
    println!("Notch · {total} rows across {} tables", TABLES.len());
    if checked > 0 {
        println!("{checked} regenerated rows checked");
    }
}

#[path = "notch/audit.rs"]
mod audit;
fn main() {
    verify(&std::env::args().skip(1).collect::<Vec<_>>());
    audit::check();
    replay::pairs();
    replay::tracks();
    replay::outputs();
    println!("Matched equilibrium, ceilings, thermal signs, fit and held-out results");
    println!("Replayed 30 load histories and three pairs of output paths in physical coordinates");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_positions_and_local_speeds() {
        replay::pairs();
    }
    #[test]
    fn physical_forces() {
        replay::tracks();
        replay::outputs();
    }
    #[test]
    fn populations() {
        audit::check();
    }
    #[test]
    #[should_panic]
    fn changed_event_date() {
        compare("probe", "tick,f\n11,0.5\n", "tick,f\n12,0.5\n");
    }
    #[test]
    #[should_panic]
    fn changed_population() {
        compare("probe", "group,value\nx,1.5\n", "group,value\nx,1.6\n");
    }
}
