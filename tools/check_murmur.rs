#![forbid(unsafe_code)]
//! Run from the repository root, with no imports from the experiment.
//! The fingerprint covers the archive. Regeneration allows last-digit drift.
use std::{fs, path::Path};
#[path = "murmur/audit.rs"]
mod audit;
#[path = "murmur/probability.rs"]
mod probability;
#[path = "murmur/replay.rs"]
mod replay;

const ROOT: &str = "docs/murmur";
#[rustfmt::skip]
const TABLES:&[(&str,&str,usize,u64,usize,u64)] = &[
    ("paths","course",14872,6064729139188195319,13334,13166241910439630283),
    ("paths","history",105,17773406918248751399,30,15746358005268889769),
    ("gate","flight",7051,8995960357081782224,6538,4076704520878910281),
    ("gate","output",353,8551210929264283447,70,11230594484262956642),
    ("gate","phases",1024,8326990200973055637,10,10134563794170462420),
    ("limit","ceiling",192,16559806925743654965,24,9646118976156474920),
    ("limit","spectrum",1032,16670639904938082996,1032,16254334456566701955),
    ("shell","bounds",384,14927814755766083938,64,4636486700559416628),
    ("shell","chances",843,3917051554865774854,843,12082216006279719100),
    ("shell","episodes",7625,11102617324429401994,2135,12508402536637901791),
    ("shell","matches",1536,523288167422246046,12,18391087029793880552),
    ("shell","survey",48,4301978625732848291,48,789941521767628353),
    ("catches","copies",1206,11961649203325893220,804,8422791480399536775),
    ("catches","screen",3,17487715596295456219,3,15246764596080678643),
    ("catches","strokes",772,6402624690029388993,12,12370550112604766201),
    ("lift","bins",63,17208485698677137328,36,11949313932751005909),
    ("lift","lift",35,5280466209455714515,20,16890844716958108941),
    ("reset","cost",54,5169419409444951645,1,6862260555032670837),
    ("reset","reset",1172,10860339151483824512,16,728862386657639292),
    ("focus","focus",2570,15044492895707582341,1028,12125706722675113399),
    ("focus","sites",9990,16075445328401957217,3996,392862345644434500),
    ("double","double",1409,16580769589143141402,1409,9844619129451695612),
    ("double","initial",232,14463588351964551034,232,6460353697514190118),
    ("double","precision",14,3874447761323885997,5,2900639156714154808),
    ("double","sequence",144,1960383991581760248,22,5519968764515391544),
];

fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |a, &b| {
        (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}
/// Exponents and fixed decimals may differ across floating point
/// libraries. Leave counts, words and all integral dates exact.
fn rounded(raw: &str) -> u64 {
    let mut reduced = String::new();
    for line in raw.lines() {
        for s in line.split(',') {
            if let Ok(v) = s.parse::<f64>() {
                assert!(v.is_finite());
                if s.contains('.') || s.contains('e') {
                    let val = if v.abs() < 5e-11 { 0. } else { v };
                    reduced.push_str(&format!("{val:.7e}"));
                } else {
                    reduced.push_str(s);
                }
            } else {
                reduced.push_str(s);
            }
            reduced.push(',');
        }
        reduced.push('\n');
    }
    fingerprint(reduced.as_bytes())
}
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
fn verify(args: &[String]) {
    let mut total = 0;
    let mut checked = 0;
    for &(gen, name, n, fp, sn, sfp) in TABLES {
        let raw = read(ROOT, name);
        assert_eq!(raw.lines().count(), n + 1, "{name}");
        assert_eq!(fingerprint(raw.as_bytes()), fp, "{name} changed");
        total += n;
        if let [flag, base] = args {
            let dir = Path::new(base).join(gen);
            let actual = read(dir.to_str().unwrap(), name);
            assert_eq!(actual.lines().next(), raw.lines().next());
            checked += actual.lines().count() - 1;
            if flag == "--sample" {
                assert_eq!(actual.lines().count(), sn + 1, "{name}");
                assert_eq!(rounded(&actual), sfp, "sample {name} changed");
            } else {
                assert_eq!(flag, "--full");
                assert_eq!(actual.lines().count(), n + 1, "{name}");
                for (r, s) in raw.lines().zip(actual.lines()) {
                    if r == s {
                        continue;
                    }
                    assert_eq!(r.split(',').count(), s.split(',').count());
                    for (x, y) in r.split(',').zip(s.split(',')) {
                        if x != y {
                            assert!(
                                x.contains('.') || x.contains('e'),
                                "changed word or count in {name}"
                            );
                            let v = x.parse::<f64>().unwrap();
                            close(v, y.parse().unwrap(), 1e-11 * (1. + v.abs()));
                        }
                    }
                }
            }
        }
    }
    if checked > 0 {
        println!("{checked} regenerated records checked");
    }
    println!("Murmur · {total} records across {} tables", TABLES.len());
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(
        args.is_empty() || args.len() == 2,
        "check_murmur [--sample|--full DIRECTORY]"
    );
    verify(&args);
    audit::check();
    probability::check();
    replay::check();
}
