#![forbid(unsafe_code)]
//! Check selected measurements and draw the print figures for the short paper.
//! Run at the repository root. Only --write replaces files. See docs/paper/sigbovik.

use std::fmt::Write;
use std::{env, fs};

// The archived instruments produce rectangular, unquoted, comma-separated fields.
// Select by header so that inserting a column cannot change the plotted variable.
struct Row<'a> {
    keys: &'a [&'a str],
    fields: Vec<&'a str>,
}
impl Row<'_> {
    fn get(&self, key: &str) -> &str {
        self.fields[self.keys.iter().position(|k| *k == key).unwrap()]
    }
    fn count(&self, key: &str) -> usize {
        self.get(key).parse().unwrap()
    }
    fn number(&self, key: &str) -> f64 {
        let v: f64 = self.get(key).parse().unwrap();
        assert!(v.is_finite());
        v
    }
}
fn read(path: &str, mut visit: impl FnMut(&Row)) {
    let data = fs::read_to_string(format!("docs/{path}.csv")).unwrap();
    assert!(!data.contains('"'));
    let mut lines = data.lines();
    let keys: Vec<_> = lines.next().unwrap().split(',').collect();
    for (i, k) in keys.iter().enumerate() {
        assert!(!keys[..i].contains(k));
    }
    for line in lines {
        let fields: Vec<_> = line.split(',').collect();
        assert_eq!(keys.len(), fields.len(), "{path}");
        visit(&Row {
            keys: &keys,
            fields,
        });
    }
}

fn plate(height: usize, title: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 {height}" role="img" aria-labelledby="title" lang="en">
<title id="title">{title}</title>
<g fill="#171717" font-family="Arial, sans-serif" font-size="18" text-anchor="middle">
"##
    )
}

// Separate hand rotations from accumulated free motion. An unreadable
// reverse interval must stay missing when the step is halved.
fn clocks() {
    let mut orders = Vec::new();
    let mut shorter = false;
    let mut extended = false;
    read("frames/clocks", |r| {
        let bias = r.number("bias");
        if r.get("pattern") != "aligned" || bias == 0. {
            return;
        }
        let bound = (1. - bias * bias) / (2. * bias.abs() * r.number("ticks"));
        assert!((r.number("age_bound") / bound - 1.).abs() < 1e-9);
        assert!(r.number("max_age") <= bound);
        if r.get("schedule") != "211" || r.count("n") != 32 || r.number("wind") != 0.4 {
            return;
        }
        match (r.get("bias"), r.count("ticks"), r.count("window")) {
            ("0.0002", 64, 2) => {
                orders.push(r.get("order").to_owned());
                assert_eq!(r.count("events_plus"), 25366);
                assert_eq!(r.get("stalled_plus"), "true");
                assert_eq!(format!("{:.5}", r.number("turns_plus")), "1.55811");
                assert_eq!(format!("{:.5}", r.number("asymmetry")), "0.19022");
            }
            ("0.0002", 128, 2) => {
                assert_eq!(r.count("events_plus"), 25366);
                assert_eq!((r.get("minus_turns"), r.get("asymmetry")), ("", ""));
                shorter = true;
            }
            ("0.00002", 64, 64) => {
                assert_eq!(r.count("events_plus"), 272086);
                assert_eq!(r.get("stalled_plus"), "true");
                extended = true;
            }
            _ => {}
        }
    });
    orders.sort();
    assert_eq!(orders, ["back", "front", "shuffled"]);
    assert!(shorter && extended);
    println!("Age bound checked. Three orders stall at 25,366 contacts.");
}

fn ring() -> String {
    let mut out = plate(
        289,
        "At 0, 25,088 and 25,366 contacts the ring has 10, 4 and 0 mutual choices.",
    );
    out.push_str(r##"<defs>
<path id="arrow" d="M-7 -111H7 M2 -116L7 -111L2 -106" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>
</defs>
"##);
    let mut found = 0;
    read("frames/waits", |r| {
        if r.get("pattern") != "aligned" || r.number("bias") != 0.0002 || r.get("schedule") != "211"
        {
            return;
        }
        let Some(i) = [0, 25088, 25366]
            .iter()
            .position(|&n| n == r.count("events"))
        else {
            return;
        };
        assert_eq!(found, i);
        found += 1;
        let w = r.get("choices").as_bytes();
        assert_eq!(w.len(), 32);
        assert!(w.iter().all(|b| b"RL".contains(b)));
        let mut pairs = 0;
        writeln!(
            out,
            r##"<g transform="translate({} 124)">
<circle r="92" fill="none" stroke="#aaa" stroke-width="1.3"/>"##,
            150 + 300 * i
        )
        .unwrap();
        for (j, &direction) in w.iter().enumerate() {
            let right = direction == b'R';
            let ready = if right {
                w[(j + 1) % 32] == b'L'
            } else {
                w[(j + 31) % 32] == b'R'
            };
            let colour = if ready { "#111" } else { "#4a4a4a" };
            let angle = j as f64 * 11.25;
            let sign = if right { 1 } else { -1 };
            writeln!(
                out,
                r##"<g transform="rotate({angle})"><use href="#arrow" color="{colour}" transform="scale({sign} 1)"/>"##
            ).unwrap();
            if ready && right {
                pairs += 1;
                out.push_str(
                    "<path d=\"M0 -92L17.95 -90.23\" stroke=\"#111\" stroke-width=\"6\"/>",
                );
            }
            let fill = if ready { "#111" } else { "white" };
            writeln!(
                out,
                r##"<circle cy="-92" r="4.6" stroke="#111" stroke-width="2" fill="{fill}"/></g>"##
            )
            .unwrap();
        }
        assert_eq!(pairs, r.count("ready"));
        assert_eq!(pairs, [10, 4, 0][i]);
        assert_eq!(w.iter().filter(|&&c| c == b'R').count(), [11, 27, 32][i]);
        assert_eq!(r.get("final") == "true", i == 2);
        if i == 2 {
            assert_eq!(format!("{:.5}", r.number("turn")), "1.55811");
        }
        writeln!(
            out,
            r#"<text font-family="Times New Roman,serif" font-size="52" y="5">{pairs}</text>
<text y="34">ready pairs</text>
<text y="149" font-weight="bold">{} contacts</text></g>"#,
            ["0", "25,088", "25,366"][i]
        )
        .unwrap();
    });
    assert_eq!(found, 3);
    out
}

fn silence() -> String {
    let mut signals = [vec![], vec![]];
    read("origin/silence", |r| {
        let Some(i) = ["pause", "crash"]
            .iter()
            .position(|&kind| r.get("case") == kind)
        else {
            return;
        };
        if r.count("seed") != 2 {
            return;
        }
        let k = r.count("k");
        assert_eq!(k, signals[i].len() + 1);
        signals[i].push(r.number("red"));
        if k <= 38 {
            assert_eq!(r.get("write_a") == "true", k == 38);
        }
        if k == 50 {
            assert_eq!(r.get("write_a"), "true");
            assert_eq!(r.count("writes_b"), 1 - i);
            assert_eq!(r.count("unrelated"), 1 - i);
        }
    });
    let [pause, crash] = signals;
    assert_eq!((pause.len(), crash.len()), (80, 80));
    assert_eq!(&pause[..51], &crash[..51]);
    assert!(pause[51] > 0.001 && crash[51] < 0.001);
    let mut out = plate(
        265,
        "Red absorption at A. Writes overlap at 50 in the pause trial. The readings first differ at 52.",
    );
    out.push_str(r##"<g text-anchor="end"><text x="74" y="39">0.01</text><text x="74" y="80">0.001</text>
<text x="74" y="121">0.0001</text><text x="74" y="162">10⁻⁵</text><text x="74" y="203">10⁻⁶</text></g>
<path stroke="#c1c1c1" d="M84 33H878 M84 115H878 M84 156H878 M84 197H878"/>
<path stroke="#444" stroke-width="1.6" stroke-dasharray="6 5" d="M84 74H878"/>
<text text-anchor="start" x="86" y="20">Red energy per interval</text>
<text x="485" y="63">threshold</text>
<path stroke="#555" stroke-width="1.3" d="M627 27V139"/>
<text x="627" y="20">Both write</text>
<text x="795" y="23">Pause</text><text x="806" y="140">Permanent stop</text>
"##);
    for (i, run) in [pause, crash].iter().enumerate() {
        let mut path = String::new();
        let mut points = String::new();
        let start = if i == 0 { 32 } else { 51 };
        for k in start..=58 {
            let x = 87 + (k - 32) * 30;
            let y = 33. - 41. * (run[k - 1].log10() + 2.);
            assert!((29.0..=207.).contains(&y));
            let op = if k == start { 'M' } else { 'L' };
            write!(path, "{op}{x} {y:.2}").unwrap();
            if i == 0 {
                writeln!(points, r#"<circle cx="{x}" cy="{y:.2}" r="4.5"/>"#).unwrap();
                if k % 2 == 0 {
                    writeln!(out, r#"<text x="{x}" y="234">{k}</text>"#).unwrap();
                }
            } else if k > 51 {
                writeln!(
                    points,
                    r##"<rect x="{}" y="{:.2}" width="9" height="9" fill="white" stroke="#111" stroke-width="2"/>"##,
                    x - 4,
                    y - 4.5
                ).unwrap();
            }
        }
        let dash = if i == 0 { "none" } else { "5 4" };
        writeln!(
            out,
            r##"<path d="{path}" stroke="#111" stroke-width="2.5" stroke-dasharray="{dash}" fill="none"/>
{points}"##
        ).unwrap();
    }
    out.push_str("<text x=\"477\" y=\"259\">Flash number on A's clock</text>\n");
    out
}

fn beat() -> String {
    let mut out = plate(
        247,
        "The common projection first exceeds 0.54 on step 351 after two half-unit contacts at 61 and 91.",
    );
    out.push_str(
        r##"<path d="M85 149H874 M85 218H874" stroke="#888"/>
<path d="M85 51.8H874" stroke="#444" stroke-width="1.8" stroke-dasharray="7 5"/>
<g text-anchor="end"><text x="71" y="58">0.54</text><text x="71" y="154">0</text>
<text x="71" y="179">0.02</text><text x="71" y="223">0</text></g>
<text x="85" y="22" text-anchor="start">Common projection P</text>
<text x="114" y="77">61</text><text x="176" y="77">91</text>
<text x="392" y="40">Yield</text><text x="715" y="22">First emission at 351</text>
<text x="95" y="190" text-anchor="start">Energy released per step Q</text>
"##,
    );
    let x = |step: usize| 85. + (step - 50) as f64 * 789. / 380.;
    let mut power = String::new();
    let mut light = String::new();
    let mut contacts = vec![];
    let mut first = None;
    let mut last = 0;
    let mut total = 0.;
    read("recall/course", |r| {
        if r.get("case") != "dark" {
            return;
        }
        last += 1;
        assert_eq!(last, r.count("step"));
        let p = r.number("projection");
        let q = r.number("return");
        let expected = (1. - (-64.0_f64 / 240.).exp()) * (p - 0.54).max(0.);
        assert!((expected - q).abs() < 2e-13);
        if q > 0. && first.is_none() {
            first = Some(last);
        }
        total += q;
        assert!((total - r.number("emitted")).abs() < 1e-12);
        if r.number("incoming") != 0. {
            assert_eq!(r.number("incoming"), 0.5);
            contacts.push(last);
        }
        if !(50..=430).contains(&last) {
            return;
        }
        let op = if last == 50 { 'M' } else { 'L' };
        write!(power, "{op}{:.2} {:.2}", x(last), 149. - 180. * p).unwrap();
        if q > 0. {
            write!(light, "M{:.2} 218v-{:.2}", x(last), q * 2200.).unwrap();
        }
    });
    assert_eq!(last, 2400);
    assert_eq!(contacts, [61, 91]);
    assert_eq!(first, Some(351));
    assert_eq!(format!("{total:.6}"), "0.453852");
    for k in contacts {
        writeln!(out, r##"<path stroke="#666" d="M{:.2} 83V149"/>"##, x(k)).unwrap();
    }
    writeln!(
        out,
        r##"<path d="M{:.2} 28V218" stroke="#444" stroke-dasharray="4 4"/>
<path d="{power}" stroke="#111" stroke-width="2.4" stroke-linejoin="round" fill="none"/>
<path d="{light}" stroke="#111" stroke-width="1.9"/>"##,
        x(first.unwrap())
    )
    .unwrap();
    for k in [50, 100, 150, 200, 250, 300, 350, 400] {
        writeln!(out, r#"<text x="{:.2}" y="241">{k}</text>"#, x(k)).unwrap();
    }
    out.push_str("<text x=\"870\" y=\"241\">Step</text>\n");
    out
}

fn comparisons() {
    let mut trials = 0;
    let mut comparisons = 0;
    read("origin/cover", |r| {
        if r.get("case") == "joined" {
            trials += 1;
            assert_eq!(
                (r.count("home"), r.count("reach"), r.get("same")),
                (24, 48, "true")
            );
            comparisons += r.count("compared");
        }
    });
    assert_eq!((trials, comparisons), (8, 17562));
    let mut overlaps = [0; 3];
    read("origin/service", |r| {
        if r.get("case") == "pause"
            && r.number("floor") == 0.001
            && r.count("marks") == 80
            && r.count("patience") == 3
        {
            overlaps[0] += 1;
            overlaps[1] += usize::from(r.count("both") > 0);
            overlaps[2] += usize::from(r.count("unrelated") > 0);
        }
    });
    assert_eq!(overlaps, [8, 6, 5]);
    println!("8 connected lifts, {comparisons} comparisons. In 8 pauses, 6 overlaps and 5 with unordered writes.");
}

// Check the archived counts over every step from 8.75 through 64, endpoints included.
fn divisions() {
    let mut found = [[false; 2]; 4];
    read("backaction/equal", |r| {
        if r.get("mode") != "matched" || r.get("code") != "+-" {
            return;
        }
        let i = [
            (160, 1280, 1),
            (240, 1920, 1),
            (240, 3840, 2),
            (480, 3840, 1),
        ]
        .iter()
        .position(|&grid| grid == (r.count("n"), r.count("rate"), r.count("lag")))
        .unwrap();
        let j = [(5, 5), (8, 2)]
            .iter()
            .position(|&counts| counts == (r.count("taps_a"), r.count("taps_b")))
            .unwrap();
        assert!(!found[i][j]);
        found[i][j] = true;
        assert_eq!(r.get("status"), "ok");
        assert_eq!(r.count("paid_taps"), 10);
        assert_eq!(r.count("at_visible_pair"), 2);
        assert!((r.number("cost") - 2. / 3.).abs() < 1e-12);
        assert_eq!(r.number("end"), 64.);
        let samples = (64.0 - 8.75) * r.number("rate") + 1.0;
        assert_eq!(r.number("steps"), samples);
        assert_eq!(r.count("e_dim"), r.count("steps"));
        assert!(r.number("a_one") > 8.75);
        if j == 0 {
            let t = r.number("a_two");
            assert!(t > r.number("a_one"));
            assert!((t - [14.690625, 11.8109375, 11.8145833333, 11.7638020833][i]).abs() < 1e-8);
        } else {
            assert_eq!(r.get("a_two"), "");
            assert_eq!(r.count("returned_ticks"), 0);
        }
    });
    assert_eq!(found, [[true; 2]; 4]);
    println!(
        "4 grids, equal optical withdrawal. 5 + 5 returns on all four, 8 + 2 on none through 64."
    );
}

fn readers() {
    let mut counts = [[0; 4]; 4];
    read("recall/scores", |r| {
        if r.count("digits") != 8 {
            return;
        }
        let i = match (r.get("group"), r.get("rule")) {
            ("base", "exact") => 0,
            ("shift", "exact") => 1,
            ("clock", "exact") => 2,
            ("clock", "near") => 3,
            _ => return,
        };
        for (value, k) in counts[i]
            .iter_mut()
            .zip(["attempts", "correct", "wrong", "outside"])
        {
            *value += r.count(k);
        }
    });
    assert_eq!(
        counts,
        [
            [90, 90, 0, 0],
            [90, 90, 0, 0],
            [90, 0, 0, 90],
            [90, 2, 88, 0]
        ]
    );
    println!(
        "Faster clock, 90 trials. Exact readout abstains 90 times. Nearest gives 88 wrong answers."
    );
}

fn main() {
    let write = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [arg] if arg == "--write" => true,
        _ => panic!("expected no arguments or --write"),
    };
    clocks();
    comparisons();
    divisions();
    readers();
    for (name, mut svg) in [("ring", ring()), ("silence", silence()), ("beat", beat())] {
        svg.push_str("</g>\n</svg>\n");
        let file = format!("docs/paper/sigbovik/{name}.svg");
        if write {
            fs::write(&file, &svg).unwrap();
        }
        let actual = fs::read_to_string(&file).unwrap();
        assert!(actual == svg, "stale {file}");
        println!("Verified {file}");
    }
}
