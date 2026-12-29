#![forbid(unsafe_code)]
//! Evidence for figures 6 through 15 of research edition 05.
//! Run at the root. With no arguments this checks both the observations and
//! the exact SVGs. Only --write regenerates them. No simulation is linked.
use std::fmt::Write;
use std::fs;
use std::path::Path;

const INK: &str = "#17353b";
const SEA: &str = "#006859";
const RED: &str = "#a33e1e";
const GRID: &str = "#c6d6d2";
const GREY: &str = "#52696e";

// These particular source tables have unquoted, single-line fields.
// Look up fields by name and reject a layout this reader cannot handle.
struct Rows {
    names: Vec<String>,
    rows: Vec<Vec<String>>,
}
impl Rows {
    fn read(name: &str, count: usize) -> Self {
        let file = format!("docs/{name}.csv");
        let bytes = fs::read_to_string(&file).unwrap();
        assert!(!bytes.contains('"'), "{file}");
        let mut lines = bytes
            .lines()
            .map(|s| s.split(',').map(str::to_owned).collect::<Vec<_>>());
        let names = lines.next().unwrap();
        for (i, k) in names.iter().enumerate() {
            assert!(!names[..i].contains(k));
        }
        let rows: Vec<_> = lines.collect();
        assert_eq!(rows.len(), count, "{file}");
        assert!(rows.iter().all(|r| r.len() == names.len()));
        Self { names, rows }
    }
    fn field<'a>(&self, row: &'a [String], key: &str) -> &'a str {
        &row[self
            .names
            .iter()
            .position(|n| n == key)
            .unwrap_or_else(|| panic!("missing {key}"))]
    }
    fn x(&self, row: &[String], key: &str) -> f64 {
        let v = self.field(row, key).parse::<f64>().unwrap();
        assert!(v.is_finite());
        v
    }
    fn i(&self, row: &[String], key: &str) -> i32 {
        self.field(row, key).parse().unwrap()
    }
    fn one(&self, p: impl Fn(&[String]) -> bool) -> &[String] {
        let mut found = self.rows.iter().filter(|r| p(r));
        let r = found.next().expect("selection is empty");
        assert!(found.next().is_none(), "selection is ambiguous");
        r
    }
}

struct Plot(String);

impl Plot {
    fn new(title: &str, description: &str, h: usize) -> Self {
        Self(format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 760 {h}" role="img" aria-labelledby="title desc">
<title id="title">{title}</title>
<desc id="desc">{description}</desc>
<style>text{{font:16px Arial,sans-serif;font-variant-numeric:tabular-nums}}.b{{font-weight:700}}.s{{font-size:14px}}</style>
"#
        ))
    }
    fn text(&mut self, x: f64, y: f64, t: &str, anchor: &str, color: &str, class: &str) {
        assert!(!t.contains(['&', '<']));
        writeln!(self.0, r#"<text x="{x:.2}" y="{y:.2}" text-anchor="{anchor}" fill="{color}" class="{class}">{t}</text>"#).unwrap()
    }
    fn label(&mut self, x: f64, y: f64, t: &str) {
        self.text(x, y, t, "start", INK, "b")
    }
    fn tick(&mut self, x: f64, y: f64, t: &str) {
        self.text(x, y, t, "middle", GREY, "s")
    }
    fn rule(&mut self, x: f64, y: f64, xx: f64, yy: f64, color: &str, width: f64) {
        writeln!(
            self.0,
            r#"<path d="M{x:.2} {y:.2}L{xx:.2} {yy:.2}" stroke="{color}" stroke-width="{width}"/>"#
        )
        .unwrap()
    }
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, col: &str) {
        writeln!(
            self.0,
            r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" fill="{col}"/>"#
        )
        .unwrap()
    }
    fn point(&mut self, x: f64, y: f64, color: &str, filled: bool) {
        let fill = if filled { color } else { "white" };
        writeln!(self.0, r#"<circle cx="{x:.2}" cy="{y:.2}" r="4.6" fill="{fill}" stroke="{color}" stroke-width="2.2"/>"#).unwrap()
    }
    fn curve(&mut self, pts: &[(f64, f64)], color: &str, dash: bool) {
        let mut d = String::new();
        for (i, (x, y)) in pts.iter().enumerate() {
            let c = if i == 0 { 'M' } else { 'L' };
            write!(d, "{c}{x:.2} {y:.2}").unwrap();
        }
        let pattern = if dash {
            r#" stroke-dasharray="8 5""#
        } else {
            ""
        };
        writeln!(self.0, r#"<path d="{d}" fill="none" stroke="{color}" stroke-width="3" stroke-linejoin="round"{pattern}/>"#).unwrap()
    }
    fn save(mut self, dir: &Path, name: &str, write: bool) {
        self.0.push_str("</svg>\n");
        let dest = dir.join(format!("{name}.svg"));
        if write {
            fs::write(&dest, &self.0).unwrap()
        }
        assert!(
            self.0 == fs::read_to_string(&dest).unwrap(),
            "refresh {name}"
        );
    }
}

// Figure 6. Use the same detector on the single and tandem preparations.
fn refrain() -> Plot {
    // Equal-cost control. A fresh detector and an unbroken sequence
    // make different demands on the very same pair of pieces.
    let budget = Rows::read("refrain/budget", 44);
    for first in 1..=11 {
        for reverse in ["false", "true"] {
            let r = budget.one(|r| {
                budget.i(r, "generation") == 32
                    && budget.i(r, "first") == first
                    && budget.field(r, "reverse") == reverse
            });
            assert_eq!(first + 1 + budget.i(r, "second"), 13);
            assert_eq!(budget.i(r, "transfer_energy"), 2048);
            assert_eq!(budget.i(r, "fresh") == 256, (5..=7).contains(&first));
            assert!((0..2048).contains(&budget.i(r, "first_wrong")));
        }
    }
    let a = Rows::read("refrain/intervals", 856);
    let mut p = Plot::new(
        "Can a delay survive thirty-two handoffs?",
        "Twenty-four gaps tested on one piece. Four gaps pass all words. Two pieces \
        trained at six recover a delay of thirteen.",
        234,
    );
    p.label(8., 18., "One piece after 32 transfers");
    p.text(750., 18., "Correct words out of 256", "end", GREY, "");
    let x = |g: f64| 55. + g * 19.;
    let y = |k: f64| 164. - k * 8.;
    for k in [0, 5, 10, 15] {
        let b = y(k as f64);
        p.rule(57., b, 525., b, GRID, 1.);
        p.text(46., b + 5., &k.to_string(), "end", GREY, "s");
    }
    p.text(57., 36., "Peak contact", "start", GREY, "s");
    let mut peaks = 0;
    let mut full = vec![];
    for j in 1..=24 {
        let r = a.one(|r| {
            a.i(r, "generation") == 32 && a.field(r, "second").is_empty() && a.i(r, "first") == j
        });
        let k = a.i(r, "peak");
        let hit = a.i(r, "common_exact") == 256;
        peaks += i32::from(j == k);
        if hit {
            full.push(j)
        }
        let xx = x(j as f64);
        let yy = y(k as f64);
        assert!((1..=15).contains(&k));
        p.rule(xx, 164., xx, yy, GRID, 1.5);
        p.point(xx, yy, if hit { SEA } else { GREY }, hit);
        if j == 1 || (j % 4 == 0 && j != 12) || j == 13 {
            p.tick(xx, 184., &j.to_string());
        }
    }
    assert_eq!((peaks, full), (12, vec![5, 6, 7, 8]));
    p.point(68., 216., SEA, true);
    p.text(81., 221., "All words pass", "start", INK, "");
    p.point(238., 216., GREY, false);
    p.text(251., 221., "At least one miss", "start", INK, "");
    p.text(522., 221., "Taught gap", "end", GREY, "s");
    p.rule(545., 37., 545., 225., GRID, 1.);
    p.label(565., 55., "Taught gap of 13");
    for (k, (first, second, expected, peak)) in
        [(13, "", 1, 3), (6, "6", 256, 13)].into_iter().enumerate()
    {
        let r = a.one(|r| {
            a.i(r, "generation") == 32
                && a.i(r, "delay") == 13
                && a.i(r, "first") == first
                && a.field(r, "second") == second
                && a.i(r, "polarity") == 1
        });
        let n = a.i(r, "common_exact");
        assert_eq!((n, a.i(r, "peak")), (expected, peak));
        let y = 82. + k as f64 * 77.;
        let col = if k == 0 { RED } else { SEA };
        p.text(
            565.,
            y,
            if k == 0 { "13" } else { "6 + flight + 6" },
            "start",
            col,
            "b",
        );
        p.rect(565., y + 10., 174., 10., "#e3ebe8");
        p.rect(565., y + 10., 174. * n as f64 / 256., 10., col);
        p.text(565., y + 42., &format!("{n} / 256"), "start", INK, "");
        p.text(
            746.,
            y + 42.,
            if k == 0 { "1,024 units" } else { "2,048 units" },
            "end",
            GREY,
            "s",
        );
    }
    p
}

// Figure 7. Compare each history with its own undigitised control.
fn wake() -> Plot {
    let a = Rows::read("wake/inherit", 672);
    let mut p = Plot::new(
        "How many more replies can a reader buy?",
        "Difference in future replies with and without a paid reading of the same notched \
        light. The histories are ordered by the difference.",
        216,
    );
    let mut d = Vec::new();
    for h in 0..48 {
        let get = |name: &str| a.one(|r| a.i(r, "history") == h && a.field(r, "case") == name);
        let new = |name: &str| a.i(get(name), "new");
        assert_eq!((new("dark"), new("flat"), new("striped")), (96, 92, 92));
        for name in ["flat", "striped", "notch"] {
            let r = get(name);
            assert_eq!(a.field(r, "old"), a.field(r, "inherited"));
        }
        assert_eq!(
            a.field(get("notch"), "delivered"),
            a.field(get("blind_notch"), "delivered")
        );
        d.push(new("notch") - new("blind_notch"));
    }
    d.sort_unstable();
    let n = d.iter().filter(|&&q| q < 0).count();
    let m = d.iter().filter(|&&q| q > 0).count();
    assert_eq!((n, m), (24, 14));
    let lo = *d.first().unwrap();
    let hi = *d.last().unwrap();
    let y = |v: i32| 41. + 122. * (hi - v) as f64 / (hi - lo) as f64;
    p.label(
        8.,
        18.,
        "Fresh replies with reading minus fresh replies without it",
    );
    p.text(750., 18., "48 matched histories", "end", GREY, "");
    for k in [lo, 0, hi] {
        p.text(46., y(k) + 5., &k.to_string(), "end", GREY, "s");
        p.rule(55., y(k), 747., y(k), if k == 0 { GREY } else { GRID }, 1.);
    }
    for (i, &v) in d.iter().enumerate() {
        let x = 60. + i as f64 * 14.3;
        if v == 0 {
            p.point(x + 5., y(0), GREY, false)
        } else {
            p.rect(
                x,
                y(v.max(0)),
                10.,
                (y(v) - y(0)).abs(),
                if v < 0 { RED } else { SEA },
            )
        }
    }
    for (x, t, c) in [
        (228., "24 histories lose", RED),
        (473., "10 tie", GREY),
        (645., "14 gain", SEA),
    ] {
        p.text(x, 199., t, "middle", c, "b")
    }
    p
}

// Figure 8. Select the intervention at the reader's own layer, not a
// collection at some other layer that could also have changed the turn.
fn vestige() -> Plot {
    let a = Rows::read("vestige/splice", 2401);
    let mut p = Plot::new(
        "An answer without one's own question",
        "All 49 matched layers turn at slot 43. Erasing the local departure suppresses \
        that turn only at layer zero.",
        196,
    );
    p.label(7., 20., "Layer of the tested site");
    p.text(746., 20., "One intervention per layer", "end", GREY, "");
    let mut count = [0; 3];
    for (i, txt) in ["Matched turn", "Route in time", "Turn needs it"]
        .iter()
        .enumerate()
    {
        p.text(6., 81. + 35. * i as f64, txt, "start", INK, "");
    }
    for i in 0..49 {
        let r = a.one(|r| a.i(r, "donor") == i && a.i(r, "target") == i);
        assert_eq!(
            (a.i(r, "reached"), a.i(r, "matched"), a.i(r, "renewal")),
            (1176, 112, 43)
        );
        let short = a.i(r, "hops") <= 43;
        let needed = a.i(r, "turn") == -1;
        assert!(matches!(a.i(r, "hops"), 24 | 74));
        assert_eq!(needed, i == 0);
        if short && !needed {
            assert!(a.i(r, "all_in") >= 0);
            assert_eq!(a.i(r, "all_turn"), 43)
        }
        let x = 128. + i as f64 * 12.7;
        if i % 4 == 0 {
            p.tick(x + 5., 50., &i.to_string());
        }
        for (j, pass) in [true, short, needed].into_iter().enumerate() {
            let color = if pass {
                count[j] += 1;
                [INK, SEA, RED][j]
            } else {
                "#e5ece9"
            };
            p.rect(x, 66. + j as f64 * 35., 9.8, 20., color)
        }
    }
    assert_eq!(count, [49, 12, 1]);
    p.text(128., 184., "49 equal turns", "start", INK, "b");
    p.text(331., 184., "12 short routes", "start", SEA, "b");
    p.text(540., 184., "1 necessary departure", "start", RED, "b");
    p
}

// Figure 9. Work dates are computed at the recorded imbalance, not the
// nominal one. In particular the last four requests have rounded to zero.
fn ebb() -> Plot {
    let a = Rows::read("ebb/forks", 113);
    let mut p = Plot::new(
        "A clock that cannot wait for its work",
        "As the velocity difference shrinks the first payment recedes, while the last tick \
        remains at 2.5. Logarithmic time axis.",
        232,
    );
    p.label(5., 18., "Laboratory time");
    p.text(751., 18., "Smaller imbalance to the right", "end", GREY, "");
    let x = |k: i32| 68. + (k - 1) as f64 * 12.;
    let y = |t: f64| 174. - 8.7 * t.log10();
    for (k, label) in [(1., "1"), (1e5, "10⁵"), (1e10, "10¹⁰"), (1e15, "10¹⁵")] {
        p.rule(62., y(k), 676., y(k), GRID, 1.);
        p.text(50., y(k) + 4., label, "end", GREY, "s")
    }
    let zero = a.one(|r| a.i(r, "sign") == 0);
    assert_eq!((a.i(zero, "ticks"), a.i(zero, "work")), (4, 0));
    for i in 1..=55 {
        let r = a.one(|r| a.i(r, "exponent") == i && a.i(r, "sign") == 1);
        assert_eq!((a.i(r, "ticks"), a.x(r, "last_tick")), (4, 2.5));
        if i > 51 {
            assert_eq!((a.x(r, "realised"), a.i(r, "work")), (0., 0));
            assert_eq!(a.field(r, "first_work"), "none");
            continue;
        }
        let t = a.x(r, "first_work");
        assert_eq!(t, a.x(r, "merger"));
        assert_eq!(t, 3. / a.x(r, "realised") - 0.5);
        if i == 51 {
            assert_eq!(t, 6_755_399_441_055_744.)
        }
        p.rect(x(i) - 3., y(t) - 3., 6., 6., SEA);
        if matches!(i, 1 | 10 | 20 | 30 | 40 | 51) {
            p.tick(x(i), 195., &i.to_string())
        }
    }
    p.rule(x(1), y(2.5), x(51), y(2.5), RED, 2.3);
    p.text(81., 65., "First work", "start", SEA, "b");
    p.rule(
        158.,
        69.,
        x(31) - 5.,
        y(a.x(
            a.one(|r| a.i(r, "exponent") == 31 && a.i(r, "sign") == 1),
            "first_work",
        )) - 4.,
        SEA,
        1.,
    );
    p.text(657., 158., "Fourth and last tick", "end", RED, "b");
    p.tick(370., 224., "Halvings of the initial imbalance");
    p
}

// Figure 10. The two controls have the same trajectory at B.
fn swell() -> Plot {
    let a = Rows::read("swell/shafts", 966);
    let path = |kind: &str| {
        a.rows
            .iter()
            .filter(|r| a.field(r, "route") == kind && a.x(r, "z") == 1. && a.i(r, "length") == 4)
            .map(|r| (a.x(r, "time"), a.x(r, "second")))
            .collect::<Vec<_>>()
    };
    let free = path("Coupled");
    let lock = path("Locked");
    assert_eq!(free.len(), 161);
    assert_eq!(lock, path("Diverted"));
    assert_eq!(&free[..41], &lock[..41]);
    assert!(free.iter().all(|&(_, v)| v < 1.) && lock.last().unwrap().1 > 1.);
    let mut p = Plot::new(
        "The second shaft is moving before the first can reach it",
        "B completes a turn if the return from A is diverted or if A is locked. With the \
        connection open B misses.",
        238,
    );
    p.label(7., 19., "Turns at shaft B");
    p.text(
        751.,
        19.,
        "First radiation from A reaches B at 4",
        "end",
        GREY,
        "",
    );
    let x = |t: f64| 49. + 34. * t;
    let y = |v: f64| 193. - 109. * v;
    for (v, t) in [(0., "0"), (0.5, "0.5"), (1., "1")] {
        p.rule(
            x(0.),
            y(v),
            x(16.),
            y(v),
            if v == 1. { GREY } else { GRID },
            1.,
        );
        p.text(35., y(v) + 5., t, "end", GREY, "s")
    }
    for i in [0, 4, 8, 12, 16] {
        p.tick(x(i as f64), 214., &i.to_string());
    }
    p.rule(x(4.), 34., x(4.), y(0.), GRID, 1.3);
    for (src, col, dash) in [(&lock, SEA, true), (&free, RED, false)] {
        p.curve(
            &src.iter().map(|&(t, v)| (x(t), y(v))).collect::<Vec<_>>(),
            col,
            dash,
        );
    }
    p.point(x(4.), y(free[40].1), INK, false);
    p.text(609., 55., "Locked or diverted", "start", SEA, "b");
    p.text(609., 99., "Connected", "start", RED, "b");
    p.text(205., y(1.) - 8., "One complete turn", "start", GREY, "s");
    p.tick(693., 214., "Time");
    p
}

// Figure 11. Show both columns of dates. No clock data were sent between
// the two rows. Equal letters denote only one part of the local evidence.
fn shuttle() -> Plot {
    let a = Rows::read("shuttle/races", 128);
    let mut p = Plot::new(
        "Two operators exchange order",
        "In seven preparations the first left mark is fixed. The right mark crosses it \
        even though both local words remain SRTW.",
        236,
    );
    let x = |t: f64| 113. + (t - 6.2) * 755.;
    p.label(5., 20., "Drift");
    p.text(113., 20., "Right mark", "start", SEA, "b");
    p.text(x(6.611156), 20., "Left mark", "middle", RED, "b");
    p.label(604., 20., "Both local words");
    let mut count = 0;
    for r in &a.rows {
        if a.i(r, "n") != 256 || a.x(r, "fee") != 1. / 64. {
            continue;
        }
        let (l, b) = (a.x(r, "first_l"), a.x(r, "first_r"));
        assert_eq!(a.field(r, "word_l"), "SRTW");
        assert_eq!(a.field(r, "word_r"), "SRTW");
        assert!((l - 6.611156).abs() < 0.0000005);
        assert!((b - l - a.x(r, "lag")).abs() < 2e-10);
        let y = 44. + count as f64 * 22.;
        p.text(88., y + 5., a.field(r, "speed"), "end", GREY, "s");
        p.rule(x(6.2), y, x(6.84), y, GRID, 1.);
        p.rule(x(l), y, x(b), y, INK, 1.8);
        p.rect(x(l) - 1.8, y - 9., 3.6, 18., RED);
        p.point(x(b), y, SEA, true);
        p.text(671., y + 5., a.field(r, "word_l"), "middle", INK, "s");
        count += 1;
    }
    assert_eq!(count, 7);
    for i in [2, 4, 6, 8] {
        p.tick(x(6. + i as f64 / 10.), 206., &format!("6.{i}"));
    }
    p.tick(348., 230., "Laboratory time of the first completed turn");
    p
}

// Figure 12. Measure every spacing, including the quiet intervals.
fn bellows() -> Plot {
    let a = Rows::read("bellows/press", 390);
    let mut p = Plot::new(
        "A press with its own period",
        "Output energy versus spacing for a shallow load. Damping weakens the later responses.",
        224,
    );
    p.label(5., 18., "Work through 8τ, in units of 10⁻⁷");
    let x = |v: f64| 54. + 141. * v;
    let y = |v: f64| 172. - 68. * v;
    for i in 0..3 {
        let b = y(i as f64);
        p.rule(x(0.), b, x(4.), b, GRID, 1.);
        p.text(41., b + 4., &i.to_string(), "end", GREY, "s")
    }
    for i in 0..5 {
        p.tick(x(i as f64), 193., &i.to_string());
    }
    for (z, col) in [(0., SEA), (0.05, RED)] {
        let mut points = Vec::new();
        for r in &a.rows {
            if a.x(r, "depth") == 0.95e-6 && a.x(r, "zeta") == z {
                let gap = a.x(r, "gap");
                let work = a.x(r, "work") * 1e7;
                assert_eq!(gap, points.len() as f64 / 16.);
                if gap == 1. || gap == 3. {
                    assert_eq!(work, 0.)
                }
                assert!((0.0..2.0).contains(&work));
                points.push((x(gap), y(work)))
            }
        }
        assert_eq!(points.len(), 65);
        p.curve(&points, col, z > 0.);
        for &(a, b) in points.iter().step_by(8) {
            p.point(a, b, col, z == 0.)
        }
    }
    p.text(632., y(1.38426) + 5., "Undamped", "start", SEA, "b");
    p.text(632., 163., "ζ = 0.05", "start", RED, "b");
    p.tick(334., 218., "Initial length difference in units of cτ");
    p
}

// Figure 13. The local displacement and total retained energy are
// different observables. Use each strip's own first payment as its unit.
fn harp() -> Plot {
    let a = Rows::read("harp/motion", 2487);
    let mut p = Plot::new(
        "The interval belongs to the recipient",
        "Central displacement in the period-eight and period-sixteen receivers. The latter \
        nearly stops after the second drive.",
        239,
    );
    p.label(7., 19., "Displacement of pair 63");
    p.label(556., 19., "Energy of the strip");
    let x = |t: f64| 66. + 35. * (t - 11.);
    let y = |q: f64| 138. - 5100. * q;
    for t in [12.25, 20.25] {
        p.rect(x(t), 33., 35. * 15. / 64., 158., "#dbe6e2");
    }
    for (q, t) in [(-0.01, "−0.01"), (0., "0"), (0.01, "0.01"), (0.02, "0.02")] {
        p.rule(
            x(11.),
            y(q),
            x(24.),
            y(q),
            if q == 0. { GREY } else { GRID },
            1.,
        );
        p.text(55., y(q) + 4., t, "end", GREY, "s")
    }
    for t in (12..=24).step_by(2) {
        p.tick(x(t as f64), 212., &t.to_string());
    }
    p.tick(293., 234., "Laboratory time");
    for (key, col, period, at) in [("eight", SEA, 8, 67.), ("sixteen", RED, 16, 147.)] {
        // A recorded section follows the tick that delivered the impulse.
        let active = a
            .rows
            .iter()
            .filter(|r| {
                a.field(r, "case") == key && a.i(r, "section") <= 1536 && a.i(r, "sites") > 0
            })
            .map(|r| a.i(r, "section") - 1);
        assert!(active.eq((784..799).chain(1296..1311)));
        let strip = |s: i32| {
            a.x(
                a.one(|r| a.field(r, "case") == key && a.i(r, "section") == s),
                "held",
            )
        };
        let h = strip(1536) / strip(1024);
        let pts: Vec<_> = a
            .rows
            .iter()
            .filter(|r| a.field(r, "case") == key && (704..=1536).contains(&a.i(r, "section")))
            .map(|r| (x(a.x(r, "section") / 64.), y(a.x(r, "q"))))
            .collect();
        assert!(pts.len() > 210);
        if period == 8 {
            assert!((3.9822..3.9823).contains(&h))
        } else {
            assert!((0.0001700..0.0001701).contains(&h))
        }
        p.curve(&pts, col, period == 16);
        p.curve(&[(551., at - 5.), (589., at - 5.)], col, period == 16);
        p.text(600., at, &format!("Period {period}"), "start", col, "b");
        let ratio = if period == 8 {
            format!("{h:.3}")
        } else {
            format!("{h:.6}")
        };
        p.text(
            555.,
            at + 26.,
            &format!("{ratio} × first"),
            "start",
            INK,
            "",
        );
    }
    p
}

// Figure 14. Each column is one spring setting. Combine only adjacent
// widths of the same state to keep the vector file small.
fn wells() -> Plot {
    let a = Rows::read("harp/window", 1009);
    // Check both classifications against the archived scaled calculation.
    // The whole-road controls use every fourth index on a smaller domain.
    let scaled = Rows::read("harp/accelerated", 1009);
    for (r, s) in a.rows.iter().zip(&scaled.rows) {
        assert_eq!(a.i(r, "f"), scaled.i(s, "f"));
        assert_eq!(a.field(r, "states"), scaled.field(s, "states"));
    }
    let road = Rows::read("harp/well_map", 2809);
    let mut seen = std::collections::BTreeSet::new();
    for r in &road.rows {
        let f = 4 * road.i(r, "frequency_id");
        let w = 4 * road.i(r, "width_id");
        assert!((16..=224).contains(&f) && (16..=224).contains(&w));
        assert!(seen.insert((f, w)));
        let states = a.field(&a.rows[(f - 16) as usize], "states");
        let start = 2 * (w - 16) as usize;
        let label = |key| match road.i(r, key) {
            -1 => 'L',
            0 => 'O',
            1 => 'R',
            _ => panic!("unknown well classification"),
        };
        let expected = format!("{}{}", label("first_side"), label("second_side"));
        assert_eq!(&states[start..start + 2], expected);
    }
    let mut p = Plot::new(
        "Two ways to end a crossing",
        "All 210,881 pairs of material settings. Orange is a right capture from an unbound \
        state. Teal is a left capture from an unbound state.",
        243,
    );
    p.text(7., 18., "Width index w", "start", INK, "b");
    p.rect(202., 6., 14., 13., SEA);
    p.text(226., 18., "Unbound to left", "start", INK, "");
    p.rect(382., 6., 14., 13., RED);
    p.text(406., 18., "Unbound to right", "start", INK, "");
    p.rect(572., 6., 14., 13., "#e0e9e6");
    p.text(596., 18., "Other histories", "start", INK, "");
    let mut counts = [0usize; 5];
    let mut highest = [0; 2];
    let mut fills = [String::new(), String::new()];
    for (k, r) in a.rows.iter().enumerate() {
        assert_eq!(a.i(r, "f"), 16 + k as i32);
        let s = a.field(r, "states").as_bytes();
        assert_eq!(s.len(), 418);
        let mut j = 0;
        while j < 209 {
            let pair = &s[2 * j..2 * j + 2];
            let c = match pair {
                b"OL" => 0,
                b"OR" => 1,
                b"OO" => 2,
                b"LL" => 3,
                b"LO" => 4,
                _ => panic!("unexpected state"),
            };
            let b = j;
            j += 1;
            while j < 209 && &s[2 * j..2 * j + 2] == pair {
                j += 1
            }
            counts[c] += j - b;
            if c < 2 {
                highest[c] = highest[c].max(j + 15);
                write!(fills[c], "M{k} {}h1v{}h-1Z", 209 - j, j - b).unwrap()
            }
        }
    }
    assert_eq!(counts, [10330, 10191, 59758, 88404, 42198]);
    p.rect(56., 34., 683., 153., "#e0e9e6");
    for (s, color) in fills.iter().zip([SEA, RED]) {
        writeln!(p.0, r#"<path transform="translate(56 34) scale({} {})" d="{s}" fill="{color}" shape-rendering="crispEdges"/>"#, 683. / 1009., 153. / 209.).unwrap();
    }
    assert_eq!(highest, [102, 102]);
    p.text(
        397.,
        68.,
        "No capture from an unbound state above w = 102",
        "middle",
        GREY,
        "",
    );
    p.rule(56., 120., 739., 120., GRID, 1.);
    for w in [16, 80, 144, 224] {
        p.text(
            46.,
            38. + (224 - w) as f64 * 153. / 209.,
            &w.to_string(),
            "end",
            GREY,
            "s",
        )
    }
    for f in [16, 128, 256, 384, 512, 640, 768, 896, 1024] {
        p.tick(56. + (f - 16) as f64 * 683. / 1009., 208., &f.to_string())
    }
    p.tick(395., 233., "Frequency index f");
    p
}

// Figure 15. Use the same illuminated plane in all four runs.
// Check the coordinates against the separately recorded scalar spin.
fn lamp() -> Plot {
    let a = Rows::read("harp/wheels", 284);
    let b = Rows::read("harp/duet_light", 508);
    let scalar = |k| b.one(|r| b.i(r, "n") == 64 && b.i(r, "k") == k);
    let mut p = Plot::new(
        "One sample at section 1495",
        "The scores of the permanent and removed stops lie inside the calibrated interval. \
        A late installation and a bare road fall outside.",
        220,
    );
    let x = |u: f64| 169. + (u + 22.) * 10.5;
    p.rect(x(-20.), 34., x(16.) - x(-20.), 127., "#dcefe7");
    p.rule(x(-20.), 34., x(-20.), 161., SEA, 1.);
    p.rule(x(16.), 34., x(16.), 161., SEA, 1.);
    p.label(7., 20., "Extra spring");
    p.text(
        (x(-20.) + x(16.)) / 2.,
        20.,
        "Report a press",
        "middle",
        SEA,
        "b",
    );
    p.text(743., 20., "Score", "end", INK, "b");
    for (i, (branch, label, required)) in [
        ("live", "Always fitted", true),
        ("once", "Removed", true),
        ("late", "Fitted late", false),
        ("bare", "Never fitted", false),
    ]
    .into_iter()
    .enumerate()
    {
        let r = a.one(|r| {
            a.field(r, "case") == "base" && a.i(r, "n") == 64 && a.field(r, "branch") == branch
        });
        assert_eq!((a.i(r, "k1"), a.i(r, "split")), (1495, 979));
        let first = a.i(r, "first");
        assert_eq!((1..=640).contains(&first), required);
        if branch == "once" {
            assert_eq!(
                (
                    first,
                    a.i(r, "release"),
                    a.i(r, "reaction"),
                    a.i(r, "changed")
                ),
                (600, 686, 714, 1458)
            );
            assert_eq!(a.i(r, "compare") - a.i(r, "release"), 809);
        }
        if branch == "late" {
            assert_eq!((first, a.i(r, "changed")), (1049, 1458));
        }
        let old = a.x(r, "r1");
        let v = a.x(r, "t1").hypot(old);
        assert!((b.x(scalar(978), branch) - old).abs() < 1e-14);
        assert!((b.x(scalar(1495), branch) - v).abs() < 1e-14);
        assert!((0.0..=1e-6).contains(&a.x(r, "i1")) && a.x(r, "i1") > 0.);
        let u = (v - 3. * old + 0.97065 - 0.368) * 1e6;
        assert_eq!((-20.0..16.).contains(&u), required);
        assert_eq!(a.i(r, "compare"), if required { 1495 } else { 0 });
        let y = 51. + i as f64 * 31.;
        p.text(6., y + 5., label, "start", INK, "");
        p.rule(x(-22.), y, x(25.), y, GRID, 1.);
        p.point(x(u), y, if required { SEA } else { RED }, required);
        p.text(743., y + 5., &format!("+{u:.2}"), "end", INK, "");
    }
    for u in [-20, -10, 0, 10, 16, 24] {
        p.tick(x(u as f64), 181., &u.to_string())
    }
    p.tick(412., 210., "Millionths above 0.368 at the original lamp");
    p
}

fn main() {
    let dir = Path::new("docs/paper");
    let mut args = std::env::args().skip(1);
    let write = match args.next().as_deref() {
        None => false,
        Some("--write") => true,
        _ => panic!("usage: report [--write]"),
    };
    assert!(args.next().is_none());
    for (name, plot) in [
        ("delay", refrain()),
        ("future", wake()),
        ("departure", vestige()),
        ("wait", ebb()),
        ("shafts", swell()),
        ("order", shuttle()),
        ("press", bellows()),
        ("recipient", harp()),
        ("wells", wells()),
        ("reading", lamp()),
    ] {
        plot.save(dir, name, write);
    }
    println!("Verified the ten measured figures for research edition 05");
}
