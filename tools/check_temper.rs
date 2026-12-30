#![forbid(unsafe_code)]
//! Independent archive reader. No Temper imports or network access.
use std::{collections::BTreeMap, fs, ops::Index, path::Path, rc::Rc};
#[path = "temper/balance.rs"]
mod balance;
#[path = "temper/contrasts.rs"]
mod contrasts;
#[path = "temper/outcomes.rs"]
mod outcomes;
#[path = "temper/passage.rs"]
mod passage;
const ROOT: &str = "docs/temper";
const KICK: f64 = 7.212178426156771;
const Q: [usize; 7] = [2, 4, 8, 16, 32, 64, 128];
// File, records, FNV-1a, regeneration directory, sample records, sample FNV-1a.
// Hashes detect drift. The physics checks below stand independently.
#[rustfmt::skip]
const TABLES: &[(&str, usize, u64, usize, usize, u64)] = &[
    ("screen",4800,0x6e666fab6418816f,0,35,0xf96d450fa039da2d),
    ("soften",4800,0xbf987c942e694b07,0,36,0x78bd10a5074bc9f0),
    ("centre",6400,0x4dd40fe32286cf1b,1,30,0xfea418f366e8c104),
    ("source",6400,0x1f57a43c0edb375e,1,31,0x7854323269cfb1ef),
    ("light",3024,0xf8854d521ddb8327,2,16,0x4ff5ac87a80bb256),
    ("slow",3024,0x92390c9df90abaef,2,16,0x520ba54e11617043),
    ("reserve",2172,0xcd2760162c945c41,3,132,0xa7be28d74abf73aa),
    ("origins",28,0x9e43d5d905afe677,4,8,0xd4249ff0215d1afe),
    ("paths",770,0xc3c9fb14db402f9c,4,770,0xc3c9fb14db402f9c),
    ("warmth",420,0xedc97ec322f4fc80,4,60,0x3a3544b31cc45a03),
    ("lamella",160,0x4097a0bdc7a28d49,5,8,0x0d3d85fadef37c24),
    ("cuts",1161,0xe1bf0505fc9aae42,6,51,0xbb5355ce3b81ad64),
    ("focus",196,0x8b6ad8e570e9994b,6,28,0x5e24da768357e481),
    ("mirror",98,0x1ff3346b0db578c4,6,14,0xa9f1cf9058770a0c),
    ("events",266,0x200bdb22faea2238,7,266,0x200bdb22faea2238),
    ("frames",15439,0x6ec446b0e779f990,7,15439,0x6ec446b0e779f990),
    ("held",6147,0x0d17fd1b696a783c,7,771,0x5d68119aa5eee921),
    ("live",6147,0x75dc54d106a8d196,7,771,0xdac2fba8866a1173),
    ("complete",7170,0x9ef1419432b10e7f,8,898,0x1b62aebe1f47111d),
    ("neighbours",2160,0x0089565beb170243,8,23,0xfbb617c690fead37),
    ("release",6317,0x3cf69efd35d7f41c,8,6317,0x3cf69efd35d7f41c),
    ("unwind",140,0xa8eee292ed5490ef,8,20,0xb07d2def57661014),
    ("balance",2916,0x952927fb43266024,9,108,0x40feff12bc19669e),
    ("scale",567,0x635d9a17a75c7711,9,81,0xe5afa73d5265fb12),
    ("beyond",24,0x61106e838e0a48a2,10,4,0x48ee9c81f630a516),
    ("horizon",21,0xc2a42961dc0d0120,10,6,0x360ca126b5b4bb7a),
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
    fn i(&self, k: &str) -> i64 {
        self[k].parse().unwrap()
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
    assert!(
        v.windows(2).all(|w| w[0].u("id") < w[1].u("id")),
        "order in {name}"
    );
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
fn one(rows: &[Row], predicate: impl Fn(&Row) -> bool) -> &Row {
    let mut found = rows.iter().filter(|r| predicate(r));
    let row = found.next().expect("missing case");
    assert!(found.next().is_none(), "duplicate case");
    row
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
        assert_eq!(fingerprint(&made), hash, "{name} sample changed");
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
    outcomes::check();
    contrasts::check();
    passage::check();
    balance::check();
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (),
        [flag, rest @ ..] if rest.len() == 11 && matches!(flag.as_str(), "--sample" | "--full") => {
            regeneration(rest, flag == "--sample")
        }
        _ => panic!("check_temper [--sample|--full SCREEN PULSE QUIET RESERVE WARMTH LAMELLA FOCUS RECORD UNWIND BALANCE DISTANCE]"),
    }
    println!(
        "Temper · {} tables · {} records",
        TABLES.len(),
        TABLES.iter().map(|t| t.1).sum::<usize>()
    )
}
