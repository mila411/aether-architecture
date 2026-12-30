#![forbid(unsafe_code)]
//! Independent archive reader. No Stylus imports or network access.
use std::{collections::BTreeMap, fs, ops::Index, path::Path, rc::Rc};
#[path = "stylus/evidence.rs"]
mod evidence;
#[path = "stylus/medium.rs"]
mod medium;
#[path = "stylus/motion.rs"]
mod motion;
const ROOT: &str = "docs/stylus";
const MARK: f64 = 1e-5;
const Q: [usize; 7] = [2, 4, 8, 16, 32, 64, 128];
// File, records, FNV-1a, regeneration directory, sample records, sample FNV-1a.
// Hashes detect drift. The physics checks below stand independently.
#[rustfmt::skip]
const TABLES: &[(&str, usize, u64, usize, usize, u64)] = &[
    ("fall",5832,0x8c9ccee3c9259040,0,19,0xb858c22437a621f6),
    ("strong",5832,0x6160c344ac815de9,0,19,0xf1862cba574c03a5),
    ("comparison",504,0x5590ccac76bb541b,1,72,0x2cca58d583e10fef),
    ("direction",455,0x367d8179980ae889,1,65,0xc9c06628cdf4c77c),
    ("fixtures",72,0xab8b384d29ed47f,1,72,0xab8b384d29ed47f),
    ("readings",5314,0x10b2ee577dd86ea,1,5314,0x10b2ee577dd86ea),
    ("twins",1008,0x31581b3296e75db3,1,144,0xcf38daa6474fb154),
    ("work",35,0xef0ee3f6fce4f70e,1,5,0x1f50d20a441cfb95),
    ("level",3584,0x3b39cd8a08c547dd,2,1,0xd2b7a576fa0b9aaf),
    ("round",3584,0x871a15d6ca26c558,2,1,0x8304f7268663c325),
    ("lengths",384,0xe7fc50c5ee8ade64,3,2,0x814b3a9c85405585),
    ("mounting",1309,0xa37dac6b2511ac88,3,1,0x31fc690ef65c4f5c),
    ("strand",2048,0x48687bff8e709669,3,2048,0x48687bff8e709669),
    ("transmission",154,0xa80286a0766cacf2,3,6,0xa038f9aadf38cabb),
    ("exchange",7168,0x5b582cf280006baa,4,4,0xfe53230c350a8106),
    ("flights",13080,0x2f3a8c2b385073e0,5,9810,0xdcd90e0ba21969f7),
    ("sources",2988,0xec8ffbe6a2ff87c4,5,18,0xd81e6c1c0ae0799e),
    ("support",390,0x9d7f21533937129a,5,18,0x9dd4a034238091b0),
    ("pairing",1092,0xbe1a523ed67146c9,6,1092,0xbe1a523ed67146c9),
    ("ring",235,0x580a8b4ba53b46e9,6,2,0xdfb42de67d0e3d85),
    ("seats",705,0x7a084b1728e255eb,6,6,0x484e2b05a9f79c1d),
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
    motion::check();
    evidence::check();
    medium::check();
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (),
        [flag, rest @ ..] if rest.len() == 7 && matches!(flag.as_str(), "--sample" | "--full") => {
            regeneration(rest, flag == "--sample")
        }
        _ => panic!("check_stylus [--sample|--full SURVEY TWINS WAVES RELAY EXCHANGE LIGHT RING]"),
    }
    println!(
        "Stylus · {} tables · {} records",
        TABLES.len(),
        TABLES.iter().map(|t| t.1).sum::<usize>()
    )
}
