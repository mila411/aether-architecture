#![forbid(unsafe_code)]
//! Reconstruct selected measurements without linking the simulator.
//! The default is strict. --relations never certifies byte reproduction.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};

const FILES: &[(&str, usize)] = &[
    ("pulse", 212),
    ("births", 40),
    ("atlas", 18815),
    ("cuts", 36),
    ("returns", 73),
    ("bound", 32),
    ("loaded", 212),
    ("challenge", 511),
    ("pilot", 310),
    ("impostors", 4),
    ("interiors", 168),
    ("serial", 384),
    ("second", 424),
    ("crossing", 53),
    ("reflection", 516),
    ("bridge", 4),
    ("buckets", 511),
    ("sealed", 18),
    ("stagger", 448),
    ("virgin", 520),
    ("paths", 338),
    ("residue", 56),
    ("processes", 212),
];

type Row<'a> = BTreeMap<&'a str, &'a str>;

fn strict(name: &str, k: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x != y {
        return Err("different archived field");
    }
    if x.is_empty() {
        return Err("missing field");
    }
    if matches!(
        k,
        "case"
            | "edit"
            | "edge"
            | "truth"
            | "answer"
            | "result"
            | "change"
            | "onsets"
            | "positions"
    ) || name == "interiors" && matches!(k, "left" | "right")
    {
        return Ok(0.);
    }
    if let Ok(n) = y.parse::<f64>() {
        if !n.is_finite() {
            return Err("non-finite");
        }
        if matches!(k, "error" | "sheet_error") && !(0.0..1e-9).contains(&n) {
            return Err("energy drift");
        }
    } else {
        return Err("expected a number");
    }
    Ok(0.)
}

fn load(root: &Path, name: &str) -> String {
    fs::read_to_string(root.join(format!("{name}.csv"))).unwrap()
}
fn table(s: &str) -> Vec<Row<'_>> {
    let mut lines = s.lines();
    let names = lines.next().unwrap().split(',');
    lines
        .map(|line| names.clone().zip(line.split(',')).collect())
        .collect()
}
fn n(r: &Row, k: &str) -> f64 {
    let value = r
        .get(k)
        .unwrap_or_else(|| panic!("missing column {k}"))
        .parse::<f64>()
        .unwrap();
    assert!(value.is_finite());
    value
}
fn i(r: &Row, k: &str) -> usize {
    r[k].parse().unwrap()
}
fn close(x: f64, y: f64) {
    assert!(
        (x - y).abs() <= 2e-10 * (1. + x.abs().max(y.abs())),
        "{x} != {y}"
    );
}
fn one<'a>(rows: &'a [Row], f: impl Fn(&Row) -> bool) -> &'a Row<'a> {
    let mut hits = rows.iter().filter(|r| f(r));
    let r = hits.next().unwrap();
    assert!(hits.next().is_none());
    r
}

fn account(root: &Path) {
    for &(name, _) in FILES {
        let text = load(root, name);
        for r in table(&text) {
            let sum = |keys: &str| keys.split_whitespace().map(|k| n(&r, k)).sum::<f64>();
            let terms = match name {
                "pulse" | "bound" | "challenge" | "pilot" | "interiors" | "stagger" => {
                    "passed reflected heat escaped stored"
                }
                "sealed" => "early_passed late_passed returned heat escaped stored",
                "births" => "passed reflected heat escaped dump stored",
                "serial" => "passed reflected heat escaped lost stored",
                "paths" => "passed reflected heat stored",
                "processes" => "reflected consumed exported heat escaped removed stored",
                "cuts" => {
                    close(n(&r, "stored"), sum("heat escaped final removed"));
                    continue;
                }
                _ => continue,
            };
            close(n(&r, "dose"), sum(terms));
        }
    }
}

fn openings(root: &Path) {
    let a = load(root, "atlas");
    let b = load(root, "pulse");
    let samples = table(&a);
    let mut cells = samples.iter();
    let mut previous = "";
    let mut closed = 0;
    for row in table(&b) {
        let ring = row["case"] == "ring";
        let mut open = vec![];
        let mut total = 0.;
        let mut energy = 0.;
        let mut overlap = 0.;
        let mut peak = 0f64;
        let mut previous_site = if ring { -33 } else { -49 };
        for _ in 0..if ring { 64 } else { 97 } {
            let m = cells.next().unwrap();
            assert_eq!((m["case"], m["t"]), (row["case"], row["t"]));
            let site = m["offset"].parse::<i32>().unwrap();
            assert_eq!(site, previous_site + 1);
            previous_site = site;
            let (r, l) = (n(m, "right"), n(m, "left"));
            let speed = (r + l).abs();
            let power = if speed <= 0.5 {
                0.
            } else {
                1. - 0.25 / (speed * speed)
            };
            close(n(m, "through"), power);
            peak = peak.max(speed);
            energy += 2. * (r * r + l * l);
            overlap += 2. * r * l;
            total += power;
            open.push(power > 0.);
        }
        if ring {
            close(n(&row, "stored"), energy);
            close(n(&row, "overlap"), overlap);
            close(n(&row, "peak"), peak);
        }
        let count = open.iter().filter(|v| **v).count();
        let parts = open
            .iter()
            .enumerate()
            .filter(|(k, lit)| {
                **lit
                    && !if *k > 0 {
                        open[k - 1]
                    } else {
                        ring && open[open.len() - 1]
                    }
            })
            .count();
        assert_eq!(count, i(&row, "sites"));
        assert_eq!(
            parts.max(usize::from(count == open.len())),
            i(&row, "pieces")
        );
        if row["case"] != previous || count > 0 {
            closed = 0;
        }
        if count == 0 && i(&row, "t") > 8 {
            closed += 1;
        }
        assert_eq!(closed, i(&row, "closed"));
        previous = row["case"];
        close(n(&row, "through"), total);
        close(n(&row, "probed"), total);
    }
    assert!(cells.next().is_none());
    let a = load(root, "births");
    let d = table(&a);
    for (name, second, contact, gap, distance, pieces) in [
        ("ring", "1", 29, 17, 28, 1),
        ("open", "1", 0, 0, 0, 0),
        ("line", "1", 29, 17, 28, 1),
        ("line", "-1", 34, 22, 22, 2),
    ] {
        let r = one(&d, |r| {
            r["case"] == name
                && r["first"] == "1"
                && r["second"] == second
                && r["drift"] == "1"
                && r["spread"] == "0.125"
                && r["cut"] == "0"
        });
        assert_eq!(
            (
                i(r, "birth"),
                i(r, "blackout"),
                i(r, "distance"),
                i(r, "pieces")
            ),
            (contact, gap, distance, pieces)
        );
    }
    for r in &d {
        if r["drift"] == "0" || r["cut"] != "0" {
            assert_eq!(i(r, "birth"), 0);
        }
    }
    let text = load(root, "cuts");
    let d = table(&text);
    let trial = |edit: &str| one(&d, |r| r["case"] == "ring" && r["edit"] == edit);
    for k in ["none", "flip_all", "remove_old"] {
        assert_eq!(i(trial(k), "birth"), 29);
    }
    for k in ["flip_left", "alternate", "exchange"] {
        assert_eq!(n(trial(k), "max_cell_change"), 0.);
    }
    assert_eq!(i(trial("flip_left"), "pieces"), 2);
    assert_eq!(i(trial("exchange"), "distance"), 0);
    for k in ["keep_old", "empty", "alternate"] {
        assert_eq!(i(trial(k), "birth"), 0);
    }
    let text = load(root, "returns");
    let list = table(&text)
        .into_iter()
        .filter(|r| r["case"] == "ring" && r["spread"] == "0.125")
        .map(|r| (i(&r, "start"), i(&r, "last")))
        .collect::<Vec<_>>();
    assert_eq!(list, [(29, 33), (39, 43), (63, 63)]);
    let text = load(root, "bound");
    let d = table(&text);
    let r = one(&d, |r| r["case"] == "ring" && r["spread"] == "0.125");
    assert!(i(r, "certain") == 69 && n(r, "limit") < 0.5);
    for r in table(&load(root, "paths")) {
        if i(&r, "birth") > 0 {
            assert!(i(&r, "blackout") >= 2 && i(&r, "min_distance") <= i(&r, "distance"));
        }
        if r["case"] == "mesh" {
            assert!(i(&r, "min_distance") > 0);
        }
    }
}

fn histories(root: &Path) {
    for r in table(&load(root, "crossing")) {
        assert_eq!(n(&r, "strip_gap"), 0.);
        assert!(n(&r, "superposition") < 1e-13);
        if i(&r, "t") > 11 {
            assert_eq!(n(&r, "alone"), 0.);
        }
        if matches!(i(&r, "t"), 29 | 36) {
            assert!(i(&r, "different_sites") > 0);
        }
    }
    let text = load(root, "interiors");
    let d = table(&text);
    let same = |b: &str| {
        one(&d, |r| {
            r["left"] == "FFBB" && r["right"] == b && r["spread"] == "0" && r["lag"] == "8"
        })
    };
    let (u, v) = (same("FFBB"), same("FBFB"));
    for k in ["dose", "written", "sum"] {
        close(n(u, k), n(v, k));
    }
    assert_eq!((i(u, "pulses"), i(v, "pulses")), (2, 1));
    let text = load(root, "sealed");
    let d = table(&text);
    for r in d.iter().filter(|r| r["yield_early"] == "2") {
        assert_eq!(i(r, "old_contacts"), 0);
        if r["amplitude"] == "0" {
            assert_eq!(n(r, "max_state_gap"), 0.);
            assert_eq!(n(r, "divergence"), 0.);
            assert!(i(r, "late_first") > 20);
        }
    }
    let text = load(root, "reflection");
    let d = table(&text);
    let pair = |a: &str| {
        one(&d, |r| {
            r["first"] == a && r["probe"] == "1" && r["t"] == "29"
        })
    };
    close(n(pair("1"), "pass_far"), n(pair("-1"), "pass_far"));
    assert!((n(pair("1"), "return_far") - n(pair("-1"), "return_far")).abs() > 0.4);
    for r in table(&load(root, "bridge")) {
        close(n(&r, "sheet_read"), 0.);
        assert_eq!(n(&r, "vane_read") < 0.5, r["first"] == r["second"]);
    }
    let text = load(root, "serial");
    let d = table(&text);
    let traces = load(root, "second");
    let traces = table(&traces);
    for pause in ["20", "69", "1033", "8192"] {
        for b in ["1", "-1"] {
            let r = one(&d, |r| {
                r["edge"] == "ring"
                    && r["first"] == "1"
                    && r["second"] == b
                    && r["pause"] == pause
                    && r["edit"] == "none"
            });
            let slice = traces
                .iter()
                .filter(|p| p["second"] == b && p["pause"] == pause && i(p, "t") >= 12);
            for (full, per) in [("full", "through"), ("alone", "alone")] {
                close(n(r, full), slice.clone().map(|p| n(p, per)).sum());
            }
        }
    }
    for r in table(&load(root, "residue")) {
        close(n(&r, "stored"), n(&r, "uniform_energy") + n(&r, "leftover"));
        if r["edge"] == "ring" {
            close(n(&r, "mean"), n(&r, "predicted"));
            if r["t"] == "32768" {
                assert!(n(&r, "contrast").abs() > 0.005 && n(&r, "leftover") < 1e-20);
                close(n(&r, "contrast"), n(&r, "uniform"));
                close(n(&r, "centered"), 0.);
            }
        }
        if r["edge"] == "open" && i(&r, "t") >= 20 {
            for k in ["through", "contrast", "centered", "uniform"] {
                close(n(&r, k), 0.);
            }
        }
        close(n(&r, "erased"), 0.);
    }
    for r in table(&load(root, "stagger")) {
        if r["range"] == "40" && r["delay"] == "0" {
            assert_eq!((i(&r, "untouched"), i(&r, "all_clean")), (17, 1));
            assert_eq!(i(&r, "first_clean"), i(&r, "sites"));
            assert_eq!(n(&r, "core_energy"), 0.);
            let expected = if r["first"] == r["second"] {
                (37, 2)
            } else {
                (42, 1)
            };
            assert_eq!((i(&r, "birth"), i(&r, "pulses")), expected);
        }
    }
    for r in table(&load(root, "virgin")) {
        if i(&r, "t") <= 14 {
            assert_eq!(n(&r, "core_energy"), 0.);
        }
        if i(&r, "t") >= 14 {
            close(
                n(&r, "selected"),
                n(&r, "amplitude").powi(2) * n(&r, "through"),
            );
        }
    }
}

fn receiver(root: &Path) {
    let text = load(root, "loaded");
    let lit = table(&text);
    let text = load(root, "challenge");
    let d = table(&text);
    let buckets = load(root, "buckets");
    let mut counts = [0; 4];
    let mut delta = [0; 3];
    for (r, b) in d.iter().zip(table(&buckets)) {
        for k in ["change", "value", "first", "second"] {
            assert_eq!(r[k], b[k]);
        }
        assert_eq!(r["pulses"], b["through"]);
        for (j, k) in ["raw", "selected", "spill"].iter().enumerate() {
            delta[j] += usize::from(i(&b, k) != i(r, "pulses"));
        }
        close(n(r, "passed"), n(&b, "passed"));
        close(n(&b, "total"), n(&b, "pilot") + n(&b, "refused"));
        let eq = r["first"] == r["second"];
        let actual = if r["second"] == "0" {
            "neither"
        } else if eq {
            "equal"
        } else {
            "opposite"
        };
        assert_eq!(actual, r["truth"]);
        let answer = match i(r, "pulses") {
            4 => "equal",
            3 => "opposite",
            _ => "abstain",
        };
        assert_eq!(answer, r["answer"]);
        let class = if answer == "abstain" {
            2
        } else if answer != actual {
            1
        } else if i(r, "distance") == 0 || i(r, "on") == 1 {
            3
        } else {
            0
        };
        assert_eq!(
            r["result"],
            ["correct", "wrong", "abstain", "unqualified"][class]
        );
        counts[class] += 1;
        if r["change"] == "nominal" {
            assert_eq!(class, 0);
            let mut starts = Vec::new();
            let mut on = false;
            let mut stored = 0.;
            for row in lit
                .iter()
                .filter(|a| a["first"] == r["first"] && a["second"] == r["second"])
            {
                let next = n(row, "output") > 0.;
                if next && !on {
                    starts.push(i(row, "t"));
                }
                on = next;
                assert_eq!(i(row, "pulses"), starts.len());
                close(
                    stored + n(row, "input"),
                    ["output", "heat", "escaped", "reflected", "stored_after"]
                        .iter()
                        .map(|k| n(row, k))
                        .sum(),
                );
                stored = n(row, "stored_after");
            }
            assert_eq!(
                starts,
                if eq {
                    vec![1, 9, 29, 39]
                } else {
                    vec![1, 9, 34]
                }
            );
            assert_eq!(i(&b, "selected"), starts.len());
        }
    }
    assert_eq!(counts, [328, 20, 155, 8]);
    assert_eq!(delta, [34, 4, 30]);
    let text = load(root, "pilot");
    let d = table(&text);
    let start = one(&d, |r| {
        r["edge"] == "ring"
            && i(r, "sources") == 0
            && r["amplitude"] == "0.03125"
            && i(r, "t") == 2304
    });
    assert_eq!(i(start, "first"), 2115);
    for r in table(&load(root, "impostors")) {
        if r["case"] == "single3" {
            assert_eq!((r["onsets"], r["answer"]), ("1+9+34", "opposite"));
        }
        if r["case"] == "single4" {
            assert_eq!((r["onsets"], r["answer"]), ("1+9+29+39", "equal"));
        }
    }
}

fn workers(root: &Path) {
    let text = load(root, "processes");
    let d = table(&text);
    for r in &d {
        let effects = ["act_left", "act_middle", "act_right"]
            .iter()
            .map(|k| i(r, k))
            .sum::<usize>();
        assert_eq!(effects, i(r, "renewed"));
        assert_eq!(effects + i(r, "old"), i(r, "actions"));
        close(n(r, "actions") / 1024., n(r, "consumed"));
        close(n(r, "consumed") + n(r, "exported"), n(r, "passed"));
        assert_eq!(i(r, "duplicate"), usize::from(i(r, "actions") > 1));
        if r["case"] == "arrival" {
            assert_eq!(n(r, "motion_gap") == 0., r["request"] == "0");
        } else {
            assert_eq!((n(r, "motion_gap"), n(r, "output_gap")), (0., 0.));
        }
        if r["case"] == "removed" && matches!(r["remove"], "32" | "34") {
            assert_eq!(i(r, "fresh"), 1);
            assert_eq!(i(r, "renewed"), usize::from(r["remove"] == "34"));
            assert!(i(r, "birth") > i(r, "remove"));
        }
        if r["case"] == "seam" && r["left_end"] == "161" {
            assert_eq!(i(r, "renewed"), if r["second"] == "1" { 0 } else { 2 });
        }
    }
    let twins = d
        .iter()
        .filter(|r| r["case"] != "arrival")
        .collect::<Vec<_>>();
    assert_eq!(twins.len(), 196);
    for pair in twins.chunks_exact(2) {
        let (a, b) = (pair[0], pair[1]);
        assert_eq!((i(a, "old"), i(b, "old")), (0, 1));
        for k in [
            "case",
            "second",
            "retry",
            "join",
            "remove",
            "disconnect",
            "left",
            "middle",
            "right",
            "birth",
            "renewed",
            "stored",
        ] {
            assert_eq!(a[k], b[k]);
        }
        assert_eq!(i(a, "actions") + 1, i(b, "actions"));
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, p] => {
            if compare_tables::check("shoal", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            for &(name, _) in FILES {
                assert!(
                    load(Path::new("docs/shoal"), name) == load(Path::new(p), name),
                    "different file bytes for {name}"
                );
            }
            p
        }
        [_, flag, p] if flag == "--relations" => {
            println!("Relations only. No reproduction claim.");
            for &(name, count) in FILES {
                let text = load(Path::new(p), name);
                let saved = load(Path::new("docs/shoal"), name);
                assert_eq!(saved.lines().next(), text.lines().next());
                compare_tables::table(strict, name, count, &text, &text).unwrap();
            }
            p
        }
        _ => {
            eprintln!("usage: check_shoal [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    account(root);
    openings(root);
    histories(root);
    receiver(root);
    workers(root);
    println!("Checked heat, openings, history controls, detector readings and paid effects");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguish_zero_and_small_residuals() {
        assert!(strict("atlas", "right", "0", "-0").is_err());
        assert!(strict("pilot", "peak", "0", "1e-16").is_err());
        assert!(strict("processes", "error", "0.1", "0.1").is_err());
        assert!(strict("crossing", "superposition", "NaN", "NaN").is_err());
        assert!(
            compare_tables::table(strict, "crossing", 1, "a,b\n1,2\n", "a,b\n1,2,3\n").is_err()
        );
    }
}
