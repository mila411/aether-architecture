#![forbid(unsafe_code)]
//! Independent archive reader. No Lamella imports or network access.
use std::{collections::BTreeMap, fs, ops::Index, path::Path, rc::Rc};
#[path = "lamella/contrasts.rs"]
mod contrasts;
#[path = "lamella/outcomes.rs"]
mod outcomes;
#[path = "lamella/passage.rs"]
mod passage;
const ROOT: &str = "docs/lamella";
const MARK: f64 = 1e-5;
const Q: [usize; 7] = [2, 4, 8, 16, 32, 64, 128];
// File, records, FNV-1a, regeneration directory, sample records, sample FNV-1a.
// Hashes detect drift. The physics checks below stand independently.
#[rustfmt::skip]
const TABLES: &[(&str, usize, u64, usize, usize, u64)] = &[
    ("face",1920,0xb24efc43102f8fd7,0,5,0x337ed58075c3af97),
    ("bond",1920,0xdf7162fa85fea6ac,0,5,0x4f46a028a5492896),
    ("strength",1728,0x4206dc881694b426,1,5,0x527e85d4f8618d9b),
    ("shoes",1728,0xd0b9a219316e56ae,1,5,0xf92f79683b35ff9f),
    ("window",483,0x75d58ad03c6abc54,2,15,0xf7bb1377cc6a664b),
    ("firm",238,0xf8e3b49cc1f436d8,3,12,0x711dac5a9169b7ce),
    ("soft",1920,0x31f895f5fd58a679,3,7,0xeb6de488287d9521),
    ("trials",686,0x7673949e01e5c8d2,4,15,0x5182accb3b2a80a1),
    ("events",686,0x9f14f07bea87822e,4,15,0x3d87e890e26b8f35),
    ("costs",1372,0x2253368b689b7cff,4,30,0xcc4f42a86fe723f8),
    ("after",54,0x8d14ed69f3ff65b,5,5,0xcf550e676f8fab81),
    ("changes",54,0xad06ee1a93751039,5,5,0x52c9a6df09e9f986),
    ("bounds",108,0x43be19ec617d69df,5,10,0xc5dd40ba584bcc0c),
    ("shear",356,0xbf008245e5995dfa,6,11,0xb10274f6ab10681b),
    ("transition",356,0x960907c8f8d99297,6,11,0xa9d34be67d73bc2),
    ("energy",712,0xc30388d23b08458f,6,22,0x65541146fd9556ef),
    ("mirror",140,0xc4aeb1340740eff6,7,4,0xc591fe8fe7885b80),
    ("live",2381,0xc9d90b75dfab217d,8,1082,0x3eb11569f755b9aa),
    ("fixed",2381,0x4c67b189e306fc68,8,1082,0x6b4c787824a419b8),
    ("series",3525,0x73adaeec01b01987,8,1410,0x438a646af5fcf208),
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
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (),
        [flag, rest @ ..] if rest.len() == 9 && matches!(flag.as_str(), "--sample" | "--full") => {
            regeneration(rest, flag == "--sample")
        }
        _ => panic!("check_lamella [--sample|--full ATLAS YIELD WINDOW SKIN TRIALS AFTER SHEAR MIRROR PASSAGE]"),
    }
    println!(
        "Lamella · {} tables · {} records",
        TABLES.len(),
        TABLES.iter().map(|t| t.1).sum::<usize>()
    )
}
