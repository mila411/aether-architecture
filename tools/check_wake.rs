#![forbid(unsafe_code)]
//! Compile directly with rustc. No aether-wake code is linked.
//! First compare the reproduction with the archive, then test relations
//! between its raw readings, optical instruments and application records.
mod compare_tables;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::ExitCode,
};
const FILES: &[(&str, usize)] = &[
    ("paths", 1974),
    ("field", 10152),
    ("onset", 98),
    ("addition", 1344),
    ("balanced", 1848),
    ("modes", 588),
    ("rest", 224),
    ("wakes", 1288),
    ("words12", 924),
    ("lengths", 14),
    ("optics", 54),
    ("larger", 4),
    ("horizon", 216),
    ("cascade", 4625),
    ("guide", 4000),
    ("inherit", 672),
    ("exposure", 2352),
    ("ordering", 1728),
    ("withdrawals", 384),
    ("prices", 816),
    ("suffix", 2048),
    ("plates", 2048),
    ("twins", 960),
    ("jitter", 72),
    ("residue", 20160),
    ("norms", 480),
    ("joint", 4896),
    ("processes", 168),
];

fn compare(_: &str, k: &str, saved: &str, actual: &str) -> Result<f64, &'static str> {
    let Ok(x) = saved.parse::<f64>() else {
        return if saved == actual {
            Ok(0.)
        } else {
            Err("changed label")
        };
    };
    let y = actual.parse::<f64>().map_err(|_| "not numeric")?;
    if !(x.is_finite() && y.is_finite()) {
        return Err("non-finite");
    }
    if k == "error" && (!(0.0..1e-9).contains(&x) || !(0.0..1e-9).contains(&y)) {
        return Err("conservation error outside envelope");
    }
    if !saved.contains('e')
        || matches!(k, "turn" | "gate" | "reading" | "job" | "seed" | "coupling")
    {
        return if saved == actual {
            Ok(0.)
        } else {
            Err("changed outcome, setting or mask")
        };
    }
    let diff = (x - y).abs();
    let tolerance = if k == "error" {
        1e-10
    } else {
        5e-9 * x.abs().max(y.abs()) + 1e-28
    };
    if diff > tolerance {
        return Err("reading outside envelope");
    }
    Ok(diff)
}
type Row<'a> = BTreeMap<&'a str, &'a str>;
fn load(p: &Path, name: &str) -> String {
    fs::read_to_string(p.join(format!("{name}.csv"))).unwrap()
}
fn table(s: &str) -> Vec<Row<'_>> {
    let mut lines = s.lines();
    let header = lines.next().unwrap().split(',');
    lines
        .map(|r| header.clone().zip(r.split(',')).collect())
        .collect()
}
fn n(r: &Row, k: &str) -> f64 {
    let x = r[k].parse::<f64>().unwrap();
    assert!(x.is_finite());
    x
}
fn i(r: &Row, k: &str) -> usize {
    r[k].parse().unwrap()
}
fn yes(r: &Row, k: &str) -> bool {
    r[k].parse().unwrap()
}
fn close(x: f64, y: f64) {
    assert!(
        (x - y).abs() < 2e-9 * (1. + x.abs().max(y.abs())),
        "{x} != {y}"
    );
}
fn pair(r: &Row, u: &str, v: &str) -> (f64, f64) {
    (n(r, u), n(r, v))
}
fn power((u, v): (f64, f64)) -> f64 {
    u * u + v * v
}
fn turn((u, v): (f64, f64), angle: f64) -> (f64, f64) {
    let (s, c) = angle.sin_cos();
    (c * u - s * v, s * u + c * v)
}
fn check_pair(row: &Row, x: &str, y: &str, (u, v): (f64, f64)) {
    close(n(row, x), u);
    close(n(row, y), v);
}

fn motion(p: &Path) {
    let path_data = load(p, "paths");
    let paths = table(&path_data);
    let index: BTreeMap<_, _> = paths.iter().map(|r| ((r["case"], i(r, "t")), r)).collect();
    for r in &paths {
        close(n(r, "motion"), n(r, "contrast") + n(r, "common"));
        close(n(r, "motion") + n(r, "exported"), 12.);
    }
    let wake_data = load(p, "wakes");
    for block in table(&wake_data).chunks_exact(161) {
        let mut total = 0.;
        for (time, r) in block.iter().enumerate() {
            assert_eq!(time, i(r, "t"));
            close(n(r, "motion"), n(r, "contrast") + n(r, "common"));
            total += n(r, "bonds") + n(r, "leak");
            close(total, n(r, "exported"));
            close(total + n(r, "motion"), n(&block[0], "motion"));
        }
    }

    // Recompute the signed one-step map with trigonometric rotations
    // from rounded measurements. Do not propagate rounding for 128 steps.
    let raw = load(p, "field");
    let mut previous = [(0., 0.); 12];
    for frame in table(&raw).chunks_exact(12) {
        let (name, t) = (frame[0]["case"], i(&frame[0], "t"));
        let trace = index[&(name, t)];
        let state: [_; 12] = std::array::from_fn(|j| {
            let r = &frame[j];
            assert_eq!(i(r, "i"), j);
            assert_eq!((r["case"], i(r, "t")), (name, t));
            check_pair(r, "escape_x", "escape_y", (0., 0.));
            pair(r, "x", "y")
        });
        let sum = state
            .iter()
            .fold((0., 0.), |(x, y), &(u, v)| (x + u, y + v));
        close(power(sum) / 12., n(trace, "common"));
        close(state.iter().copied().map(power).sum(), n(trace, "motion"));
        close(
            frame
                .iter()
                .map(|r| power(pair(r, "bond_x", "bond_y")))
                .sum(),
            n(trace, "bonds"),
        );
        close(
            (0..12)
                .map(|k| {
                    let (x, y) = state[k];
                    let (u, v) = state[(k + 1) % 12];
                    x * u + y * v
                })
                .sum(),
            n(trace, "adjacent"),
        );
        if (1..=128).contains(&t) {
            let mut next = previous.map(|z| {
                if name == "linear" {
                    z
                } else {
                    turn(z, 2. * power(z).atan())
                }
            });
            for parity in 0..=1 {
                for k in (parity..12).step_by(2) {
                    let j = (k + 1) % 12;
                    let ((a, b), (c, d)) = (next[k], next[j]);
                    let (x, y) = turn((a - c, b - d), -2. * 0.2f64.atan());
                    let (s, l) = (0.96f64.sqrt(), 0.02f64.sqrt());
                    next[k] = ((a + c + s * x) / 2., (b + d + s * y) / 2.);
                    next[j] = ((a + c - s * x) / 2., (b + d - s * y) / 2.);
                    check_pair(&frame[k], "bond_x", "bond_y", (l * x, l * y));
                }
            }
            for (r, v) in frame.iter().zip(next) {
                check_pair(r, "x", "y", v);
            }
        }
        previous = state;
    }
    for r in table(&load(p, "onset")) {
        close(n(&r, "remaining") + n(&r, "total"), 12.);
        assert_eq!(i(&r, "first") > 0, n(&r, "peak") >= 0.12);
    }
    for r in table(&load(p, "addition")) {
        let d = n(&r, "difference");
        let m = n(&r, "max_component").powi(2);
        assert!(m <= d + 1e-10 && d <= 48. * m + 1e-10);
        if matches!(r["law"], "fixed" | "linear") {
            assert!(d < 1e-24);
        }
    }
    for r in table(&load(p, "rest")) {
        close(n(&r, "motion"), n(&r, "left") + n(&r, "light2048"));
        assert_eq!(i(&r, "first") > 0, n(&r, "peak") >= 0.001 * n(&r, "motion"));
    }
    for r in table(&load(p, "modes")) {
        let d = (n(&r, "predicted") - n(&r, "measured")).abs() / n(&r, "predicted");
        assert!(d <= n(&r, "relative_error") + 1e-9 && n(&r, "relative_error") < 2e-5);
    }
}

fn bits(r: &Row) -> usize {
    usize::from_str_radix(r["mask"], 2).unwrap()
}
// Rotate the whole binary word and its mirror against the complement.
// Bit reversal represents an odd-axis reflection on this even ring.
fn opposite(m: usize) -> (bool, bool) {
    let rotate = |a: usize| {
        (0..12)
            .step_by(2)
            .any(|j| ((a << j | a >> (12 - j)) & 4095) == (4095 ^ m))
    };
    (rotate(m), rotate(m.reverse_bits() >> (usize::BITS - 12)))
}

fn optical(p: &Path) {
    let mut counts = [0; 4];
    let mut words = BTreeMap::new();
    for r in table(&load(p, "words12")) {
        let m = bits(&r);
        assert_eq!(m.count_ones(), 6);
        let (a, b) = opposite(m);
        assert_eq!((a, b), (yes(&r, "translation"), yes(&r, "reflection")));
        counts[2 * usize::from(a) + usize::from(b)] += 1;
        let lit = i(&r, "first") > 0;
        assert_eq!(lit, n(&r, "peak") >= 12e-5);
        assert_eq!(!lit, a || b);
        assert_eq!(lit, i(&r, "reverse") > 0);
        assert!(i(&r, "first") <= 6 && i(&r, "linear") == 0);
        if !lit {
            assert!(i(&r, "delayed") > 0);
        }
        assert!(words.insert(m, (i(&r, "first"), n(&r, "total"))).is_none());
    }
    assert_eq!(counts, [552, 308, 24, 40]);
    let mut both = [0; 2];
    for r in table(&load(p, "balanced")) {
        let energy = n(&r, "motion");
        let d = n(&r, "contrast");
        close(energy, d + n(&r, "peak_common"));
        close(energy, n(&r, "after") + n(&r, "remaining"));
        assert!(n(&r, "linear") <= d + 1e-9);
        let crossing = n(&r, "after") > d + 1e-8;
        assert_eq!(crossing, words[&bits(&r)].0 > 0);
        both[i(&r, "order")] += usize::from(crossing);
    }
    assert_eq!(both, [552; 2]);
    let mut totals = [0; 2];
    for src in ["lengths", "larger"] {
        for r in table(&load(p, src)) {
            let size = i(&r, "size");
            let all = (1..=size / 2).fold(1, |acc, j| acc * (size + 1 - j) / j);
            assert_eq!(i(&r, "cases"), all);
            totals[i(&r, "order")] += all;
            assert_eq!(i(&r, "false_light") + i(&r, "false_quiet"), 0);
            assert!(n(&r, "max_protected") < 1e-5);
            if i(&r, "protected") < all {
                assert!(n(&r, "min_other") >= 1e-5);
            }
        }
    }
    assert_eq!(totals, [250950; 2]);
    for r in table(&load(p, "optics")) {
        assert_eq!(i(&r, "protected"), 372);
        assert_eq!(i(&r, "false_light") == 0, i(&r, "first_false_light") == 0);
        assert_eq!(i(&r, "false_quiet") == 0, i(&r, "first_false_quiet") == 0);
    }
    let mut never = 0;
    for r in table(&load(p, "horizon")) {
        let size = n(&r, "size");
        close(size, n(&r, "exported") + n(&r, "remaining"));
        if yes(&r, "disjoint") {
            assert!(n(&r, "peak") < 1e-20);
        }
        if size == 1596. && !yes(&r, "protected") && i(&r, "t") == 512 {
            assert!(n(&r, "peak") < 1e-5 && n(&r, "remaining") / 128. < size * 1e-5);
            never += 1;
        }
    }
    assert_eq!(never, 2);
    for r in table(&load(p, "cascade")) {
        let m = bits(&r);
        let dose = if m == 0 { 0. } else { 12. };
        let (first, ray) = words.get(&m).copied().unwrap_or_default();
        close(ray, n(&r, "incident"));
        assert_eq!(i(&r, "source_first"), first);
        close(dose, ray + n(&r, "source_other") + n(&r, "source_left"));
        close(
            n(&r, "initial") + ray,
            n(&r, "reflected") + n(&r, "emitted") + n(&r, "left"),
        );
        if r["case"] == "matched" {
            assert_eq!(first > 0, i(&r, "first") > 0);
        }
    }
    for trace in table(&load(p, "guide")).chunks_exact(160) {
        let mut e = if trace[0]["case"] == "cold" {
            0.
        } else {
            2.619944988506
        };
        let mut dose = 0.;
        for (j, r) in trace.iter().enumerate() {
            assert_eq!(i(r, "t"), j + 1);
            let b = power(pair(r, "x", "y"));
            if !(8..72).contains(&j) {
                assert_eq!(b, 0.);
            }
            close(b, n(r, "incident"));
            dose += b;
            e += b - n(r, "emitted") - n(r, "reflected");
            close(e, n(r, "motion"));
        }
        close(
            dose,
            words.get(&bits(&trace[0])).copied().unwrap_or_default().1,
        );
    }
    for r in table(&load(p, "jitter")) {
        assert!(i(&r, "by40") <= i(&r, "by160") && i(&r, "by160") <= i(&r, "count"));
        if r["class"] == "dark" {
            assert_eq!(n(&r, "incident_max"), 0.);
            if r["pattern"] == "one" && n(&r, "turn") == 1e-6 {
                assert_eq!(i(&r, "first"), 37);
            }
        }
    }
}

fn open_ports(p: &Path) {
    let text = load(p, "residue");
    let mut seen = BTreeSet::new();
    let mut totals = [[0; 4]; 2];
    for r in table(&text) {
        let word = r["word"];
        assert_eq!(word.len(), 8);
        assert!("ABCD".chars().all(|c| word.matches(c).count() == 2));
        let leak = n(&r, "leak");
        let k = [0., 1. / 1024., 1. / 128., 1. / 16.]
            .iter()
            .position(|&x| x == leak)
            .unwrap();
        assert!(seen.insert((word, i(&r, "order"), k)));
        let e = n(&r, "motion");
        let d = n(&r, "contrast");
        close(e + n(&r, "before"), 8.);
        close(e, d + n(&r, "common"));
        for prefix in ["", "fixed_"] {
            let v = |name: &str| n(&r, &format!("{prefix}{name}"));
            close(e, v("bonds") + v("direct") + v("left"));
            assert!(v("left") <= e * (1. - leak).powi(128) + 1e-8);
        }
        assert!(n(&r, "fixed_bonds") <= d + 1e-9);
        let margin = n(&r, "bonds") - d;
        close(margin, n(&r, "margin"));
        assert_eq!(yes(&r, "crossed"), margin > 8e-8);
        totals[i(&r, "order")][k] += usize::from(margin > 8e-8);
    }
    assert_eq!(totals, [[1072, 816, 160, 0]; 2]);
}

// Independently enumerate paid originals without using the application codec.
fn ledgers(p: &Path) {
    let mut originals = vec![];
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                if a == b || b == c || a == c {
                    continue;
                }
                for offset in [1, 4] {
                    let mut value = 0;
                    let mut book = "b".to_string();
                    for key in [a, b, c] {
                        value = (value + 6 * key + offset) % 8;
                        book.push_str(&format!("{key}{value}"));
                    }
                    originals.push(book);
                }
            }
        }
    }
    let data = load(p, "inherit");
    let records = table(&data);
    let mut summary = BTreeMap::new();
    let mut changes = [0; 3];
    for r in &records {
        let idx = i(r, "history");
        assert!(summary.insert((r["case"], idx), r).is_none());
        assert_eq!(originals[idx], r["old"]);
        assert_eq!(r["old"] == r["inherited"], yes(r, "exact"));
        close(n(r, "detector") * 4., n(r, "delivered"));
        close(
            n(r, "rx_start") + n(r, "delivered"),
            n(r, "reflected")
                + n(r, "detector")
                + n(r, "eye")
                + n(r, "rx_bonds")
                + n(r, "rx_motion"),
        );
        close(
            n(r, "rx_motion"),
            n(r, "future_bonds") + n(r, "future_paid") + n(r, "left"),
        );
        if yes(r, "exact") {
            assert_eq!(
                (i(r, "readings"), i(r, "replies"), i(r, "slot4")),
                (32, 3, 4)
            );
            assert_eq!(i(r, "wrong") + i(r, "duplicates"), 0);
        }
        if r["case"] == "reordered" {
            let s = r["old"];
            assert_eq!(
                r["inherited"],
                format!("b{}{}{}", &s[3..5], &s[1..3], &s[5..])
            );
            assert_eq!(i(r, "wrong"), 2);
        }
    }
    for h in 0..48 {
        let get = |x| summary[&(x, h)];
        let jobs = |x| i(get(x), "new");
        assert_eq!(
            (jobs("dark"), jobs("flat"), jobs("striped"), jobs("empty")),
            (96, 92, 92, 92)
        );
        assert_eq!(
            (i(get("flat"), "tx_future"), i(get("no_write"), "tx_future")),
            (85, 93)
        );
        assert!(yes(get("notch"), "exact"));
        changes[match jobs("notch").cmp(&jobs("blind_notch")) {
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Equal => 1,
            std::cmp::Ordering::Greater => 2,
        }] += 1;
    }
    assert_eq!(changes, [24, 10, 14]);
    // Read each symbol from the first pixel and the measured gate.
    // Reassemble bit pairs using the text on the plate, then count offers.
    let trace = load(p, "exposure");
    for block in table(&trace).chunks_exact(168) {
        let sample = summary[&(block[0]["case"], 0)];
        let mut energy = n(sample, "rx_start");
        let mut symbols = vec![];
        let mut granted = 0;
        let mut losses = 0.;
        for (j, r) in block.iter().enumerate() {
            assert_eq!(i(r, "t"), j + 1);
            losses += n(r, "bonds") + n(r, "reflected");
            if j < 40 {
                let sign = if n(r, "price_port") >= 1. / 4096. {
                    n(r, "x0")
                } else {
                    0.
                };
                assert_eq!(sign, n(r, "read"));
                if j >= 8 {
                    symbols.push(sign as i8);
                }
            } else {
                let yes = n(r, "price_port") >= 1. / 256.;
                assert_eq!(i(r, "ordinal") > 0, yes);
                granted += usize::from(yes);
            }
            close(
                energy + n(r, "delivered"),
                n(r, "motion") + losses + n(r, "effects") + n(r, "eye") + n(r, "detector"),
            );
        }
        energy = n(&block[167], "motion");
        close(energy, n(sample, "left"));
        assert_eq!(granted, i(sample, "new"));
        let mut book = String::from("b");
        if symbols.chunks_exact(2).all(|q| q[0] != 0 && q[0] == -q[1]) {
            let bits: Vec<_> = symbols
                .iter()
                .step_by(2)
                .map(|&s| usize::from(s > 0))
                .collect();
            assert_eq!(bits[0], 1);
            for r in bits[1..].chunks_exact(5) {
                book.push_str(&format!(
                    "{}{}",
                    r[0] * 2 + r[1],
                    r[2] * 4 + r[3] * 2 + r[4]
                ));
            }
        }
        assert_eq!(book, sample["inherited"]);
    }

    let mut cases = [0; 6];
    for r in table(&load(p, "processes")) {
        let kind = if i(&r, "mask") == 0 { "flat" } else { "notch" };
        let native = summary[&(kind, i(&r, "history"))];
        let count = i(&r, "launched");
        close(n(&r, "emitted"), count as f64 * 12. / 4096.);
        assert_eq!(
            i(&r, "flying") + usize::from(r["case"] == "unreported"),
            count.min(8)
        );
        assert_eq!(yes(&r, "exact"), r["truth"] == r["inherited"]);
        let k = match r["case"] {
            "sealed" => {
                assert_eq!(native["inherited"], r["truth"]);
                assert_eq!(i(native, "new"), i(&r, "grants"));
                assert_eq!(
                    (i(&r, "next"), i(&r, "cached"), i(&r, "duplicates")),
                    (4, 3, 0)
                );
                0
            }
            "unreported" => {
                assert_eq!(r["truth"], "b01102532");
                assert_eq!(r["inherited"], "b011025");
                assert!(yes(&r, "equal_to_sealed"));
                assert_eq!(
                    (r["truth3"], r["action3"], r["slot3"], r["reply3"]),
                    ("s4v2", "New", "4", "6")
                );
                assert_eq!(
                    (r["grants"], r["duplicates"], r["reused"]),
                    (native["new"], "1", "1")
                );
                1
            }
            "prefix" | "invalid" => {
                assert_eq!(
                    (r["inherited"], r["duplicates"], r["reused"]),
                    ("b", "3", "3")
                );
                if count < 32 {
                    2
                } else {
                    3
                }
            }
            "reordered" => {
                assert_eq!((r["inherited"], r["wrong"]), ("b100125", "2"));
                4
            }
            "value" => {
                assert_eq!(
                    (r["inherited"], r["wrong"], r["reply3"]),
                    ("b011024", "1", "5")
                );
                5
            }
            _ => panic!("unknown intervention"),
        };
        cases[k] += 1;
    }
    assert_eq!(cases, [96, 2, 64, 2, 2, 2]);
}

fn bills(p: &Path) {
    let data = load(p, "withdrawals");
    let receipts = table(&data);
    let mut map = BTreeMap::new();
    for r in &receipts {
        let h = i(r, "history");
        let k = r["case"];
        assert!(map.insert((h, k), r).is_none());
        close(
            n(r, "motion"),
            n(r, "radiation") + n(r, "withdrawn") + n(r, "left"),
        );
        assert!(n(r, "coherent") <= n(r, "withdrawn") + 1e-9);
    }
    let mut kept = 0;
    for h in 0..48 {
        let sample = |t| map[&(h, t)];
        let same = |a, b| close(n(sample(a), "motion"), n(sample(b), "motion"));
        let grants = |t| i(sample(t), "grants");
        same("matched_paid", "matched_blind");
        for t in ["paid", "blind"] {
            let corrected = if t == "paid" {
                "matched_paid"
            } else {
                "matched_blind"
            };
            close(
                n(sample(t), "motion"),
                n(sample(corrected), "motion") + n(sample(corrected), "extra"),
            );
        }
        for (k, v) in sample("paid") {
            if *k != "case" {
                assert_eq!(sample("dump")[k], *v);
            }
        }
        assert_eq!(grants("aligned_paid"), 92);
        kept += usize::from(grants("matched_paid") > grants("matched_blind"));
    }
    assert_eq!(kept, 46);
    let continuation = load(p, "suffix");
    for block in table(&continuation).chunks_exact(128) {
        let start = map[&(i(&block[0], "history"), block[0]["case"])];
        let mut balance = n(start, "motion");
        let mut grants = 0;
        for (j, r) in block.iter().enumerate() {
            assert_eq!(i(r, "job"), j + 1);
            balance -= n(r, "bonds");
            close(balance / 32., n(r, "spent"));
            balance -= n(r, "spent");
            close(balance, n(r, "motion"));
            close(n(r, "common") / 31., n(r, "fee"));
            assert_eq!(yes(r, "pass"), n(r, "fee") >= 1. / 256.);
            grants += usize::from(yes(r, "pass"));
        }
        assert_eq!(grants, i(start, "grants"));
    }
    for r in table(&load(p, "prices")) {
        close(
            n(&r, "motion"),
            n(&r, "radiation") + n(&r, "withdrawn") + n(&r, "left"),
        );
        assert_eq!(i(&r, "symbols") == 32, yes(&r, "exact"));
        match r["case"] {
            "reference" => assert_eq!(r["grants"], map[&(i(&r, "history"), "paid")]["grants"]),
            "no_fee" => assert_eq!(r["grants"], map[&(i(&r, "history"), "blind")]["grants"]),
            "too_little" => assert!(!yes(&r, "exact")),
            _ => (),
        }
    }
}

fn signs(m: usize, j: usize) -> i32 {
    1 - 2 * ((m >> (j % 12)) & 1) as i32
}
fn moment(m: usize, p: usize, d: usize) -> i32 {
    (p..12)
        .step_by(2)
        .map(|j| signs(m, j) * if d == 12 { 1 } else { signs(m, j + d) })
        .sum()
}
fn twins(p: &Path) {
    let mut grants = BTreeMap::new();
    for r in table(&load(p, "plates")) {
        let m = bits(&r);
        assert!(m & 1 == 0 && yes(&r, "exact"));
        assert_eq!(i(&r, "reversed"), m.count_ones() as usize);
        for d in 1..=6 {
            assert_eq!(
                n(&r, &format!("a{d}")),
                f64::from(moment(m, 0, d) + moment(m, 1, d))
            );
        }
        assert!(grants.insert(m, i(&r, "grants")).is_none());
    }
    assert_eq!(grants.len(), 2048);
    let maximal: Vec<_> = grants
        .iter()
        .filter_map(|(&m, &v)| (v == 92).then_some(m))
        .collect();
    assert_eq!(maximal, [0, 0xaaa]);
    assert_eq!(
        (grants.values().min(), grants.values().max()),
        (Some(&10), Some(&92))
    );

    // Form independent groups by a full autocorrelation key. Remove
    // the dihedral orbit and complements before taking the widest pair.
    let mut chosen = BTreeMap::new();
    for group in ["all", "parity"] {
        let mut classes = BTreeMap::<Vec<i32>, Vec<usize>>::new();
        let mut best = (0, 0, 0);
        for &x in grants.keys() {
            let mut key = vec![];
            for d in 0..=12 {
                let (a, b) = (moment(x, 0, d), moment(x, 1, d));
                key.push(a + b);
                if group == "parity" {
                    key.push(a - b);
                }
            }
            let others = classes.entry(key).or_default();
            let mut orbit = BTreeSet::new();
            for m in [x, x.reverse_bits() >> (usize::BITS - 12)] {
                for j in 0..12 {
                    let y = ((m << j) | (m >> (12 - j))) & 4095;
                    orbit.insert(y);
                    orbit.insert(y ^ 4095);
                }
            }
            for &y in others.iter() {
                let gap = grants[&x].abs_diff(grants[&y]);
                if !orbit.contains(&y)
                    && (gap > best.0 || (gap == best.0 && (y, x) < (best.1, best.2)))
                {
                    best = (gap, y, x);
                }
            }
            others.push(x);
        }
        chosen.insert(group, (best.1, best.2));
    }
    assert_eq!(chosen["parity"], (214, 604));
    let mut other = [0; 3];
    for r in table(&load(p, "twins")).chunks_exact(2) {
        let (a, b) = (&r[0], &r[1]);
        assert_eq!((bits(a), bits(b)), chosen[a["pair"]]);
        for x in r {
            assert!(yes(x, "exact"));
            close(
                n(x, "motion"),
                n(x, "radiation") + n(x, "withdrawn") + n(x, "left"),
            );
            if x["case"] == "linear" {
                assert_eq!(i(x, "grants"), 92);
            }
        }
        if a["case"] == "live" {
            if i(a, "history") == 0 {
                for x in r {
                    assert_eq!(i(x, "grants"), grants[&bits(x)]);
                }
            } else if a["pair"] == "parity" {
                let (g, h) = (i(a, "grants"), i(b, "grants"));
                other[usize::from(g >= h) + usize::from(g > h)] += 1;
            }
        }
    }
    assert_eq!(other, [12, 7, 28]);
}

fn later(p: &Path) {
    let input = load(p, "ordering");
    let mut free = BTreeMap::new();
    for r in table(&input) {
        close(
            n(&r, "start") + n(&r, "incident"),
            n(&r, "emitted") + n(&r, "detector") + n(&r, "reflected") + n(&r, "motion"),
        );
        close(n(&r, "motion"), n(&r, "remaining") + n(&r, "light128"));
        close(n(&r, "incident"), 24. / 4096.);
        let at = i(&r, "first");
        if r["case"] == "warm" {
            let gap = i(&r, "gap");
            let name = r["order"];
            assert_eq!(
                (1..=16).contains(&at),
                matches!(name, "early" | "both_uneven") && gap >= 15
            );
            free.insert((gap, name), (at, i(&r, "grants")));
        }
    }
    let samples = load(p, "norms");
    let mut norms = BTreeMap::new();
    let mut first_visible = 0;
    for r in table(&samples) {
        let g = i(&r, "gap");
        let order = r["order"];
        let kind = r["case"];
        close(n(&r, "motion"), n(&r, "original") - n(&r, "removed"));
        close(n(&r, "motion"), n(&r, "light128") + n(&r, "left"));
        if kind == "raw" {
            assert_eq!(free[&(g, order)], (i(&r, "first"), i(&r, "grants")));
            first_visible += usize::from(yes(&r, "by16") && i(&r, "prior_first") == 0);
        }
        norms.insert((kind, g, order), r);
    }
    assert_eq!(first_visible, 16);
    for g in 1..=48 {
        for name in ["matched", "angles", "sizes", "uniform"] {
            let a = &norms[&(name, g, "early")];
            let b = &norms[&(name, g, "late")];
            close(n(a, "motion"), n(b, "motion"));
            let threshold = match name {
                "matched" => 15,
                "angles" => 18,
                "sizes" => 16,
                _ => 49,
            };
            assert_eq!(yes(a, "by16"), g >= threshold);
            assert!(!yes(b, "by16"));
        }
    }
    let mut read = [0; 17];
    for r in table(&load(p, "joint")) {
        let (g, d) = (i(&r, "gap"), i(&r, "delay"));
        let ord = r["order"];
        let flash = (1..=16).contains(&i(&r, "first"));
        close(
            n(&r, "motion"),
            n(&r, "left") + n(&r, "bonds") + n(&r, "attempts"),
        );
        assert_eq!(i(&r, "through128"), i(&r, "grants"));
        assert_eq!(flash, yes(&r, "by16"));
        assert_eq!(flash, n(&r, "peak16") >= 0.002619944988506);
        let raw = r["case"] == "raw";
        if d == 0 && raw {
            assert_eq!(i(&r, "grants"), free[&(g, ord)].1);
        }
        if ord == "late" {
            assert!(!flash);
        }
        if raw && ord == "early" {
            read[d] += usize::from(flash);
        }
        if matches!(ord, "early" | "late") {
            let z = &norms[&(r["case"], g, ord)];
            if d == 0 {
                assert_eq!(i(&r, "grants"), i(z, "grants"));
            }
            if d == 16 {
                assert_eq!(flash, yes(z, "by16"));
            }
        }
    }
    assert_eq!(
        read,
        [30, 30, 31, 31, 32, 32, 32, 33, 33, 33, 33, 34, 34, 34, 34, 34, 34]
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuse_drift() {
        let s =
            "case,mask,history,exact,first,motion,error\nlive,000000111111,0,true,3,1.2e-12,0e0\n";
        let check = |t: &str| compare_tables::table(compare, "sample", 1, s, t).is_ok();
        assert!(check(s));
        for (a, b) in [
            ("mask", "word"),
            ("live", "stale"),
            ("000000111111", "111111"),
            ("true", "false"),
            (",3,", ",4,"),
            ("1.2e-12", "2e-12"),
            ("1.2e-12", "inf"),
            ("1.2e-12", "NaN"),
            ("0e0", "1e-7"),
        ] {
            assert!(!check(&s.replace(a, b)));
        }
        assert!(!check(&format!("{s}{s}")));
    }
}
fn main() -> ExitCode {
    let status = compare_tables::check("wake", FILES, compare);
    if status == ExitCode::SUCCESS {
        let root = std::env::args_os().nth(1).unwrap();
        let p = Path::new(&root);
        motion(p);
        optical(p);
        open_ports(p);
        ledgers(p);
        bills(p);
        twins(p);
        later(p);
        println!("Independent checks passed.");
    }
    status
}
