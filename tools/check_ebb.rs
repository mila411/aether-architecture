#![forbid(unsafe_code)]
//! Independent checks on 35 archived tables. Run from the repository root.
//! A replay must also match the entire CSV archive, including failure rows.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
const FILES:&[(&str,usize,&str)]=&[
("visits",7,"stage,time,arcs,shocks,energy,rate,next,loss"),
("shapes",44,"status,peak,last,arcs,changes,cases,first"),
("controls",192,"representation,cut,reflect,drift,knots,arcs,focus,first_receipt,ticks,jobs,work"),
("ripple",6,"repetitions,height,energy,first,shocks,power,first_yield,work"),
("action",143,"shape,time,probes,shocks,max_error,rms_error"),
("budgets",143,"shape,time,period,shocks,largest,maximum,motion,ceiling"),
("stillness",17,"exponent,amplitude,energy,focus,arrival,before,after,direct_before,direct_after,translation_first,translation_shocks"),
("forks",113,"sign,exponent,requested,realised,energy,focus,absolute_speed,merger,gap_before,gap_after,remaining,held_work,ticks,first_tick,last_tick,work,first_work"),
("contact",153,"exponent,step,price,merge,pre_gap,post_surplus,due,paid"),
("critical",109,"sign,exponent,amplitude,focus,capacity,paid,first,unused"),
("prefix",15,"price,common_strokes,last_tick,tie_work,late_work,first_work"),
("price",1542,"bias,join,share,ticks,last_tick,work,first_work,clock_left,work_left,spilled,loss"),
("questions",49,"past,probe,old_energy,alone,cross,source,total,paid,first,unused"),
("processes",40,"preparation,rule,input,actions,copies,originals,duplicates"),
("edge",3,"drift,patterns,unresolved,one,missed,at_limit,above_limit,errors"),
("scales",208,"profile,levels,energy,omitted,status,changes,first,last,shocks,work"),
("tails",76,"profile,stress,first,last,work,heat,peak,finite_first,finite_last,finite_work,unresolved_energy"),
("fray",84,"profile,levels,tilt,energy,status,first,peak,final,work"),
("exposure",328,"time,active,power,work,ratio"),
("strokes",12,"price,count,first,last,spent,unspent"),
("separation",50,"gap,first,merge,peak,energy,clipped,on,off,work,heat"),
("spectrum",28,"knots,profile,energy,clipped,fold,peak,on,off,work,heat"),
("smooth",1,"stress,peak_angle,peak,left,right,on,off,work,energy"),
("memory",100,"age,sign,old,fresh,cross,energy,peak,on,off,work,heat"),
("phase",65,"shift,turns,energy,clipped,peak,on,off,work,heat,tail_heat,full,last_change,shocks"),
("corners",128,"shift,bits,mean,corner,offset,observed,predicted,peak,work,shocks"),
("stress",64,"stress,minus_work,plus_work,minus_clipped,plus_clipped"),
("order",84,"drawing,parts,stress,energy,first_fold,clipped,work,heat,first_yield,last_yield,ticks,jobs"),
("gauge",56,"exponent,bias,held_span,later_span,onset,work,heat,fixed_price"),
("slip",816,"exponent,leak,merge,pooled,lost,available,highest,first"),
("span",96,"shape,scale,material,first,work,heat"),
("window",450,"exponent,bias,x,energy,before,after,quiet,late,direct,forward,raw_before,raw_after,status"),
("union",18,"time,parts_a,parts_b,energy_a,energy_b,shocks_a,shocks_b,exact,probes,forward,direct,error"),
("stamps",40,"launch,stress,price,energy,peak,turns,work,strokes,first,last,paid,released,heat"),
("receipts",8,"launch,price,live,late,again,from_start,from_cut"),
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
    fn maybe(self, key: &str) -> Option<f64> {
        (self.s(key) != "none").then(|| self.f(key))
    }
    fn check(self, k: &str, expected: Option<f64>) {
        match (self.maybe(k), expected) {
            (None, None) => {}
            (Some(x), Some(y)) => rel(x, y),
            _ => panic!("wrong {k} in {:?}", self.cells),
        }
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
    for &(name, count, expected) in FILES {
        let width = expected.split(',').count();
        let path = dir.join(format!("{name}.csv"));
        let raw = fs::read_to_string(&path).unwrap();
        if compare {
            let original = fs::read_to_string(format!("docs/ebb/{name}.csv")).unwrap();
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
        assert_eq!(header.join(","), expected);
        assert_eq!(header.iter().collect::<BTreeSet<_>>().len(), width);
        let data: Vec<_> = lines.collect();
        assert_eq!(data.len(), count, "{name}");
        book.insert(name, Table { header, data });
    }
    book
}

// Relative for very small work and very large dates. The absolute
// tolerance in near is only for cancellation in order-one accounts.
fn rel(a: f64, b: f64) {
    assert!(a == b || (a - b).abs() <= 2e-10 * b.abs(), "{a} vs {b}");
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 2e-10 * (1. + b.abs()), "{a} vs {b}");
}

// Count components of the minimum set directly in the original
// eight equal intervals. Integer heights here never approach overflow.
fn census() -> [u64; 5] {
    let mut totals = [0; 5];
    for mut n in 0..6561 {
        let v: [i64; 8] = std::array::from_fn(|_| {
            let d = (n % 3) - 1;
            n /= 3;
            d
        });
        let a = v.map(|x| 8 * x - v.iter().sum::<i64>());
        let mut y = 0;
        let mut troughs = vec![];
        for i in 0..8 {
            let (x, z) = (a[i], a[(i + 1) % 8]);
            if x <= 0 && z > 0 {
                troughs.push((y * (z - x) - x * x, z - x));
            }
            y += x + z;
        }
        assert_eq!(y, 0);
        let count = troughs
            .iter()
            .filter(|&&(p, q)| troughs.iter().all(|&(m, d)| p * d <= m * q))
            .count();
        totals[count] += 1;
    }
    totals
}

fn launches(b: &Book) {
    let mut counts = [0; 5];
    for x in b["shapes"].rows() {
        assert_eq!(x.s("status"), "resolved");
        counts[x.n("last") as usize] += x.n("cases");
        assert!(x.n("peak") >= x.n("last") && x.n("first") < 6561);
    }
    assert_eq!(counts, census());
    let mut e = 4.5;
    let mut t = Some(0.);
    for (i, x) in b["visits"].rows().enumerate() {
        assert_eq!(x.n("stage"), i as u64);
        assert_eq!(x.n("shocks"), [0, 1, 2, 3, 2, 2, 1][i]);
        rel(x.f("time"), t.unwrap());
        near(x.f("energy"), e);
        e -= x.f("loss");
        t = x.maybe("next");
    }
    assert!(t.is_none());
    near(e, 0.);
    let base = b["controls"].rows().next().unwrap();
    for x in b["controls"].rows() {
        assert_eq!((x.n("arcs"), x.n("ticks"), x.n("jobs")), (8, 8, 2));
        rel(x.f("focus"), 3. / 16.);
        for k in ["work", "first_receipt"] {
            rel(x.f(k), base.f(k));
        }
    }
    for x in b["ripple"].rows() {
        let n = x.f("repetitions");
        let a = 1. / n.sqrt();
        rel(x.f("height"), a);
        rel(x.f("energy"), 1. / n);
        rel(x.f("first"), 1.5 * a);
        rel(x.f("shocks"), n);
        rel(x.f("power"), 2. * a / 3.);
        x.check("first_yield", (a > 0.125).then_some(1.5 * a));
        rel(x.f("work"), tooth(6., a, 0.25));
    }
    for x in b["budgets"].rows() {
        let t = x.f("time");
        let l = x.f("period");
        rel(x.f("maximum"), l / t);
        rel(x.f("ceiling"), l.powi(3) / (24. * t * t));
        assert!(x.f("motion") >= 0. && x.f("motion") <= x.f("ceiling") * (1. + 1e-8));
        assert!(x.f("largest") <= x.f("maximum") * (1. + 1e-8));
    }
    let mut probes = 0;
    for x in b["action"].rows() {
        probes += x.n("probes");
        assert!(x.f("max_error") < 1e-10 && x.f("rms_error") <= x.f("max_error"));
    }
    assert_eq!(probes, 27599);
    for x in b["stillness"].rows() {
        let a = 2f64.powi(-(x.n("exponent") as i32));
        rel(x.f("amplitude"), a);
        rel(x.f("energy"), a * a / 3.);
        rel(x.f("focus"), 1. / a);
        rel(x.f("arrival"), 7. / a);
        assert_eq!(x.f("before"), 0.);
        assert!(x.f("direct_before").abs() < 1e-13 * a);
        for k in ["after", "direct_after"] {
            rel(x.f(k), 4. * a / 8.5);
        }
        assert_eq!(
            (x.n("translation_first"), x.n("translation_shocks")),
            (2, 0)
        );
    }
}

fn clocks(b: &Book) {
    let mut keys = BTreeSet::new();
    for x in b["forks"].rows() {
        let k = x.n("exponent");
        let s = x.f("sign");
        assert!(keys.insert((k, x.s("sign"))));
        let d = s * 2f64.powi(-(k as i32));
        rel(x.f("requested"), d);
        let r = if k <= 51 { d } else { 0. };
        rel(x.f("realised"), r);
        rel(x.f("energy"), 2.25 + 0.75 * r * r);
        rel(x.f("focus"), 0.5);
        rel(x.f("absolute_speed"), r.abs() / 2.);
        let meet = (r != 0.).then(|| 3. / r.abs() - 0.5);
        x.check("merger", meet);
        x.check("first_work", meet);
        x.check("gap_before", meet.map(|_| r.abs()));
        x.check("gap_after", meet.map(|_| 2. * r.abs()));
        x.check("remaining", meet.map(|_| r * r));
        assert_eq!(x.n("work"), u64::from(r != 0.));
        rel(x.f("first_tick"), 3. / 5f64.sqrt() - 0.5);
        rel(x.f("held_work"), 1.125 - r * r / 8.);
        if r.abs() < 1. {
            rel(x.f("last_tick"), 2.5);
            assert_eq!(x.n("ticks"), 4);
        } else {
            assert_eq!(x.n("ticks"), 5);
        }
    }
    for x in b["contact"].rows() {
        let d = 2f64.powi(-(x.n("exponent") as i32));
        let delta = x.f("step") * 2f64.powi(-51);
        assert_eq!(x.f("price"), 2.25 + delta);
        let wait = 3. / d - 0.5;
        rel(x.f("merge"), wait);
        let missing = delta + d * d / 4.;
        let available = 0.75 * d * d - delta;
        rel(x.f("pre_gap"), missing);
        rel(x.f("post_surplus"), available);
        let due = if missing <= 0. {
            Some(wait)
        } else if available > 0. {
            Some(3. / available.sqrt() - 0.5)
        } else {
            None
        };
        x.check("due", due);
        assert_eq!(x.n("paid"), u64::from(due.is_some()));
    }
    for x in b["prefix"].rows() {
        let n = (0.5625 / x.f("price")).floor();
        rel(x.f("common_strokes"), 2. * n);
        rel(
            x.f("last_tick"),
            (1. - n * x.f("price") / 0.5625).sqrt().recip() - 0.5,
        );
        assert_eq!((x.n("tie_work"), x.n("late_work")), (0, 1));
        rel(x.f("first_work"), 3. * 2f64.powi(30) - 0.5);
    }
    for x in b["edge"].rows() {
        assert_eq!((x.n("patterns"), x.n("one")), (6561, 6184));
        for k in ["unresolved", "missed", "at_limit", "above_limit", "errors"] {
            assert_eq!(x.n(k), 0);
        }
    }
    for x in b["critical"].rows() {
        let a = 1. + x.f("sign") * 2f64.powi(-(x.n("exponent") as i32));
        assert_eq!(x.f("amplitude"), a);
        rel(x.f("focus"), 1.5 / a);
        rel(x.f("capacity"), a * a);
        assert_eq!(x.n("paid"), u64::from(a > 1.));
        near(x.sum("paid unused"), a * a);
        x.check(
            "first",
            (a > 1.).then(|| 3. / ((a - 1.) * (a + 1.)).sqrt() - 1.5 / a),
        );
    }
    for x in b["questions"].rows() {
        let (p, q) = (x.f("past"), x.f("probe"));
        rel(x.f("old_energy"), p * p);
        rel(x.f("alone"), q * q);
        rel(x.f("cross"), 2. * p * q);
        rel(x.f("source"), q * q + 2. * p * q);
        let a = (p + q).abs();
        rel(x.f("total"), a * a);
        near(x.sum("paid unused"), a * a);
        rel(x.f("paid"), (a * a).ceil().max(1.) - 1.);
        x.check(
            "first",
            (a > 1.).then(|| 3. / (a * a - 1.).sqrt() - 1.5 / a),
        );
    }
}

fn costs(b: &Book) {
    let mut keys = BTreeSet::new();
    for x in b["price"].rows() {
        assert!(keys.insert((x.s("bias"), x.s("join"), x.s("share"))));
        let (d, h) = (x.f("bias"), x.f("share"));
        assert!((0. ..=1.).contains(&h) && (h * 256.).fract() == 0.);
        let pool = x.s("join") == "pool";
        let cap = 2.25 + 0.75 * d * d;
        rel(x.f("loss"), cap);
        let mut spill = 0.;
        for (frac, c, n, r, t) in [
            (h, 0.25, "ticks", "clock_left", "last_tick"),
            (1. - h, 0.75, "work", "work_left", "first_work"),
        ] {
            let strict = |a: f64| ((a / c).ceil() - 1.).max(0.);
            let early = (1.125 - d * d / 8.) * frac;
            let many = if d == 0. {
                2. * strict(early)
            } else if pool {
                strict(cap * frac)
            } else {
                2. * (early / c).floor() + strict(d * d * frac)
            };
            let lost = if d > 0. && !pool {
                2. * (early % c)
            } else {
                0.
            };
            spill += lost;
            rel(x.f(n), many);
            near(x.f(r) + many * c + lost, cap * frac);
            assert_eq!(x.maybe(t).is_some(), many > 0.);
        }
        rel(x.f("spilled"), spill);
    }
    for x in b["processes"].rows() {
        let input = match x.s("preparation") {
            "still" => "-",
            "tie" | "cut" | "spill" => "TTTT",
            "near" | "late" => "TTTTW",
            "watch" => "TTTTTT",
            "early" => "TTWTTT",
            _ => unreachable!(),
        };
        assert_eq!(x.s("input"), input);
        let mut counter = 0;
        let mut acts = 0;
        let mut labels = vec![];
        let rule = x.s("rule").parse::<usize>().unwrap_or(usize::MAX);
        for c in input.chars() {
            labels.push(match c {
                '-' => "-",
                'T' => {
                    counter += 1;
                    if acts == 0 && counter == rule {
                        acts += 1;
                        "copy"
                    } else {
                        "wait"
                    }
                }
                'W' => {
                    acts += 1;
                    if acts > 1 {
                        "duplicate"
                    } else {
                        "original"
                    }
                }
                _ => unreachable!(),
            });
        }
        assert_eq!(labels.join("."), x.s("actions"));
        for (k, v) in [
            ("copies", "copy"),
            ("originals", "original"),
            ("duplicates", "duplicate"),
        ] {
            assert_eq!(x.n(k), labels.iter().filter(|s| **s == v).count() as u64);
        }
    }
}

fn tooth(w: f64, a: f64, g: f64) -> f64 {
    let z = g / (2. * a);
    if z >= 1. {
        0.
    } else {
        w * a * a / 6. * (1. - z).powi(2) * (1. + 2. * z)
    }
}
fn scales(b: &Book) {
    let factors = |p: &str| -> (f64, f64) {
        match p {
            "slow" => (0., 1.),
            "together" => (1., 0.),
            "before" => (1., 1.),
            "after" => (1., -1.),
            _ => unreachable!(),
        }
    };
    for file in ["scales", "tails"] {
        for x in b[file].rows() {
            let p = x.s("profile");
            let (c, d) = factors(p);
            let integral = |z: f64| {
                z.powi(3) / 96. * (c * c / 7. + 2. * c * d * z / 15. + (z * d).powi(2) / 31.)
            };
            let finite = file == "scales";
            let n = if finite { x.n("levels") as i32 } else { 24 };
            let g = if finite { 1. / 32. } else { x.f("stress") };
            let mut open = f64::INFINITY;
            let mut close = 0f64;
            let mut work = 0.;
            for i in 1..=n {
                let w = 2f64.powi(-i);
                let a = w * (c + d * w) / 4.;
                let t = w / (4. * a);
                if finite || 2. * a > g {
                    open = open.min(t);
                    close = close.max(if finite { t } else { w / g - t });
                }
                work += tooth(w, a, g);
            }
            rel(x.f("work"), work);
            x.check("first", open.is_finite().then_some(open));
            x.check("last", (close > 0.).then_some(close));
            let lost = integral(2f64.powi(-n));
            if finite {
                assert_eq!(x.s("status"), "resolved");
                assert_eq!(x.n("shocks"), x.n("levels"));
                assert_eq!(
                    x.n("changes"),
                    if p == "together" { 1 } else { x.n("levels") }
                );
                rel(x.f("omitted"), lost);
                rel(x.sum("energy omitted"), integral(1.));
                if p == "after" {
                    assert!(x.f("first") > 1.);
                }
                if p == "before" {
                    assert!(x.f("last") < 1.);
                }
            } else {
                rel(x.f("unresolved_energy"), lost);
                rel(x.f("finite_work"), work);
                for key in ["first", "last"] {
                    x.check(&format!("finite_{key}"), x.maybe(key));
                }
                rel(x.sum("work heat"), integral(1.));
                rel(x.f("peak"), (c + 0.5 * d) / 4.);
            }
        }
    }
    for x in b["fray"].rows() {
        assert_eq!(x.s("status"), "resolved");
        let e = x.f("tilt");
        assert_eq!(
            x.n("final"),
            if e > 0. {
                1
            } else if e < 0. {
                2
            } else {
                x.n("levels")
            }
        );
        assert!(x.n("peak") >= x.n("final"));
        assert!(x.f("work") >= 0. && x.f("work") <= x.f("energy"));
    }
    for x in b["exposure"].rows() {
        let t = x.f("time");
        let (mut p, mut w, mut active) = (0., 0., 0);
        // Sum a longer explicit series, including the already closed loads.
        for i in 1..=110 {
            let l = 2f64.powi(-i);
            if t < l / 4. {
                continue;
            }
            let e = t.min(0.75 * l);
            w += l / 6. - l.powi(3) / (24. * (e + l / 4.).powi(2)) - (e - l / 4.) / 12.;
            if e < 0.75 * l {
                p += ((l / (t + l / 4.)).powi(3) - 1.) / 12.;
                active += 1;
            }
        }
        assert_eq!(x.n("active"), active);
        rel(x.f("power"), p);
        rel(x.f("work"), w);
        rel(x.f("ratio"), w / t);
    }
    for x in b["strokes"].rows() {
        let p = x.f("price");
        let mut total = 0;
        let mut starts = vec![];
        let mut ends = vec![];
        for i in 1..=32 {
            let w = 2f64.powi(-i);
            let count = (w / 12. / p).floor() as u64;
            if count == 0 {
                continue;
            }
            let due = |n: u64| {
                let mut a = w / 4.;
                let mut z = w * 0.75;
                if n as f64 * p == w / 12. {
                    return z;
                }
                for _ in 0..56 {
                    let q = 0.5 * (a + z);
                    let value =
                        w / 6. - w.powi(3) / (24. * (q + w / 4.).powi(2)) - (q - w / 4.) / 12.;
                    if value >= n as f64 * p {
                        z = q;
                    } else {
                        a = q;
                    }
                }
                z
            };
            starts.push(due(1));
            ends.push(due(count));
            total += count;
        }
        assert_eq!(x.n("count"), total);
        x.check("first", starts.into_iter().reduce(f64::min));
        x.check("last", ends.into_iter().reduce(f64::max));
        rel(x.f("spent"), total as f64 * p);
        rel(x.sum("spent unspent"), 1. / 12.);
    }
}

fn analogue(b: &Book) {
    for x in b["separation"].rows() {
        let a = 2. + x.f("gap") / 2.;
        let meet = a * a / 2. - 1.;
        rel(x.f("merge"), meet);
        rel(x.f("first"), 1.);
        rel(x.f("peak"), (4. / a).max(1.));
        rel(x.f("energy"), 2. / 3.);
        rel(x.f("clipped"), tooth(4., 1., 1.5));
        let early = a < 8. / 3.;
        x.check("on", early.then_some(meet));
        x.check("off", early.then_some(2. * a / 1.5 - 1.));
        rel(x.f("work"), tooth(2. * a, 2. / a, 1.5));
        rel(x.sum("work heat"), 2. / 3.);
    }
    let s = b["smooth"].rows().next().unwrap();
    let v = |a: f64| a.sin() + (2. * a).sin();
    let (l, r) = (s.f("left"), s.f("right"));
    let q = s.f("stress") / 2.;
    rel(q, 13. / 8.);
    rel(v(l), q);
    rel(v(r), q);
    rel(s.f("on"), l / q);
    rel(s.f("off"), r / q);
    rel(s.f("peak"), 2. * v(s.f("peak_angle")));
    rel(s.f("energy"), std::f64::consts::PI);
    // Integrate excess power in characteristic coordinates,
    // independently of the closed antiderivative.
    let h = (r - l) / 10000.;
    let estimate = (0..10000)
        .map(|i| {
            let a = l + (i as f64 + 0.5) * h;
            let speed = v(a);
            let dt = (speed - a * (a.cos() + 2. * (2. * a).cos())) / speed.powi(2);
            (2. / 3.) * (speed.powi(3) - q.powi(3)) * dt * h
        })
        .sum::<f64>();
    assert!((estimate - s.f("work")).abs() < 2e-9);
    let mut previous = f64::INFINITY;
    for group in b["spectrum"].rows().collect::<Vec<_>>().chunks_exact(4) {
        let (a, c, m, p) = (group[0], group[1], group[2], group[3]);
        for x in group {
            rel(x.sum("work heat"), x.f("energy"));
        }
        for x in [a, c, p] {
            assert_eq!(x.f("work"), 0.);
            x.check("on", None);
        }
        for x in [m, p] {
            rel(x.f("energy"), a.f("energy") + c.f("energy"));
        }
        rel(m.f("clipped"), p.f("clipped"));
        rel(m.f("work"), m.f("clipped"));
        let error = (m.f("work") - estimate).abs();
        assert!(error < previous);
        previous = error;
    }
    assert!(previous < 1e-4);
    for x in b["memory"].rows() {
        near(x.f("cross"), 0.);
        rel(x.sum("old fresh cross"), x.f("energy"));
        rel(x.sum("work heat"), x.f("energy"));
        let active = x.f("sign") < 0. && x.f("age") <= 0.22;
        assert_eq!(x.f("work") > 0., active);
        assert_eq!(x.f("peak") > 3.25, active);
        assert_eq!(x.maybe("on").is_some(), active);
    }
    let v = b["phase"].rows().collect::<Vec<_>>();
    for (i, x) in v.iter().enumerate() {
        rel(x.f("turns"), i as f64 / 64.);
        assert_eq!(x.s("full"), "resolved");
        for k in ["work", "heat", "peak"] {
            rel(x.f(k), v[64 - i].f(k));
        }
        assert_eq!(x.f("work") > 0., !(14..=50).contains(&i));
        rel(x.f("energy"), v[0].f("energy"));
        rel(x.sum("work heat"), x.f("energy"));
        assert!(x.f("tail_heat") >= 0. && x.f("tail_heat") <= x.f("heat"));
    }
    let mut flips = 0;
    for t in b["corners"].rows().collect::<Vec<_>>().chunks_exact(2) {
        for x in t {
            if x.s("corner") == "na" {
                continue;
            }
            near(x.f("mean") - x.f("corner"), x.f("offset"));
            x.check("observed", x.maybe("predicted"));
            if x.f("offset") == 0. {
                x.check("observed", None);
            }
        }
        assert!((t[0].f("work") - t[1].f("work")).abs() < 3e-9);
        if t[1].s("observed") == "none" && t[0].s("observed") != "none" {
            assert!(t[0].f("observed") > 1e15);
            flips += 1;
        }
    }
    assert_eq!(flips, 20);
    for x in b["stress"].rows() {
        let g = x.f("stress");
        rel(x.f("minus_clipped"), x.f("plus_clipped"));
        rel(x.f("minus_work"), x.f("minus_clipped"));
        assert_eq!(x.f("plus_work") > 0., g <= 2.5);
        assert_eq!(x.f("minus_work") > 0., g <= 3.5);
    }
    for x in b["order"].rows() {
        rel(x.f("clipped"), x.f("work"));
        rel(x.sum("work heat"), x.f("energy"));
        if x.s("drawing") == "equal" {
            let n = x.f("parts");
            let g = x.f("stress");
            rel(x.f("first_fold"), 1.5 / n);
            rel(x.f("work"), tooth(6., 1., g));
            x.check("first_yield", (g < 2.).then_some(1.5 / n));
            x.check("last_yield", (g < 2.).then_some((6. / g - 1.5) / n));
            assert_eq!(x.n("jobs"), u64::from(n == 1.));
        }
    }
}

fn fading(b: &Book) {
    for x in b["gauge"].rows() {
        let k = x.n("exponent");
        let d = if (1..=51).contains(&k) {
            2f64.powi(-(k as i32))
        } else {
            0.
        };
        rel(x.f("held_span"), 3.);
        x.check("later_span", (d > 0.).then_some(6.));
        x.check("onset", (d > 0.).then(|| 3. / d - 0.5));
        rel(x.f("work"), 37. * d * d / 64.);
        near(x.sum("work heat"), 2.25 + 0.75 * d * d);
        assert_eq!(x.n("fixed_price"), u64::from(x.f("work") >= 1e-6));
    }
    for x in b["span"].rows() {
        let k = x.f("scale");
        let q = x.f("material") / k;
        let (a, z, t) = match x.s("shape") {
            "tie" => (2.25, 0., 0.),
            "two" => (2.234375, 0.0625, 11.5),
            "lone" => (0., 1., 1.5),
            _ => unreachable!(),
        };
        let work = k * (a * (1. - (q / 3.).powi(3)).max(0.) + z * (1. - (q / 6.).powi(3)).max(0.));
        rel(x.f("work"), work);
        rel(x.sum("work heat"), k * (a + z));
        x.check(
            "first",
            if work == 0. {
                None
            } else if a > 0. && q < 3. {
                Some(0.5 * k)
            } else {
                Some(t * k)
            },
        );
    }
    // Integrate the leaking source by its integrating factor. After
    // the merger the coefficient grows by a factor of four.
    let primitive = |a: f64, v: f64, k: f64| {
        if k == 2. {
            (v / a).ln()
        } else {
            (a.powf(k - 2.) - v.powf(k - 2.)) / (2. - k)
        }
    };
    for x in b["slip"].rows() {
        let y = 3. * 2f64.powi(x.n("exponent") as i32);
        let k = x.f("leak");
        let level = |v: f64| (2.25 * primitive(1., y, k) + 9. * primitive(y, v, k)) / v.powf(k);
        rel(x.f("merge"), y - 0.5);
        rel(x.f("pooled"), level(y));
        rel(x.f("available"), 4.5 / y.powi(2));
        near(x.sum("pooled lost"), 1.125 * (1. - 1. / y.powi(2)));
        let highest = if k == 0. {
            x.sum("available pooled")
        } else {
            // The derivative has at most one zero above the starting level.
            let rising = |v: f64| 9. / v.powi(2) > k * level(v);
            let mut a = y;
            let mut z = y;
            while rising(z) {
                z *= 2.;
            }
            for _ in 0..70 {
                let t = (a + z) / 2.;
                if rising(t) {
                    a = t;
                } else {
                    z = t;
                }
            }
            level(z)
        };
        rel(x.f("highest"), highest);
        assert_eq!(x.maybe("first").is_some(), highest >= 0.75);
        if let Some(t) = x.maybe("first") {
            assert!(t >= y - 0.5);
            if t > y - 0.5 {
                rel(level(t + 0.5), 0.75);
            } else {
                assert!(level(y) >= 0.75);
            }
        }
    }
}

fn plateaus(b: &Book) {
    for (i, r) in b["window"].rows().enumerate() {
        let k = (i / 9 + 3) as i32;
        let d = 2f64.powi(-k);
        let x = [-0.5, 0., 0.5][i / 3 % 3];
        let bias = [-d, 0., d][i % 3];
        assert_eq!(
            (r.n("exponent"), r.f("x"), r.f("bias")),
            (k as u64, x, bias)
        );
        assert_eq!(r.s("status"), "agree");
        rel(r.f("energy"), 4. / 3.);
        let t = (5f64 - x).powi(2) / (2. * d) - 1.;
        rel(r.f("before"), t * 0.96875);
        rel(r.f("after"), t * 1.03125);
        for key in ["quiet", "raw_before"] {
            rel(r.f(key), 0.);
        }
        for key in ["late", "raw_after"] {
            rel(
                r.f(key),
                if bias < 0. {
                    (x - 5.) / (1. + t * 1.03125)
                } else {
                    0.
                },
            );
        }
        for key in ["direct", "forward"] {
            r.check(key, (bias < 0.).then_some(t));
        }
    }
}

fn meeting(b: &Book) {
    let dates = [
        0.125,
        0.5,
        0.75,
        11. / 14.,
        0.99,
        1.,
        49. / 46.,
        1.25,
        2.,
        3.,
        3.5,
        3.99,
        4.,
        4.125,
        5.,
        10.,
        256.,
        1048576.,
    ];
    for (r, t) in b["union"].rows().zip(dates) {
        assert_eq!(r.f("time"), t);
        let tail = 125. / (3. * (1. + t).powi(2));
        let a = if t < 0.5 {
            41. / 3.
        } else if t >= 11. / 14. {
            tail
        } else {
            // Tie the two quadratics at the positive shock.
            let (mut l, mut h) = (2.5 * (1. + t), 5.);
            for _ in 0..60 {
                let x = (l + h) * 0.5;
                if x * x / (1. + t) + (5. - x).powi(2) / (1. - t) > 14. {
                    h = x
                } else {
                    l = x
                }
            }
            (l.powi(3) / (1. + t).powi(2) + (5. - l).powi(3) / (1. - t).powi(2)) / 3.
        };
        let v = 9. / (1. + 2. * t);
        let z = if t < 1. {
            41. / 3.
        } else if t < 4. {
            (1. + t + (4. - t) * (1. + v + v * v)) / 3.
        } else {
            tail
        };
        rel(r.f("energy_a"), a);
        rel(r.f("energy_b"), z);
        assert_eq!(r.n("probes"), 257);
        assert!(r.f("error") >= 0. && r.f("error") < 1e-12);
        near(r.f("forward"), r.f("direct"));
        if t >= 4. {
            assert!(r.f("forward") < 1e-12 && r.f("direct") < 1e-12);
            assert_eq!(
                (
                    r.n("parts_a"),
                    r.n("parts_b"),
                    r.n("shocks_a"),
                    r.n("shocks_b")
                ),
                (1, 1, 1, 1)
            );
        } else {
            assert!(r.f("direct") > 1e-5);
            assert_eq!(r.n("exact"), 0);
        }
        if t == 4. {
            assert_eq!(r.n("exact"), 1);
        }
    }
}

fn paid(b: &Book) {
    let edge = 35f64 / 512.;
    for (i, r) in b["stamps"].rows().enumerate() {
        let (date, m, j) = if i % 2 == 0 {
            assert_eq!(r.s("launch"), "a");
            (11. / 14., 14. / 25., 5.6)
        } else {
            assert_eq!(r.s("launch"), "b");
            (1., 2. / 3., 6.)
        };
        let (g, p) = if i < 30 {
            (5.25 + (i / 2) as f64 / 16., 1. / 16.)
        } else {
            (
                5.75,
                [edge.next_down(), edge, edge.next_up(), 0.01, 0.125][(i - 30) / 2],
            )
        };
        assert_eq!((r.f("stress"), r.f("price")), (g, p));
        rel(r.f("energy"), 41. / 3.);
        rel(r.f("peak"), j);
        let amount = (j - g).max(0.).powi(2) * (j + 2. * g) / (24. * m);
        rel(r.f("work"), amount);
        assert_eq!(r.n("turns"), u64::from(g < j));
        let count = (amount / p).floor() as u64;
        assert_eq!(r.n("strokes"), count);
        near(r.f("released"), amount - count as f64 * p);
        rel(r.f("paid"), count as f64 * p);
        rel(r.sum("paid heat"), 41. / 3.);
        if count == 0 {
            r.check("first", None);
            r.check("last", None);
            continue;
        }
        let stop = date + (j / g - 1.) / m;
        for (key, n) in [("first", 1), ("last", count)] {
            let t = r.f(key);
            assert!(t > date && t <= stop + 1e-12);
            let s = t - date;
            // Integrate pressure only up to the reported payment.
            let gross = j.powi(3) / (24. * m) * (1. - 1. / (1. + s * m).powi(2));
            near(gross - s * g.powi(3) / 12., p * n as f64);
            if p == edge {
                rel(t, stop);
            }
            if p == edge.next_down() {
                assert!(t < stop - 1e-11);
            }
        }
    }
    for (i, r) in b["receipts"].rows().enumerate() {
        let p = [0.01, 1. / 16., edge, 0.125][i / 2];
        assert_eq!(r.f("price"), p);
        assert_eq!(r.s("launch"), if i % 2 == 0 { "a" } else { "b" });
        let n = if i % 2 == 0 { 0 } else { (edge / p) as usize };
        for k in ["live", "again"] {
            assert_eq!(r.s(k), if n == 0 { "-".into() } else { "W".repeat(n) });
        }
        assert_eq!(r.s("late"), "-");
        let replies = |count: usize| {
            if count == 0 {
                "-".to_owned()
            } else {
                format!("original{}", ".duplicate".repeat(count - 1))
            }
        };
        assert_eq!(r.s("from_start"), replies(2 * n));
        assert_eq!(r.s("from_cut"), replies(n));
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let source = args.next();
    assert!(args.next().is_none());
    let compare = source.is_some();
    let b = read(Path::new(source.as_deref().unwrap_or("docs/ebb")), compare);
    launches(&b);
    clocks(&b);
    costs(&b);
    scales(&b);
    analogue(&b);
    fading(&b);
    plateaus(&b);
    meeting(&b);
    paid(&b);
    println!(
        "Ebb — {} tables, {} rows verified{}",
        FILES.len(),
        b.values().map(|t| t.data.len()).sum::<usize>(),
        if compare { " against the archive" } else { "" }
    );
}
