#![forbid(unsafe_code)]
//! Independent archive checks. No imports from the experiment.
use std::{fs, path::Path};
#[path = "loom/rk.rs"]
mod rk;
const ROOT: &str = "docs/loom";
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
("survey","survey",3584,6179279013201274278,16),
("survey","material",2816,6878123444665611963,44),
("survey","threshold",30,2313432520782361818,30),
("reaction","reaction",4116,383035895449062465,24),
("history","elsewhere",1029,17482603957993094023,10),
("history","partners",504,5582274871794658857,4),
("refine","refine",184,745455114479485701,12),
("refine","collapse",800,17066828068383869151,64),
("refine","pressure",8208,12879006269814922400,4104),
("screen","screen",2240,12189476070572190627,10),
("train","train",768,4495852546718359417,8),
("reserved","reserved",15365,5657159490980179022,65),
("motion","duration",3087,11524632515781269983,18),
("motion","passage",3246,9712209823732119666,1237),
("motion","snapshots",384,8799586273407362197,64),
("forward","replay",2558,633205510582181835,40),
("forward","flight",3076,7057859124994633088,3076),
("forward","launch",288,9138020645561557979,288),
("forward","translations",48,495588064675502161,48),
("local","writing",6990,11939406963154060122,30),
("local","nearby",792,12827664714792593857,132),
("blind","blind",6150,7208070382673242834,54),
("orbits","pulses",72,5722108953424409967,24),
("orbits","orbits",4614,5450710808387128506,1538),
("orbits","receivers",48,18298645604320035154,16),
];
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(1099511628211)
    })
}
fn sample(name: &str, r: Row<'_>) -> bool {
    let seed = || r.u("seed");
    match name {
        "survey" | "material" => seed() < 4,
        "reaction" | "duration" => seed() < 8,
        "elsewhere" | "partners" => seed() < 16,
        "refine" | "collapse" | "pressure" => matches!(seed(), 14 | 91 | 1624 | 1846),
        "screen" => r.u("id").is_multiple_of(233),
        "train" => matches!(r.u("id"), 2001 | 1788) && seed() < 4098,
        "replay" | "reserved" | "writing" => seed() < 8194,
        "passage" | "snapshots" | "nearby" => seed() == 1624,
        "blind" => seed() < 12290,
        "pulses" | "receivers" | "orbits" => seed() == 12331,
        "threshold" | "flight" | "translations" | "launch" => true,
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
            let tol = match key {
                "dose" if name != "threshold" => 0.,
                "angle" | "temp" | "fraction" | "speed" => 0.,
                "smallest" | "disc" => {
                    assert_eq!(a > 0., b > 0.);
                    5e-8 * (1. + a.abs())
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
        "Loom · {total} rows across {} tables, {other_total} regenerated rows compared",
        TABLES.len()
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[should_panic]
    fn an_extra_sample_never_passes() {
        compare("threshold", "i\n1\n", "i\n1\n1\n", false);
    }
    #[test]
    #[should_panic]
    fn integer_events_are_exact() {
        compare("threshold", "i\n1\n", "i\n1.0\n", false);
    }
    #[test]
    #[should_panic]
    fn rejects_infinite_channels() {
        compare("threshold", "gain\n1.0\n", "gain\ninf\n", false);
    }
    #[test]
    #[should_panic]
    fn no_unexpected_timing_drift() {
        compare(
            "threshold",
            "angle\n0.001\n",
            "angle\n0.001000000001\n",
            false,
        );
    }
}

#[path = "loom/audit.rs"]
mod audit;
fn main() {
    verify(&std::env::args().skip(1).collect::<Vec<_>>());
    audit::check();
    rk::thermal();
    rk::forward();
    rk::single();
}
