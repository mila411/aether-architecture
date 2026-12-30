#![forbid(unsafe_code)]
//! Independent archive checks. This program imports no simulation crate.
use std::{collections::BTreeMap, fs, ops::Index, path::Path, rc::Rc};
#[path = "skein/budget.rs"]
mod budget;
#[path = "skein/margin.rs"]
mod margin;
#[path = "skein/reading.rs"]
mod reading;
#[path = "skein/replay.rs"]
mod replay;
const ROOT: &str = "docs/skein";
const KICK: f64 = 7.212178426156771;
// File, records, FNV-1a, regeneration directory, sample records, sample FNV-1a.
// Hashes detect drift. The physics checks below stand independently.
#[rustfmt::skip]
const TABLES: &[(&str, usize, u64, usize, usize, u64)] = &[
    ("fall",1135,17168488502891863808,0,12,11355690807486541763),
    ("fall_trace",6156,5980718682547547525,0,1026,9404765684092600620),
    ("profiles",8448,12687038443689013395,0,768,8704516180068924675),
    ("touch",19360,15683003990634232806,1,26,11114593655759641161),
    ("reach",1272,1673303546979031740,2,304,10088134344541925292),
    ("reach_trace",10240,12746984177684776327,2,2048,5252901999812184525),
    ("joint",1088,16706214050889125090,3,80,2849153732000811050),
    ("ripple",14848,15392099267941021301,4,512,12634341232636117295),
    ("shape",63,3047876359227818392,4,7,710230610616672540),
    ("tune",900,1888060899015595793,5,100,9408612265134900323),
    ("hands",1152,4208061719978506739,6,384,11039776452629951209),
    ("packet",576,9798858648889882587,6,192,16602094446628511090),
    ("sight",108,8962191666579470782,6,9,10721617710186308135),
    ("stock",450,8031485143817670118,7,150,14330044395883088567),
    ("press",848,5461207318665794856,8,216,1274471057931214799),
    ("answer",16384,2994867376725705147,9,992,18211887064763435547),
    ("carpet",21024,6439017562441436324,9,10512,670580062197711804),
    ("release",16384,11585068138245071697,9,752,6859938150956103840),
    ("hold",57,2535881284308177771,10,7,2829691379269595309),
    ("again",168,17154359874238659292,11,28,11565365560699552864),
    ("margin",288,9852895624047889799,12,20,810233430263195111),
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
    assert!(v.iter().all(|r| r.data.iter().all(|v| !v.is_empty())));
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
        assert_eq!(
            fingerprint(&raw),
            TABLES.iter().find(|v| v.0 == f).unwrap().2
        );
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
    for &(name, ..) in TABLES {
        table(name);
    }
    replay::check();
    budget::check();
    reading::check();
    margin::check();
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
     []=>(),
     [flag,rest @ ..]if rest.len()==13&&matches!(flag.as_str(),"--sample"|"--full")=>regeneration(rest,flag=="--sample"),
     _=>panic!("check_skein [--sample|--full FALL TOUCH REACH JOINT SHAPE TUNE SIGHT STOCK PRESS WAVES HOLD AGAIN MARGIN]")
  }
    println!(
        "Skein · {} tables · {} records",
        TABLES.len(),
        TABLES.iter().map(|t| t.1).sum::<usize>()
    )
}
