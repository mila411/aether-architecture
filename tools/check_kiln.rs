#![forbid(unsafe_code)]
//! Independent archive checks. This program imports no simulation crate.
use std::{collections::BTreeMap, fs, ops::Index, path::Path, rc::Rc};
#[path = "kiln/audit.rs"]
mod audit;
#[path = "kiln/replay.rs"]
mod replay;
const ROOT: &str = "docs/kiln";
const WORK: f64 = 7.212178426156771 * 7.212178426156771 * 0.5;
const DOSE: f64 = WORK / 8.;
const CAP: f64 = 465. / 64.;
const BUDGET: f64 = 2e-9;

#[track_caller]
fn near(x: f64, y: f64) {
    close(x, y, 2e-10)
}

// File, records, FNV-1a, regeneration directory, sample records, sample FNV-1a.
// Hashes detect drift. The physics checks below stand independently.
#[rustfmt::skip]
const TABLES: &[(&str, usize, u64, usize, usize, u64)] = &[
("age",464,18133076231987657248,0,24,1417990128039580492),
    ("reads",560,5382228556847985508,0,40,5885823137304903280),
    ("books",560,5019565663401633792,0,40,5785826484613195156),
    ("gate",174,13358532947799143282,1,8,8767700719149104427),
    ("edits",120,4930521628412242102,2,24,11491802536337726565),
    ("prior",70,8607180341969063294,2,14,2219439299649583052),
    ("flux",324,4860327120196119679,3,78,11720393250800178723),
    ("packet",240,1663304947539165491,3,48,9384027941183569184),
    ("delay",224,12954586065824838187,3,24,14611270818537765393),
    ("trace",2760,17441949604647491820,4,765,8411345927330464495),
    ("profiles",11136,10117387186156120841,4,1392,1552263658216732955),
    ("front",39,4565780221125442076,5,5,16845586030856915518),
    ("input",120,10284251178010381086,6,24,13372748020070888497),
    ("swap",50,174686408231344400,6,10,8484108243941686490),
    ("balance",54,7422541462280486542,7,12,2084801362852178396),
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
#[track_caller]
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
    audit::check();
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
     []=>(),
     [flag] if flag=="--exception"=>replay::exception(),
     [flag,rest @ ..]if rest.len()==8&&matches!(flag.as_str(),"--sample"|"--full")=>regeneration(rest,flag=="--sample"),
     _=>panic!("check_kiln [--exception] or check_kiln [--sample|--full BENCH GATE MEMORY TRACE PATHS FRONT INPUT BALANCE]")
  }
    println!(
        "Kiln · {} tables · {} records",
        TABLES.len(),
        TABLES.iter().map(|t| t.1).sum::<usize>()
    )
}
