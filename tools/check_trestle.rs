#![forbid(unsafe_code)]
//! Independent archive reader. No Trestle imports or network access.
use std::{collections::BTreeMap, fs, ops::Index, path::Path, rc::Rc};
#[path = "trestle/motion.rs"]
mod motion;
#[path = "trestle/range.rs"]
mod range;
#[path = "trestle/reaction.rs"]
mod reaction;
#[path = "trestle/scale.rs"]
mod scale;
const ROOT: &str = "docs/trestle";
const MARK: f64 = 1e-5;
const Q: [usize; 7] = [2, 4, 8, 16, 32, 64, 128];
// File, records, FNV-1a, regeneration directory, sample records, sample FNV-1a.
// Hashes detect drift. The physics checks below stand independently.
#[rustfmt::skip]
const TABLES: &[(&str, usize, u64, usize, usize, u64)] = &[
    ("screen",4032,0x503a6a0c687fb499,0,12,0x39d1f766a61e591),
    ("shortlist",1995,0x800d57eed40ec466,0,9,0xb9ba4bff54263f11),
    ("fork",134,0x465b2c35546f3eea,1,26,0xc4f29ec55e8169d8),
    ("previous",705,0x58c3c6aef4e5b2c,1,135,0x69f401fdc534badd),
    ("scale",6148,0xb51abe142183fe1b,1,6148,0xb51abe142183fe1b),
    ("twins",126,0xc13a40f5f022736a,1,18,0x6777d288e86c2a33),
    ("boost",21,0x28735a30c4e75b51,2,3,0xc17ec3b37fb2a61),
    ("costs",147,0x1725ab212138789a,2,21,0x5e4937eda7ac5e1d),
    ("future",994,0xdea70f0b290c5538,2,72,0xc72b664678aa5321),
    ("prefix",134,0x9ec28d9098d9a3da,2,50,0x637493147aeff0ac),
    ("release",7,0xa535b6f8f4ec7161,2,1,0xb3174e250027d7ba),
    ("retreat",49,0x6497e679e96e9af3,2,49,0x6497e679e96e9af3),
    ("runs",147,0x9476e21aff7188e,2,21,0x540da3a9c57ced2),
    ("traces",11131,0x80d8b88cf384d866,2,11131,0x80d8b88cf384d866),
    ("bounds",175,0x1cace8d8852b2a39,3,10,0xdaa7b2bb8dfd7472),
    ("friction",369,0x396c8847a80a307e,3,81,0xef897e6067da621b),
    ("loop",4845,0x46ada728ef00b042,3,4845,0x46ada728ef00b042),
    ("roads",1328,0xd972e47e406ffe98,3,24,0xf74f67c01b65510d),
    ("round",70,0x3a9df83d6dc3f35c,3,10,0x182524b2cbb680f0),
    ("survey",708,0xbba2ab8e887aa12,3,78,0x5cf6926ce2d16779),
    ("common",76,0xaa9320da1986b165,4,13,0xb665940f40df20ee),
    ("pairs",720,0xb4bf1aa54a3990f,4,120,0x5937b62cdf65c1ae),
    ("hidden",8506,0x361ae5902b6dbc2,4,8506,0x361ae5902b6dbc2),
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
    fn s(&self, k: &str) -> &str {
        &self[k]
    }
    fn i(&self, k: &str) -> i8 {
        self[k].parse().unwrap()
    }
    fn near(&self, k: &str, v: f64) {
        close(self.f(k), v, 2e-16)
    }
    fn is(&self, k: &str, v: &str) -> bool {
        self.s(k) == v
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

        Row {
            names: Rc::clone(&names),
            data,
        }
    })
    .collect()
}
fn table(name: &str) -> Vec<Row> {
    let raw = fs::read_to_string(format!("{ROOT}/{name}.csv")).unwrap();
    let (_, n, hash, ..) = TABLES.iter().find(|v| v.0 == name).unwrap();
    assert_eq!(fingerprint(&raw), *hash, "changed {name}.csv");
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

fn fingerprint(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325, |a, b| {
        (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}
fn sign(x: f64) -> i8 {
    if x >= MARK {
        1
    } else if x <= -MARK {
        -1
    } else {
        0
    }
}
fn one(rows: &[Row], predicate: impl Fn(&Row) -> bool) -> &Row {
    let mut found = rows.iter().filter(|r| predicate(r));
    let row = found.next().expect("missing case");
    assert!(found.next().is_none(), "duplicate case");
    row
}
fn case<'a>(rows: &'a [Row], q: usize, n: &str) -> &'a Row {
    one(rows, |r| r.u("q") == q && r.is("case", n))
}
// The live optical strike has two observed last-bit variants. Accept
// just the separately repeated sample bytes. Also require identical
// labels and events, and a numerical and sign check on every change.
fn variant(f: &str, made: &str, raw: &str) {
    let hash = match f {
        "common" => 0x47aa23e7d0f374ac,
        "pairs" => 0x5ffb2ef85ee46e6a,
        "hidden" => 0xa51faedca3969bfe,
        _ => panic!("unexpected sample {f}"),
    };
    assert_eq!(fingerprint(made), hash, "{f}");
    assert_eq!(made.lines().next(), raw.lines().next());
    let material = parse(made);
    let other = parse(raw);
    let reference = other.iter().filter(|r| match f {
        "common" => r.u("q") == 4,
        "pairs" => r.f("mass") == 0.03125,
        _ => true,
    });
    assert_eq!(reference.clone().count(), material.len());
    let mut count = 0;
    let mut delta = 0_f64;
    for (a, b) in material.iter().zip(reference) {
        if a.data == b.data {
            continue;
        }
        assert!(a.is("past", "live") && b.is("past", "live"));
        count += 1;
        for key in a.names.keys() {
            if a.s(key) == b.s(key) {
                continue;
            }
            assert!(matches!(
                key.as_str(),
                "speed"
                    | "x64"
                    | "x"
                    | "y"
                    | "p"
                    | "gap"
                    | "incident"
                    | "low"
                    | "high"
                    | "gap_max"
                    | "rate_max"
                    | "slack"
                    | "dry"
                    | "slip"
                    | "numerical"
                    | "dE"
                    | "dP"
            ));
            let (x, y) = (a.f(key), b.f(key));
            delta = delta.max((x - y).abs());
            assert_eq!(sign(x), sign(y));
            close(x, y, 1e-15);
        }
    }
    println!("{f} · pinned live variant · {count} differing rows · max absolute shift {delta:e}")
}
fn regeneration(dirs: &[String], small: bool) {
    let mut n = 0;
    for &(f, _, _, which, count, hash) in TABLES {
        let name = format!("{f}.csv");
        let made = fs::read_to_string(Path::new(&dirs[which]).join(&name)).unwrap();
        let raw = fs::read_to_string(Path::new(ROOT).join(&name)).unwrap();
        n += made.lines().count() - 1;
        if !small {
            assert!(made == raw, "{name} differs");
            continue;
        }
        assert_eq!(made.lines().count(), count + 1, "{f}");
        if fingerprint(&made) != hash {
            variant(f, &made, &raw);
            continue;
        }
        let mut source = raw.lines();
        let mut sample = made.lines();
        assert_eq!(source.next(), sample.next());
        for x in sample {
            assert!(source.any(|s| s == x), "no matching row {f}")
        }
    }
    println!("Regenerated {n} rows across {} tables", TABLES.len())
}
fn main() {
    for &(f, ..) in TABLES {
        table(f);
    }
    scale::check();
    scale::common();
    reaction::check();
    motion::check();
    range::check();
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (),
        [flag, rest @ ..] if rest.len() == 5 && matches!(flag.as_str(), "--sample" | "--full") => {
            regeneration(rest, flag == "--sample")
        }
        _ => panic!("check_trestle [--sample|--full SIEVE REFERENCES MOTION EDGES COMMON]"),
    }
    println!(
        "Trestle · {} tables · {} records",
        TABLES.len(),
        TABLES.iter().map(|t| t.1).sum::<usize>()
    )
}
