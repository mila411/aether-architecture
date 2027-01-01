#![forbid(unsafe_code)]
//! Run from the repository root. No imports from the experiment.
use std::{fs, path::Path};
#[path = "cradle/audit.rs"]
mod audit;
#[path = "cradle/physical.rs"]
mod physical;
#[path = "cradle/replay.rs"]
mod replay;
#[path = "cradle/theory.rs"]
mod theory;
use physical::{Body, Rig};
const ROOT: &str = "docs/cradle";
#[rustfmt::skip]
const TABLES:&[(&str,&str,usize,u64,usize,u64)]=&[
    ("blind","blind",513,7966837292253259248,513,13571870729939308286),
    ("blind","cadence",34,7312680234307144246,18,7861966236154355897),
    ("blind","initial",468,2208246058418797167,468,1387903293504532558),
    ("blind","partners",10,321631336389697511,10,11118854803617043157),
    ("bridge","follower",3084,8057123650438108658,3084,11090844644079236754),
    ("bridge","returns",770,17795638405169378376,154,9168841072427519979),
    ("bridge","selectivity",176,12163871343526407313,88,12316525235082326170),
    ("bridge","tuning",11,7135834755245890612,11,2332924371948306661),
    ("paths","accounts",777,10645632632743011827,140,10087055096461806281),
    ("paths","meter",999,6145023607104458089,180,17898025111708803219),
    ("paths","path",5136,705172099004807564,1605,3856844725872718911),
    ("paths","previous",12,17010265561994782421,4,9325827868614860057),
    ("population","copies",832,13069284072413991575,832,7523152864991712096),
    ("population","distribution",5104,15825477649632189233,2992,12748654435370413942),
    ("population","population",232,12799834645417083088,136,15571749223126249534),
    ("window","excursions",9,14660632144209059031,9,13930097032452200110),
    ("window","waiting",153,8334345618099817217,153,11587617491158728960),
    ("gauge","intervals",294,7995288011490110711,42,17672285282699544072),
    ("joints","joints",288,678315695434750695,48,10710442265341977592),
    ("joints","mixing",3120,15650570336527728012,3120,10165833010865486037),
    ("joints","mixtures",24,6762346116033559216,24,9208739025755617676),
    ("missing","edge",9798,4958135605834642934,4334,10044891289411404049),
    ("missing","refinement",96,2952146653467337209,8,8931430392140911460),
    ("missing","search",512,9791829048553990946,4,16702452877768225658),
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
/// Compare every ordered field when the complete series is available.
/// A decimal angle can change the last few bits of a nearly empty bin.
/// Threshold dates, counts, keys and the archived bytes stay exact.
fn compare(name: &str, raw: &str, actual: &str) {
    assert_eq!(raw.lines().count(), actual.lines().count(), "{name}");
    assert_eq!(raw.lines().next(), actual.lines().next(), "{name}");
    let fields: Vec<_> = raw.lines().next().unwrap().split(',').collect();
    for (i, (r, s)) in raw.lines().zip(actual.lines()).enumerate() {
        if r == s {
            continue;
        }
        assert_eq!(
            r.split(',').count(),
            s.split(',').count(),
            "{name} line {}",
            i + 1
        );
        for ((x, y), &col) in r.split(',').zip(s.split(',')).zip(&fields) {
            if x == y {
                continue;
            }
            let label = || format!("{name} line {} field {col}: {x} vs {y}", i + 1);
            assert!(x.contains('.') || x.contains('e'), "{}", label());
            let a = x.parse::<f64>().unwrap();
            let b = y.parse::<f64>().unwrap();
            let tol = match col {
                "stiffness" | "dose" | "weight" | "quantum" | "background" => 0.,
                "error" | "gap" | "hand_gap" | "balance" | "f_gap" | "reversal" | "observed"
                | "between" | "all" | "max_shift" => 2e-11,
                _ => 1e-11 * (1. + a.abs()),
            };
            if matches!(
                col,
                "f" | "b1" | "bv1" | "x1" | "xv1" | "b2" | "bv2" | "x2" | "xv2"
            ) {
                assert_eq!((a * 1e6).round(), (b * 1e6).round(), "{}", label());
            }
            assert!(
                a.is_finite() && b.is_finite() && (a - b).abs() <= tol,
                "{} tolerance {tol}",
                label()
            );
        }
    }
}
/// Select exactly the dates and configurations in the small generators.
/// Keep the original order. Dropping a row cannot shift a comparison.
fn subset(name: &str, raw: &str) -> String {
    let mut text = String::from(raw.lines().next().unwrap());
    text.push('\n');
    scan(raw, |r| {
        let main_case = || {
            matches!(
                r.s("case"),
                "blank" | "like" | "opposite" | "buried" | "cold"
            )
        };
        let keep = match name {
            "path" => main_case(),
            "accounts" | "meter" => {
                r.u("rate") == 32
                    && match r.s("material") {
                        "standard" => main_case(),
                        "free" | "short_c" => true,
                        _ => false,
                    }
            }
            "previous" => r.u("rate") == 32,
            "cadence" => {
                r.u("rate") <= 64
                    && (!matches!(r.s("design"), "held" | "refitted") || r.u("rate") == 64)
            }
            "returns" => matches!(r.s("rig"), "tuned" | "off"),
            "intervals" => r.s("case") == "like" && matches!(r.u("rate"), 32 | 512),
            "joints" => r.s("rig") == "base",
            "refinement" => r.u("seed") == 0 && r.u("rate") == 32,
            "edge" => r.u("seed") == 0,
            "search" => r.u("seed") < 4,
            _ => true,
        };
        if keep {
            text.push_str(&r.data.join(","));
            text.push('\n');
        }
    });
    text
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
            let sample = flag == "--sample";
            assert!(sample || flag == "--full");
            let expected = if sample { sn } else { n };
            assert_eq!(actual.lines().count(), expected + 1, "{name}");
            if !sample {
                compare(name, &raw, &actual);
            } else if matches!(
                name,
                "partners"
                    | "selectivity"
                    | "distribution"
                    | "population"
                    | "excursions"
                    | "waiting"
                    | "mixtures"
            ) {
                // These seven reports average different numbers of draws.
                assert_eq!(rounded(&actual), sfp, "sample {name} changed");
            } else {
                compare(name, &subset(name, &raw), &actual);
            }
        }
    }
    if checked > 0 {
        println!("{checked} regenerated records checked");
    }
    println!("Cradle · {total} records across {} tables", TABLES.len());
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(
        args.is_empty() || args.len() == 2,
        "check_cradle [--sample|--full DIRECTORY]"
    );
    verify(&args);
    audit::check();
    replay::check();
    theory::check();
}

#[cfg(test)]
mod tests {
    use super::compare;
    #[test]
    fn last_decimal_drift_is_accepted() {
        compare(
            "test",
            "id,net\n1,0.015000000000\n",
            "id,net\n1,0.015000000001\n",
        );
    }
    #[test]
    #[should_panic]
    fn an_integer_date_is_exact() {
        compare("test", "tick,net\n100000,1.0\n", "tick,net\n100001,1.0\n");
    }
    #[test]
    #[should_panic]
    fn a_different_rounded_local_record_is_another_witness() {
        compare("blind", "x1\n0.0000004999999\n", "x1\n0.0000005000001\n");
    }
    #[test]
    #[should_panic]
    fn changing_work_sign_fails() {
        compare("accounts", "net\n-0.0005\n", "net\n0.0005\n");
    }
    #[test]
    #[should_panic]
    fn nonfinite_is_an_error() {
        compare("test", "net\n1.0\n", "net\nNaN\n");
    }
}
