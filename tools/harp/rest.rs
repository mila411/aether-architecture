//! Reconstruct the incident velocities and the map from archived tables.
//! The integer checks here verify reported face inequalities. Rebuilding
//! the enclosures themselves requires the independent harp_rest executable.
use std::{collections::BTreeMap, fs, path::Path};

type Row<'a> = BTreeMap<&'a str, &'a str>;
const UNIT: i128 = 1 << 88;

fn rows(csv: &str, count: usize) -> Vec<Row<'_>> {
    let mut lines = csv.lines();
    let headers = lines.next().unwrap().split(',');
    let records: Vec<Row> = lines
        .map(|line| {
            let fields = line.split(',');
            assert_eq!(headers.clone().count(), fields.clone().count());
            headers.clone().zip(fields).collect()
        })
        .collect();
    assert_eq!(records.len(), count);
    records
}

fn n(r: &Row<'_>, name: &str) -> usize {
    r[name].parse().unwrap()
}
fn x(r: &Row<'_>, name: &str) -> f64 {
    let val: f64 = r[name].parse().unwrap();
    assert!(val.is_finite());
    val
}
#[track_caller]
fn close(a: f64, b: f64, t: f64) {
    assert!((a - b).abs() <= t, "{a:e} vs {b:e}, tolerance {t:e}");
}
fn energy(q: f64, p: f64) -> f64 {
    (q * q - 1.).powi(2) + 4. * p * p
}

// Stream the two waves from the stored section without invoking either
// propagator. The 112 velocities are the disconnected reference, before
// any impulses from the active strip are added.
fn road(section: &[Row<'_>], seed: &[Row<'_>]) -> f64 {
    let mut front = [[0.; 2]; 512];
    for (i, r) in section.iter().enumerate() {
        assert_eq!(n(r, "site"), i);
        front[i] = ["right", "left"].map(|k| {
            assert_eq!(r[k].len(), 16);
            let v = f64::from_bits(u64::from_str_radix(r[k], 16).unwrap());
            assert!(v.abs() < 1.);
            v
        });
    }
    let mut kept = seed.iter();
    let mut outside = 0_f64;
    for t in 352..768 {
        for (i, v) in front[224..288].iter().enumerate() {
            let speed = v[0] + v[1];
            if ((392..399).contains(&t) || (648..655).contains(&t)) && (28..36).contains(&i) {
                let r = kept.next().unwrap();
                assert_eq!((n(r, "tick"), n(r, "site"), x(r, "u")), (t, i, speed));
            } else {
                outside = outside.max(speed.abs())
            }
        }
        let old = front;
        for (j, v) in front.iter_mut().enumerate() {
            *v = [old[(j + 511) % 512][0], old[(j + 1) % 512][1]];
        }
    }
    assert!(kept.next().is_none() && outside < 0.118479);
    outside
}

fn boxes(data: &[Row<'_>], outside: f64) {
    for (i, r) in data.iter().enumerate() {
        let z = |key: &str| r[key].parse::<i128>().unwrap();
        let f = |key: &str| x(r, key);
        let ratio = |key: &str| z(key) as f64 / UNIT as f64;
        let fixed = i >= 3;
        assert_eq!(z("target"), [1, -1, -1, 1, -1][i]);
        assert_eq!(r["axis"], if fixed { "w" } else { "gear" });
        assert_eq!(z("bits"), if fixed { 26 } else { 29 });
        assert_eq!(z("radius"), UNIT >> z("bits"));
        for (raw, decimal) in [("f0", "f"), ("g0", "gear"), ("w0", "w")] {
            assert_eq!(z(raw), (f(decimal) * UNIT as f64) as i128);
            assert!(z(raw) > z("radius"));
        }
        assert_eq!(z("outside"), (outside * UNIT as f64) as i128);
        assert!((0.08575..0.08585).contains(&f("early")) && ratio("slack") > 0.00584);
        assert!(z("outside") + z("slack") < UNIT / 8);
        assert!(z("first_lower") > UNIT && z("neighbour_lower") > 0);
        assert!(ratio("first_lower") <= f("first") && ratio("neighbour_lower") <= f("neighbour"));
        let [a, b, c, d] = ["a", "b", "c", "d"].map(z);
        assert_ne!(a * d - b * c, 0);
        // Worst sign on each of the four faces of the parameter box.
        for keys in [
            ["c1", "x1", "y1", "r1", "margin1"],
            ["c2", "y2", "x2", "r2", "margin2"],
        ] {
            let [centre, main, cross, error, margin] = keys.map(z);
            assert!(error >= 0 && margin > 0);
            let width = cross.abs() + error;
            assert_eq!((centre + main - width).min(main - centre - width), margin);
            if fixed {
                assert!(margin as f64 > 1.34e-8 * UNIT as f64)
            }
        }
        if fixed {
            assert_eq!(z("g0"), 35 * UNIT / 32);
            let (first, other, residual, rounding) = if i == 3 {
                (5.54349, 0.00041427, 3.89e-29, 5e-32)
            } else {
                (6.13297, 0.00095399, 4.45e-28, 5e-31)
            };
            assert!(ratio("first_lower") > first && ratio("neighbour_lower") > other);
            close(f("residual"), residual, rounding);
        }
        // Rounded launches are separate from existence at unknown parameters.
        assert_eq!(f("omega"), f("f") / 64.);
        close(f("width") * f("omega"), f("w") * f("gear") / 8000., 1e-17);
        let h = energy(f("target") + f("offset"), f("speed"));
        assert!(f("residual") > 0. && f("residual") < 3e-26);
        // Normalized displacement was rounded before subtracting the target.
        close(h.sqrt(), f("residual").sqrt(), 5e-16);
        assert!(f("held") > 0. && n(r, "next_contact") == 905);
    }
}

fn map(cpu: &[Row<'_>], gpu: &[Row<'_>], blocks: &[Row<'_>], outside: f64) {
    let mut totals = [0; 5];
    let mut gap = f64::INFINITY;
    let mut best = (f64::INFINITY, 0, 0);
    let mut guards = [0_f64; 4];
    for (idx, (a, b)) in cpu.iter().zip(gpu).enumerate() {
        let f = idx + 16;
        assert_eq!([n(a, "f"), n(b, "f")], [f; 2]);
        assert_eq!(x(a, "outside"), outside);
        assert!(
            x(a, "bound") > 0.
                && x(a, "bound") < 0.001056
                && outside + x(a, "bound") < 0.125 - 0.0054
        );
        assert_eq!(a["states"].len(), 418);
        assert_eq!(a["states"], b["states"]);
        assert_eq!(n(a, "w"), n(b, "w"));
        for (name, tol) in [
            ("peak", 3.36e-10),
            ("margin", 1.11e-10),
            ("minimum", 8.41e-11),
            ("bound", 3.28e-16),
        ] {
            close(x(a, name), x(b, name), tol);
        }
        guards[idx / 256] = guards[idx / 256].max(x(b, "bound"));
        gap = gap.min(x(a, "margin"));
        let mut right = false;
        for pair in a["states"].as_bytes().chunks_exact(2) {
            let kind = match pair {
                b"LL" => 0,
                b"LO" => 1,
                b"OO" => 2,
                b"OL" => 3,
                b"OR" => 4,
                _ => panic!("unexpected state at f={f}"),
            };
            totals[kind] += 1;
            right |= kind == 4;
        }
        let w = n(a, "w");
        let min = x(a, "minimum");
        if right {
            assert!((16..=224).contains(&w) && (0.0..1.0).contains(&min));
            assert_eq!(a["states"].as_bytes()[2 * (w - 16) + 1], b'R');
            if min < best.0 {
                best = (min, f, w)
            }
        } else {
            assert_eq!((min, w), (-1., 0))
        }
    }
    assert_eq!(totals, [88404, 42198, 59758, 10330, 10191]);
    close(gap, 6.32e-6, 5e-9);
    assert_eq!((best.1, best.2), (30, 42));
    close(best.0, 2.75443e-6, 5e-12);
    for (i, r) in blocks.iter().enumerate() {
        let lo = 16 + 256 * i;
        assert_eq!((n(r, "start"), n(r, "stop")), (lo, (lo + 256).min(1025)));
        assert_eq!(x(r, "bound"), guards[i]);
        assert!(
            (0.0..3.56e-15).contains(&x(r, "root")) && (0.0..1.54e-14).contains(&x(r, "coast"))
        );
    }
}

fn shared(whole: &[Row<'_>], reduced: &[Row<'_>], cpu: &[Row<'_>], wells: &[Row<'_>]) {
    let (mut right, mut left) = (0, 0);
    for (idx, (a, b)) in whole.iter().zip(reduced).enumerate() {
        let (f, w) = (idx / 53 + 4, idx % 53 + 4);
        for r in [a, b] {
            assert_eq!((n(r, "frequency_id"), n(r, "width_id")), (f, w));
        }
        let row = &cpu[f * 4 - 16];
        assert_eq!(n(a, "n"), 32);
        assert_eq!(n(a, "contacts"), 2);
        assert_eq!(x(a, "omega"), f as f64 / 16.);
        assert_eq!(x(a, "d"), w as f64 / (2000. * x(a, "omega")));
        assert!(x(b, "bound") > 0. && x(b, "bound") <= x(row, "bound"));
        assert_eq!(a["first_energy"], a["before_energy"]);
        assert_eq!(n(a, "crossings") > 0, x(a, "first_right") > 0.);
        let pair = &row["states"].as_bytes()[8 * (w - 4)..][..2];
        right += usize::from(pair == b"OR");
        left += usize::from(pair == b"OL");
        for (phase, letter) in [("first", pair[0]), ("before", pair[0]), ("second", pair[1])] {
            let col = |s: &str| format!("{phase}_{s}");
            let q = x(a, &col("q"));
            let p = x(a, &col("p"));
            let e = x(a, &col("energy"));
            close(energy(q, p), e, 1.6e-10 * (1. + e));
            let side = if e > 1. { 0. } else { q.signum() };
            assert_eq!(x(a, &col("side")), side);
            assert_eq!(
                letter,
                if side == 0. {
                    b'O'
                } else if side > 0. {
                    b'R'
                } else {
                    b'L'
                }
            );
            if phase != "before" {
                close(e, x(b, &col("energy")), 4.83e-9);
                assert_eq!(b[col("side").as_str()].as_bytes(), [letter]);
            }
        }
        close(
            energy(x(b, "before_q"), x(b, "before_p")),
            x(b, "first_energy"),
            4.2e-12,
        );
        assert_eq!(a["second_side"], a["end_side"]);
        assert_eq!(n(a, "crossings") % 2 == 1, x(a, "end_q") > 0.);
        close(x(a, "work") - x(a, "refund"), x(a, "second_energy"), 3.5e-9);
    }
    assert_eq!((right, left), (175, 154));
    let mut checked = 0;
    for r in wells
        .iter()
        .filter(|r| r["n"] == "32" && r["mode"] == "keep")
    {
        let stage = match n(r, "t") {
            13 => "first",
            20 => "before",
            21 => "second",
            _ => continue,
        };
        let a = &whole[(n(r, "frequency_id") - 4) * 53 + n(r, "width_id") - 4];
        for k in ["q", "p", "energy", "side"] {
            close(x(r, k), x(a, &format!("{stage}_{k}")), 5.1e-11);
        }
        checked += 1;
    }
    assert_eq!(checked, 9);
}

pub(super) fn check(dir: &Path) {
    let files = [
        "rest_seed",
        "seed",
        "rest",
        "window",
        "accelerated",
        "blocks",
        "well_map",
        "overlap",
        "wells",
    ]
    .map(|name| fs::read_to_string(dir.join(format!("{name}.csv"))).unwrap());
    let [section, seed, rest, cpu, gpu, blocks, whole, reduced, wells] =
        files.each_ref().map(String::as_str);
    let outside = road(&rows(section, 512), &rows(seed, 112));
    boxes(&rows(rest, 5), outside);
    let cpu = rows(cpu, 1009);
    map(&cpu, &rows(gpu, 1009), &rows(blocks, 4), outside);
    shared(
        &rows(whole, 2809),
        &rows(reduced, 2809),
        &cpu,
        &rows(wells, 945),
    );
}
