#![forbid(unsafe_code)]
//! Independent checks on 34 archived tables. Run from the repository root.
//! A replay must also match the entire CSV archive, including failure rows.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
const W: f64 = 17. / 16.;
const FILES: &[(&str, usize, usize)] = &[
    ("bounds", 204, 20),
    ("breaks", 88, 11),
    ("census", 192, 16),
    ("chances", 8, 12),
    ("closed", 64, 14),
    ("collector", 910, 21),
    ("company", 20, 11),
    ("crossings", 672, 28),
    ("cycles", 576, 18),
    ("dark", 220, 13),
    ("delayed", 65, 7),
    ("drift", 39, 17),
    ("early", 16, 15),
    ("events", 72, 10),
    ("exchange", 14, 16),
    ("faint", 14, 7),
    ("five", 1875, 12),
    ("focus", 5, 8),
    ("gas", 4608, 20),
    ("loads", 72, 18),
    ("names", 192, 7),
    ("paths", 4, 6),
    ("prices", 65, 9),
    ("processes", 30, 14),
    ("questions", 97, 13),
    ("renewals", 8, 14),
    ("report", 2145, 19),
    ("selection", 4, 4),
    ("tide", 148, 22),
    ("tolerance", 663, 16),
    ("trace", 768, 17),
    ("transfer", 84, 16),
    ("trials", 72, 16),
    ("vanishing", 54, 18),
];

struct Table {
    header: Vec<String>,
    data: Vec<Vec<String>>,
}
#[derive(Clone, Copy)]
struct Row<'a> {
    keys: &'a [String],
    cells: &'a [String],
}
impl<'a> Row<'a> {
    fn s(self, k: &str) -> &'a str {
        &self.cells[self.keys.iter().position(|x| x == k).unwrap()]
    }
    fn n(self, k: &str) -> u64 {
        self.s(k).parse().unwrap()
    }
    fn f(self, k: &str) -> f64 {
        self.s(k).parse().unwrap()
    }
    fn sum(self, ks: &str) -> f64 {
        ks.split_whitespace().map(|k| self.f(k)).sum()
    }
    fn light(self) -> [f64; 4] {
        ["a", "b", "c", "d"].map(|s| self.f(s))
    }
}
impl Table {
    fn rows(&self) -> impl Iterator<Item = Row<'_>> {
        self.data.iter().map(|cells| Row {
            keys: &self.header,
            cells,
        })
    }
}
type Book = BTreeMap<&'static str, Table>;
fn read(dir: &Path, compare: bool) -> Book {
    let names: BTreeSet<_> = fs::read_dir(dir)
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .filter(|x| x.ends_with(".csv"))
        .collect();
    assert_eq!(
        names,
        FILES
            .iter()
            .map(|(file, ..)| format!("{file}.csv"))
            .collect()
    );
    let mut book = Book::new();
    for &(name, count, width) in FILES {
        let path = dir.join(format!("{name}.csv"));
        let raw = fs::read_to_string(&path).unwrap();
        if compare {
            let original = fs::read_to_string(format!("docs/landfall/{name}.csv")).unwrap();
            if raw != original {
                let same = raw
                    .lines()
                    .zip(original.lines())
                    .take_while(|(a, b)| a == b)
                    .count();
                panic!("{name} differs after {same} equal lines");
            }
        }
        assert!(raw.ends_with('\n'));
        let mut lines = raw.lines().map(|line| {
            let cells = line.split(',').map(str::to_string).collect::<Vec<_>>();
            assert_eq!(cells.len(), width, "{name}");
            for x in &cells {
                assert!(
                    !x.is_empty()
                        && x.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"_.+-".contains(&c))
                );
                if let Ok(value) = x.parse::<f64>() {
                    assert!(value.is_finite());
                }
            }
            cells
        });
        let header = lines.next().unwrap();
        assert_eq!(header.iter().collect::<BTreeSet<_>>().len(), width);
        let data: Vec<_> = lines.collect();
        assert_eq!(data.len(), count, "{name}");
        book.insert(name, Table { header, data });
    }
    book
}
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 5e-11 * (1. + x.abs()), "{x} vs {y}");
}
fn yes(t: bool) -> u64 {
    u64::from(t)
}
fn power(x: [f64; 4]) -> f64 {
    x.iter().map(|u| u * u).sum()
}

// Reconstruct the optical outputs from the four inputs directly.
// In these tables the velocities are far from the comparison boundary.
fn reflect(x: [f64; 4]) -> [f64; 4] {
    std::array::from_fn(|i| (x[(i + 1) % 4] + x[(i + 2) % 4] + x[(i + 3) % 4] - x[i]) / 2.)
}
fn full(y: f64) -> bool {
    let v = y.abs();
    v > W.sqrt() && (v - W.sqrt()).powi(2) * (v * v - W) >= v * v * W
}
fn tally(x: [f64; 4]) -> [u64; 3] {
    let v = reflect(x);
    [
        v.iter().filter(|&&a| a >= W.sqrt()).count() as u64,
        v.iter().filter(|&&a| a <= -W.sqrt()).count() as u64,
        v.iter().filter(|&&a| full(a)).count() as u64,
    ]
}

fn prepared(t: &Book) {
    let rows = t["events"].rows().collect::<Vec<_>>();
    let mut paid = 0.;
    for event in rows.chunks_exact(4) {
        let x = std::array::from_fn(|k| event[k].f("incoming"));
        let y = reflect(x);
        for (j, r) in event.iter().enumerate() {
            assert_eq!(r.n("port"), j as u64);
            near(r.f("speed"), y[j]);
            near(y[j].powi(2), r.f("outgoing").powi(2) + r.f("work"));
            assert_eq!(r.n("body"), yes(full(y[j])));
            near(r.f("work"), W * yes(y[j] * y[j] >= W) as f64);
            paid += r.f("work");
        }
    }
    near(paid, 6. * W);
    for j in 0..4 {
        assert_eq!(rows[j].cells[2..], rows[68 + j].cells[2..]);
    }

    let mut matched = [0; 4];
    let mut donors = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    for r in t["crossings"].rows() {
        near(r.f("input"), r.sum("work catch exit"));
        near(r.f("all_acts") * W, r.f("work"));
        let x = ["probe", "a", "b", "c"].map(|k| r.f(k));
        assert_eq!(r.n("exact"), yes(x == [-1.5, 1., 1., 1.]));
        assert_eq!(r.n("environment"), yes(x[1..] == [1.; 3]));
        let [p, m, b] = tally(x);
        assert_eq!([r.n("acts"), r.n("bodies")], [p + m, b]);
        if r.s("route") != "crossed" || r.s("question") != "formed" {
            continue;
        }
        let a = ["a_from", "b_from", "c_from"].map(|k| r.n(k));
        assert_eq!(a.into_iter().collect::<BTreeSet<_>>().len(), 3);
        if r.s("cut") == "none" {
            for j in 0..3 {
                assert!(donors[j].insert(a[j]));
            }
            assert_eq!(r.n("copies"), 7);
            assert_eq!(r.n("meetings"), 126);
            assert_eq!(r.n("all_acts"), 42);
            matched[0] += 1;
        }
        let erased = match r.s("cut") {
            "turning" => Some(0),
            "near_one" => Some(1),
            "near_two" => Some(2),
            "near_three" => Some(3),
            "far" => Some(4),
            "five" => Some(5),
            "six" => Some(6),
            _ => None,
        };
        if let Some(offset) = erased {
            let hit = a.contains(&((r.n("pair") + offset) % 7));
            assert_eq!(r.n("body"), yes(!hit));
            matched[1] += yes(hit);
            if offset == 0 {
                matched[2] += yes(hit);
            }
        }
        if r.s("cut") == "one_side" {
            assert_eq!([r.n("environment"), r.n("body"), r.n("stroke")], [1, 0, 1]);
            matched[3] += 1;
        }
    }
    assert_eq!(matched, [7, 21, 1, 7]);
    for route in ["parallel", "doubled", "crossed"] {
        let mut count = 0;
        for r in t["names"].rows().filter(|r| r.s("route") == route) {
            count += r.n("pairings");
            assert_eq!([r.n("exact"), r.n("paid"), r.n("turns")], [7; 3]);
        }
        assert_eq!(count, 5040);
    }
    for r in t["cycles"].rows() {
        near(r.f("source"), r.sum("work catch released flying"));
        if r.s("material") == "reference" && r.n("loss_ppm") == 0 {
            assert_eq!(r.n("exact"), 1);
        }
    }
    for r in t["exchange"].rows() {
        near(r.f("input"), r.sum("work catch exit"));
        let x = ["probe", "a", "b", "c"].map(|k| r.f(k));
        assert_eq!(tally(x), [r.n("positive"), r.n("negative"), r.n("turns")]);
    }
}

fn counts(t: &Book) {
    let mut totals = [0; 3];
    for r in t["focus"].rows() {
        let n = r.n("placements");
        assert_eq!(r.sum("minus minus_half zero plus_half plus"), 16.);
        assert_eq!(r.n("triples"), n * 560);
        totals[0] += n;
        totals[1] += r.n("triples");
        totals[2] += r.n("unit_triples");
    }
    assert_eq!(totals, [8008, 4484480, 1024]);
    let mut outcomes = [0; 5];
    for r in t["census"].rows() {
        let x = ["probe", "a", "b", "c"].map(|k| r.f(k));
        let [p, m, b] = tally(x);
        assert_eq!([p, m, b], [r.n("positive"), r.n("negative"), r.n("turns")]);
        near(5.25 + x[0] * x[0], W + r.sum("work release"));
        if r.f("history") == 1. && x[0] == -1.5 {
            for (n, k) in outcomes
                .iter_mut()
                .zip([1, yes(p > 0), b, r.n("exact"), yes(p + m > 1)])
            {
                *n += k * r.n("multiplicity");
            }
        }
    }
    assert_eq!(outcomes, [4484480, 1452736, 1024, 1024, 641472]);
    for r in t["questions"].rows() {
        assert_eq!(
            [r.n("types"), r.n("total"), r.n("desired")],
            [32, 4484480, 1024]
        );
        if r.n("matching_types") > 0 {
            assert!(r.n("matching_types") > 1);
        }
    }
    let mut equal = 0;
    for r in t["gas"].rows() {
        near(r.f("entering") + r.f("probe").powi(2), r.sum("work exit"));
        assert_eq!(r.sum("turns exact near"), 0.);
        equal += r.n("twin_meetings");
    }
    assert_eq!(equal, 233472);
    for r in t["early"].rows() {
        let n = r.n("fronts");
        let k = n * (n - 1) * (n - 2) * (n - 3) / 24;
        assert_eq!(r.n("paths"), k.pow(r.n("meeting") as u32));
        let want = if r.n("meeting") == 4 {
            720 * 175 * 16
        } else {
            0
        };
        for field in ["turn", "exact", "lower", "positive"] {
            assert_eq!(r.n(field), want);
        }
        assert!(r.f("miss_ceiling") < 2.16);
        assert!(r.f("closest_checked_crest") > 0.0004);
        assert_eq!(r.n("after_work"), 0);
    }
    // Rate of a favourable path via coefficients of product(1+E_i t).
    for n in [17, 29] {
        let mut p = 1.;
        for r in t["chances"].rows().filter(|r| r.n("initial") == n) {
            let j = r.n("step") as usize - 1;
            let mut z = [1., 0., 0., 0., 0.];
            for (count, w) in [
                (16 - 4 * j, 0.25),
                (j, 1.),
                (1, 2.25),
                (n as usize - 17, 1. / 64.),
            ] {
                for _ in 0..count {
                    for k in (1..5).rev() {
                        z[k] += w * z[k - 1];
                    }
                }
            }
            p *= [720., 175., 16., 1.][j] * (if j == 3 { 2.25 } else { 1. / 256. }) / z[4];
            near(r.f("rate"), z[4]);
            near(r.f("cumulative") / p, 1.);
        }
    }
}

fn readings(t: &Book) {
    for r in t["report"].rows() {
        near(r.f("source"), r.sum("first_work second_work exit flying"));
        let price = r.f("price");
        near(price, r.f("units") / 64.);
        assert_eq!(r.n("read"), r.n("body") * yes(price > 0.));
        if r.n("cycle") == 1 {
            let v = 0.75 * (4. - price).sqrt() + 0.75;
            assert_eq!(r.n("alias_equal"), 1);
            assert_eq!(r.n("body"), yes(full(v)));
            assert_eq!(r.n("exact"), yes(price == 0.));
            assert_eq!(r.n("act"), 1);
        }
    }
    for r in t["prices"].rows() {
        let u = r.n("units");
        assert_eq!(r.n("gas_exact"), yes(u == 0));
        assert_eq!(r.n("first_change"), 3 * yes(u >= 14));
        assert_eq!(r.n("gas_turn"), yes(u < 14));
        assert_eq!(r.n("folded_turn"), yes(u < 18));
        assert_eq!(r.n("collector_acts"), yes(u < 29));
    }
    let prefix = t["selection"]
        .rows()
        .map(|r| r.n("matched"))
        .collect::<Vec<_>>();
    assert_eq!(prefix, [28687, 756, 1, 1]);
    for r in t["trace"].rows() {
        near(6.4375 - r.f("units") / 64., r.sum("paid energy"));
        assert_eq!(r.n("alias_equal"), 1);
        assert_eq!(
            r.n("exact"),
            yes(r.n("seed") == 327661 && r.n("units") == 0 && r.n("step") == 4)
        );
        let [p, m, b] = tally(r.light());
        assert_eq!([r.n("positive"), r.n("negative"), r.n("turns")], [p, m, b]);
    }
    let mut starts = Vec::new();
    for r in t["processes"].rows() {
        let x = r.light();
        let y = ["out_a", "out_b", "out_c", "out_d"].map(|key| r.f(key));
        near(power(x), power(y) + r.f("work"));
        let [p, m, b] = tally(x);
        if r.n("units") == 0 {
            assert_eq!([r.n("settle"), r.n("decline")], [p, m]);
        } else {
            assert_eq!(r.n("settle") + r.n("decline"), b);
        }
        if r.s("past") == "born" {
            starts.push(&r.cells[1..]);
        }
        if r.s("past") == "apart" {
            assert_eq!(starts.remove(0), &r.cells[1..]);
        }
    }
    assert!(starts.is_empty());
}

fn device(t: &Book) {
    for r in t["bounds"].rows() {
        near(r.f("energy"), r.f("carrier_energy") + r.f("q").powi(2));
        if r.n("silent") == 1 {
            assert_eq!(r.n("aligned_acts"), 0);
        }
        if r.n("respond") == 1 {
            assert_eq!(r.n("opposed_positive"), r.n("triples"));
        }
        if r.n("one_at_most") == 1 {
            assert!(r.f("energy_ceiling") < 2. * W);
        }
    }
    for r in t["loads"].rows() {
        assert!(r.f("max_error") < 1e-10);
        if matches!(r.s("case"), "four" | "seven" | "uneven") {
            assert_eq!(r.sum("changed_runs premature_runs"), 0.);
        }
        if r.n("pause") == 0 && r.s("case") == "one_zero" && r.f("probe") == 1. {
            assert_eq!(r.n("positive"), 256);
        }
    }
    let events = t["breaks"].rows().collect::<Vec<_>>();
    for event in events.chunks_exact(4) {
        let x = std::array::from_fn(|i| event[i].f("input"));
        for (r, y) in event.iter().zip(reflect(x)) {
            near(r.f("speed"), y);
            near(y * y, r.f("light").powi(2) + r.f("work"));
            near(
                r.sum("cumulative remaining"),
                match r.s("case") {
                    "ideal" | "prepared" => 2.28,
                    _ => 1.64,
                },
            );
            if r.s("case") == "void" && r.n("step") == 2 {
                near(r.f("cumulative"), W);
            }
            if r.s("case") == "absent" {
                near(r.f("cumulative"), 0.);
            }
        }
    }
    for r in t["paths"].rows() {
        assert_eq!(r.n("paths"), 126_u64.pow(r.n("after_first") as u32));
        assert_eq!(r.n("second"), 13500 * yes(r.n("after_first") == 4));
        assert_eq!(r.n("positive"), r.n("second"));
    }
    for r in t["faint"].rows() {
        let a = r.f("extra");
        near(r.f("speed"), 1.05 - a / 2.);
        near(r.f("energy"), 1.64 + a * a);
        assert_eq!(
            r.f("paid_prefix") > 0.,
            a != 0. && (1.05 - a / 2.).powi(2) > W
        );
    }
    for r in t["drift"].rows() {
        near(r.f("total_work"), r.sum("prior_acts positive negative") * W);
        if r.n("pause") == 0 && r.s("case") == "eight" && r.f("probe") == -1. {
            assert_eq!(r.n("repeats"), 233);
        }
        if r.s("case") == "vacant" {
            assert_eq!(r.n("silent"), 256);
        }
    }
    for r in t["collector"].rows() {
        near(
            r.f("source"),
            r.sum("first report captured admitted outside"),
        );
        if r.s("case") == "all" {
            near(r.f("outside"), 0.);
        }
        if r.s("case") == "collect" {
            let a = (4. - r.f("price")).sqrt() * 3. / 16.;
            near(r.f("admitted"), 4. * a * a);
            near(r.f("opposed_peak"), (3. * a + 1.) / 2.);
        }
    }
    for r in t["transfer"].rows() {
        near(
            r.sum("silent one_positive one_negative repeats"),
            r.f("seeds"),
        );
        if r.s("case") == "all" && r.n("pause") == 0 && r.f("price") == 0. {
            assert_eq!(r.n("repeats"), 128);
        }
        assert!(r.f("max_error") < 1e-10);
    }
    for r in t["delayed"].rows() {
        near(r.sum("first second third fourth none"), 1.);
        if r.n("units") >= 29 {
            assert_eq!(r.sum("first second third"), 0.);
            assert!(r.f("fourth") > 0.);
        }
    }
}

fn closed(t: &Book) {
    for r in t["closed"].rows() {
        let k = r.n("step");
        near(r.sum("remaining cumulative"), 7.015 + yes(k >= 9) as f64);
        let [p, m, b] = tally(r.light());
        assert_eq!([p, m, b], [r.n("positive"), r.n("negative"), r.n("turns")]);
        if k == 8 || k == 16 {
            near(
                r.f("cumulative"),
                W * (6. + yes(k == 16 && r.f("sign") != r.f("flash")) as f64),
            );
        }
    }
    for r in t["trials"].rows() {
        if r.n("pause") >= 4 && matches!(r.s("case"), "four" | "rounded") {
            assert_eq!(r.n("both_and_turn"), 128);
        }
        if r.s("case") == "five" && r.n("pause") == 4 {
            assert_eq!([r.n("passed"), r.n("prior_turn_runs")], [29, 0]);
        }
        assert!(r.f("max_error") < 1e-10);
    }
    for r in t["tolerance"].rows() {
        if r.n("certified") == 1 {
            assert_eq!(r.n("passed"), 1);
        }
        if r.s("variation") == "rounded" {
            assert_eq!(r.n("certified"), yes(r.f("scale") <= 1. / 64.));
        }
    }
    for (key, n, target) in [
        ("added", 2, 7.24732510852336e-7),
        ("held", 1, 0.012214882889501757),
        ("change", 1, 0.000960915911558641),
    ] {
        let mut total = 0.;
        let mut qualified = 0.;
        let mut paths = BTreeSet::new();
        let mut success = 0;
        for r in t["five"].rows().filter(|r| r.s("case") == key) {
            assert!(paths.insert(r.s("route")));
            total += r.f("probability");
            near(7.175, W * r.f("acts") + r.f("total") - 1.);
            let valid = r.f("least") > 0.
                && r.f("aligned") < W.sqrt()
                && r.f("opposed") >= W.sqrt()
                && r.f("total") < 2. * W;
            assert_eq!(yes(valid), r.n("certified"));
            if valid && r.n("turns") > 0 {
                success += 1;
                qualified += r.f("probability");
                if key == "change" {
                    assert_eq!(r.s("route"), "p1001");
                    assert_eq!((r.n("changes"), r.n("uncertain")), (3, 0));
                }
            }
        }
        assert_eq!((paths.len(), success), (625, n));
        near(qualified / target, 1.);
        near(total, 1.);
    }
    let mut held = BTreeSet::new();
    let mut work = [0; 3];
    for r in t["company"].rows() {
        let i = match r.s("case") {
            "prepare" => {
                assert!(held.insert(r.s("held")));
                0
            }
            "same" => 1,
            "opposed" => 2,
            _ => panic!(),
        };
        work[i] += r.n("acts");
        near(
            r.f("remaining") + W * work[i] as f64,
            if i == 0 { 7.175 } else { 1.8 },
        );
        assert_eq!(r.n("seed"), 873);
    }
    assert_eq!(work, [6, 0, 1]);
}

// Rebuild each gas with the archived intervention. Form the fourth
// elementary symmetric sum independently of the laboratory's loops.
fn weight(field: &[f64]) -> f64 {
    let mut z = [1., 0., 0., 0., 0.];
    for &v in field {
        for k in (1..=4).rev() {
            z[k] += v * v * z[k - 1];
        }
    }
    z[4]
}

fn recurrence(t: &Book) {
    let mut histories = BTreeSet::new();
    let mut total = 0.;
    for i in 0..17 {
        let pulse = i < 16;
        let mut field = if pulse {
            vec![1.; 3]
        } else {
            vec![-2., 0.5, 1.]
        };
        let start = field.clone();
        let mut signature = vec![];
        let (mut p, mut work, mut turns, mut dose) = (1., 0., 0, 0.);
        let rows = t["tide"].rows().filter(|r| {
            r.s("case") == if pulse { "pulse" } else { "pair" } && r.n("route") == i % 16
        });
        for (j, r) in rows.enumerate() {
            assert_eq!(j as u64 + 1, r.n("step"));
            let supply = if !pulse {
                vec![[1., 0.25, -1., -0.25][j]]
            } else if j == 0 {
                vec![-1.5, 0.25, 0.25, 0.5, 0.75]
            } else {
                vec![]
            };
            for v in supply {
                dose += v * v;
                field.push(v);
            }
            assert_eq!(field.len() as u64, r.n("before"));
            let mut fraction = 1. / weight(&field);
            let x = r.light();
            assert!(x.windows(2).all(|s| s[0] <= s[1]));
            signature.push(x.map(f64::to_bits));
            let mut same = 1.;
            for (k, &v) in x.iter().enumerate() {
                let count = field.iter().filter(|&&a| a == v).count();
                same = if k > 0 && x[k - 1] == v {
                    same + 1.
                } else {
                    1.
                };
                fraction *= count as f64 * v * v / same;
                field.remove(field.iter().position(|&a| a == v).unwrap());
            }
            p *= fraction;
            near(fraction / r.f("conditional"), 1.);
            near(p / r.f("cumulative"), 1.);
            let [pos, neg, b] = tally(x);
            assert_eq!(
                [pos, neg, b],
                [r.n("positive"), r.n("negative"), r.n("turns")]
            );
            turns += b;
            work += (pos + neg) as f64 * W;
            for (v, k) in reflect(x)
                .into_iter()
                .zip(["out_a", "out_b", "out_c", "out_d"])
            {
                let y = r.f(k);
                assert_eq!(v * v, y * y + if v * v >= W { W } else { 0. });
                assert!(y * v >= 0.);
                if y != 0. {
                    field.push(y);
                }
            }
            field.sort_unstable_by(f64::total_cmp);
            assert_eq!(field.len() as u64, r.n("moving"));
            assert_eq!(r.n("home"), yes(field == start));
            assert_eq!(r.f("work"), work);
            assert_eq!(r.f("source"), dose);
            assert_eq!(r.f("remaining"), field.iter().map(|v| v * v).sum::<f64>());
        }
        assert_eq!(start, field);
        assert_eq!(work, dose);
        assert_eq!(turns, if pulse { 1 } else { 2 });
        assert_eq!(signature.len(), if pulse { 9 } else { 4 });
        if pulse {
            total += p;
            assert_eq!(signature[0], [-1.5f64, 1., 1., 1.].map(f64::to_bits));
            assert!(histories.insert(signature));
        } else {
            near(p * 1661521. / 81., 1.);
        }
    }
    near(total / 6.819852538867626e-23, 1.);

    for r in t["renewals"].rows() {
        assert_eq!(r.n("seeds"), 65536);
        assert_eq!(r.n("home"), r.n("home_turn"));
        let whole = r.s("case") == "pair" && r.s("test") == "whole";
        assert_eq!(r.n("home"), 3 * yes(whole));
        let n = t["dark"]
            .rows()
            .filter(|s| s.s("test") == r.s("test") && s.n("step") == 4)
            .count();
        if r.s("case") == "pair" {
            assert_eq!(r.n("matching_turns"), n as u64);
        }
    }
    for set in t["dark"].rows().collect::<Vec<_>>().chunks_exact(20) {
        let (mut paid, mut extra) = (0., 0);
        for (j, r) in set.iter().enumerate() {
            assert_eq!(r.s("test"), set[0].s("test"));
            assert_eq!(r.n("seed"), set[0].n("seed"));
            assert_eq!(r.n("step"), j as u64 + 1);
            let work = r.n("positive") + r.n("negative");
            paid += work as f64 * W + r.f("reported") / 64.;
            near(paid, r.f("paid"));
            near(5.25 + r.f("source"), paid + r.f("remaining"));
            if j >= 4 {
                extra += work;
            }
        }
        assert_eq!(extra, if set[0].s("test") == "whole" { 0 } else { 4 });
    }
    for r in t["vanishing"].rows() {
        let k = r.n("exponent");
        let f = if k == 0 { 0. } else { 2f64.powi(-(k as i32)) };
        assert_eq!(f, r.f("fee"));
        let small = f / (4. * (2. + (4. - f).sqrt()));
        assert_eq!(r.f("ideal_faint"), small);
        let active = (4..=51).contains(&k);
        assert_eq!(r.n("home"), yes(!active));
        assert_eq!(r.n("moving"), if active { 5 } else { 3 });
        assert_eq!(r.n("after_acts"), 4 * yes(active));
        let field = ["first", "second", "third", "fourth", "fifth"].map(|k| r.f(k));
        if active {
            assert_eq!(field[1], field[2]);
            assert!((field[1] + small).abs() < 2e-16);
            near(weight(&field) / r.f("weight"), 1.);
            assert!(r.f("two_acts") > 0.99999);
        } else {
            assert_eq!(field, [-2., 0.5, 1., 0., 0.]);
            assert_eq!(r.f("weight"), 0.);
        }
    }
}

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    assert!(args.len() <= 1, "usage: check_landfall [fresh-directory]");
    let dir = args.first().map_or(Path::new("docs/landfall"), Path::new);
    if !args.is_empty() {
        assert_ne!(
            dir.canonicalize().unwrap(),
            Path::new("docs/landfall").canonicalize().unwrap()
        );
    }
    let book = read(dir, !args.is_empty());
    prepared(&book);
    counts(&book);
    readings(&book);
    device(&book);
    closed(&book);
    recurrence(&book);
    println!(
        "Landfall checked {} tables and {} rows. Replay compared = {}",
        book.len(),
        book.values().map(|v| v.data.len()).sum::<usize>(),
        !args.is_empty()
    );
}
