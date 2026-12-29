//! Reconstruct local work, well histories and whole-strip budgets from the archive.
//! This verifier knows no optical delays or equations of the turning bodies.
use std::{collections::BTreeMap, f64::consts::PI, fs, path::Path};

type Row<'a> = BTreeMap<&'a str, &'a str>;
type Cuts<'a> = BTreeMap<(usize, usize, &'a str, usize), Row<'a>>;
const MATERIALS: [(usize, usize); 3] = [(14, 22), (14, 40), (19, 19)];

fn rows(text: &str) -> impl Iterator<Item = Row<'_>> {
    let mut lines = text.lines();
    let keys = lines.next().unwrap().split(',');
    lines.map(move |line| {
        let row: Row = keys.clone().zip(line.split(',')).collect();
        assert_eq!(row.len(), keys.clone().count());
        assert_eq!(row.len(), line.split(',').count());
        row
    })
}
fn i(r: &Row<'_>, k: &str) -> usize {
    r[k].parse().unwrap()
}
fn x(r: &Row<'_>, k: &str) -> f64 {
    let v = r[k].parse::<f64>().unwrap();
    assert!(v.is_finite());
    v
}
#[track_caller]
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a:e} vs {b:e}, tolerance {tol:e}");
}

// Coordinates are q/d and p/(mu omega d). The barrier is mu (omega d)^2/8.
fn well(q: f64, p: f64) -> f64 {
    4. * p * p + (q * q - 1.).powi(2)
}
fn side(q: f64, e: f64) -> f64 {
    assert!((1. - e).abs() > 1e-8);
    if e > 1. {
        0.
    } else {
        q.signum()
    }
}
fn state(r: &Row<'_>) -> [f64; 3] {
    let [q, p, e] = ["q", "p", "energy"].map(|k| x(r, k));
    close(well(q, p), e, 2e-9);
    assert_eq!(side(q, e), x(r, "side"));
    [q, p, e]
}

fn cuts(text: &str) -> Cuts<'_> {
    let mut table = Cuts::new();
    for r in rows(text) {
        let id = (i(&r, "width_id"), i(&r, "n"), r["mode"], i(&r, "t"));
        assert!(MATERIALS.contains(&(i(&r, "frequency_id"), id.0)));
        let [q, _, e] = state(&r);
        close(x(&r, "positive") - x(&r, "negative"), e, 2e-11);
        assert_eq!(i(&r, "left") + i(&r, "right") + i(&r, "free"), 2 * id.1);
        assert_eq!(i(&r, "crossings") % 2, usize::from(q > 0.));
        assert_eq!([x(&r, "light"), x(&r, "unresolved")], [0.; 2]);
        for k in ["energy_error", "p_error", "work_error"] {
            assert!((0.0..=1e-15).contains(&x(&r, k)))
        }
        assert!(table.insert(id, r).is_none());
    }
    assert_eq!(table.len(), 945);
    for (_, w) in MATERIALS {
        for n in [16, 24, 32, 48, 64, 96, 128, 192, 256] {
            let get = |mode, t| &table[&(w, n, mode, t)];
            let first = get("keep", 16);
            for m in ["keep", "loose", "replace"] {
                let mut prev = 0.;
                let mut history = [0; 3];
                for t in [13, 16, 20, 21, 24, 28, 29, 37, 45, 53, 61, 69, 77] {
                    if t <= 16 && m != "keep" {
                        continue;
                    }
                    let r = get(m, t);
                    let dates = ["first_right", "first_capture", "first_release"].map(|k| i(r, k));
                    for (old, new) in history.into_iter().zip(dates) {
                        assert!(new <= t * n && (old == 0 || new == old));
                    }
                    history = dates;
                    let [first_right, caught, released] = dates;
                    assert_eq!(first_right != 0, i(r, "crossings") > 0);
                    assert!(caught == 0 || (first_right > 0 && first_right <= caught));
                    if released == 0 {
                        assert_eq!(caught > 0, x(r, "side") == 1.)
                    } else {
                        assert!(caught > 0 && caught < released)
                    }
                    assert_eq!(
                        x(r, "carried"),
                        if m == "replace" {
                            x(first, "strip")
                        } else {
                            0.
                        }
                    );
                    if m == "loose" {
                        assert_eq!(i(r, "contacts"), 1);
                        assert_eq!(x(r, "net"), 0.);
                        close(x(first, "strip"), x(r, "strip"), 1e-16);
                    } else {
                        assert_eq!(i(r, "contacts"), 1 + (t - 13) / 8);
                        close(prev + x(r, "net"), x(r, "energy"), 2e-11);
                    }
                    prev = x(r, "energy");
                }
                let after = get(m, 21);
                if w == 40 {
                    assert_eq!(x(after, "side"), if m == "keep" { 0. } else { -1. });
                    assert_eq!(i(get(m, 28), "crossings"), usize::from(m == "keep"));
                    if m == "keep" {
                        assert_eq!(x(get(m, 29), "side"), 1.);
                    }
                } else {
                    let captured = m == "keep" && n > 16;
                    assert_eq!(
                        x(after, "side"),
                        if !captured {
                            0.
                        } else if w == 22 {
                            1.
                        } else {
                            -1.
                        }
                    );
                }
            }
        }
    }
    let catch = &table[&(22, 64, "keep", 21)];
    assert!(
        x(catch, "net") < -1.42 && x(catch, "strip") > x(&table[&(22, 64, "keep", 20)], "strip")
    );
    table
}

fn profiles(text: &str, cuts: &Cuts<'_>) {
    let mut sections = rows(text);
    for (f, w) in MATERIALS {
        let scale = (w as f64 / 2000.).powi(2) / (8. * 64.);
        for t in [13, 21, 28, 29, 37, 45, 53] {
            let summary = &cuts[&(w, 64, "keep", t)];
            let mut energy = 0.;
            let mut counts = [0; 3];
            for k in 0..128 {
                let r = sections.next().unwrap();
                assert_eq!(
                    ["frequency_id", "width_id", "n", "t", "site"].map(|a| i(&r, a)),
                    [f, w, 64, t, k]
                );
                assert_eq!(x(&r, "x"), (k as f64 + 0.5) / 64. - 1.);
                energy += state(&r)[2] * scale;
                counts[(x(&r, "side") + 1.) as usize] += 1;
                // A fresh second contact mirrors the other central site's first.
                if k == 63 || (k == 64 && t == 13) {
                    let target = if k == 63 {
                        summary
                    } else {
                        &cuts[&(w, 64, "replace", 21)]
                    };
                    for key in ["q", "p", "energy"] {
                        close(x(&r, key), x(target, key), 5.1e-11);
                    }
                }
            }
            assert_eq!(counts, ["left", "free", "right"].map(|k| i(summary, k)));
            close(energy, x(summary, "strip"), 2e-15);
        }
    }
    assert!(sections.next().is_none());
}

// Apply just the archived central impulse. Between samples the drive is
// zero. Solve for the midpoint velocity by substitution on the short
// intervals and check the balance against the measured signed transfer.
fn traces(text: &str, cuts: &Cuts<'_>) {
    let mut samples = rows(text).peekable();
    for (f, w) in MATERIALS {
        let tau = f as f64 / (16. * 64.);
        for mode in ["keep", "replace", "loose"] {
            let start = if mode == "keep" { 11 * 64 } else { 16 * 64 + 1 };
            let first = &cuts[&(w, 64, "keep", 16)];
            let (mut q, mut p) = (-1., 0.);
            let mut events = [0; 4];
            let mut paid = [0.; 2];
            let keys = ["first_right", "crossings", "first_capture", "first_release"];
            if mode == "loose" {
                [q, p] = ["q", "p"].map(|k| x(first, k));
                events = keys.map(|k| i(first, k));
                paid = ["positive", "negative"].map(|k| x(first, k));
            }
            for k in start..=53 * 64 {
                let sample = samples
                    .next_if(|r| r["mode"] == mode && i(r, "tick") == k && i(r, "width_id") == w);
                assert!(k % 4 != 0 || sample.is_some());
                let drive = sample.as_ref().map_or(0., |r| x(r, "drive"));
                let mut v = p + 0.5 * drive;
                for _ in 0..6 {
                    let y = q + tau * v;
                    v = p + 0.5 * drive - tau * (q + y) * (q * q + y * y - 2.) / 16.;
                }
                let positive = q > 0.;
                q += tau * v;
                p = 2. * v - p;
                if let Some(r) = sample {
                    assert_eq!((i(&r, "frequency_id"), i(&r, "n")), (f, 64));
                    let [y, z, _] = state(&r);
                    close(q, y, 2e-10);
                    close(p, z, 2e-10);
                    let delta = 8. * v * drive;
                    close(delta, x(&r, "transfer"), 3e-10);
                    paid[usize::from(delta < 0.)] += delta.abs();
                    (q, p) = (y, z);
                    if let Some(c) = cuts.get(&(w, 64, mode, k / 64)).filter(|_| k % 64 == 0) {
                        close(q, x(c, "q"), 5.1e-11);
                        close(p, x(c, "p"), 5.1e-11);
                        close(x(&r, "strip"), x(c, "strip"), 1e-15);
                        close(paid[0], x(c, "positive"), 3e-9);
                        close(paid[1], x(c, "negative"), 3e-9);
                    }
                }
                assert!(q.abs() > 1e-8);
                events[1] += usize::from((q > 0.) != positive);
                if q > 0. && events[0] == 0 {
                    events[0] = k;
                }
                let captured = side(q, well(q, p)) == 1.;
                if captured && events[2] == 0 {
                    events[2] = k;
                }
                if !captured && events[2] != 0 && events[3] == 0 {
                    events[3] = k;
                }
                if k % 64 == 0 {
                    if let Some(c) = cuts.get(&(w, 64, mode, k / 64)) {
                        assert_eq!(events, keys.map(|a| i(c, a)));
                    }
                }
            }
        }
    }
    assert!(samples.next().is_none());
}

fn variants(text: &str, cuts: &Cuts<'_>) {
    let mut seen = std::collections::BTreeSet::new();
    let mut totals = [0; 3];
    for r in rows(text) {
        let [f, w, n] = ["frequency_id", "width_id", "n"].map(|k| i(&r, k));
        let variant = r["variant"];
        assert!(seen.insert((f, w, n, variant)));
        close(x(&r, "d"), w as f64 * 16. / (2000. * f as f64), 1e-16);
        let [e, q, p, y, h] = [
            "first_energy",
            "before_q",
            "before_p",
            "second_q",
            "second_energy",
        ]
        .map(|k| x(&r, k));
        assert_eq!(x(&r, "second_side"), side(y, h));
        assert_eq!(x(&r, "first_side") == 0., e > 1.);
        assert_eq!(x(&r, "third_side") == 0., x(&r, "third_energy") > 1.);
        assert_eq!(x(&r, "light") > 0., variant == "pass");
        assert!(x(&r, "error") < 1e-15 && x(&r, "unresolved") == 0.);
        if matches!(variant, "none" | "take") {
            assert_eq!([e, h, x(&r, "third_energy")], [0.; 3]);
        }
        if variant != "pass" {
            close(e, well(q, p), 1e-9);
        }
        if variant != "base" {
            continue;
        }
        if MATERIALS.contains(&(f, w)) {
            for (from, to, t) in [
                ("first_energy", "energy", 13),
                ("before_q", "q", 20),
                ("before_p", "p", 20),
                ("second_energy", "energy", 21),
                ("crossings", "crossings", 28),
                ("third_energy", "energy", 29),
            ] {
                close(x(&r, from), x(&cuts[&(w, n, "keep", t)], to), 5.1e-11);
            }
        }
        if f.abs_diff(14) <= 2 && w.abs_diff(22) <= 2 && x(&r, "second_side") == 1. {
            totals[match n {
                32 => 0,
                64 => 1,
                128 => 2,
                _ => unreachable!(),
            }] += 1;
        }
    }
    assert_eq!(seen.len(), 387);
    assert_eq!(totals, [17, 16, 16]);
}

fn motion(text: &str, profile: &str) {
    let mut track = rows(text).peekable();
    let mut sites = rows(profile);
    for (name, omega) in [("eight", PI / 4.), ("sixteen", PI / 8.), ("free", 0.)] {
        let mut work = [0.; 6];
        let mut event = 0;
        let mut active = false;
        let (mut q, mut p) = (0., 0.);
        for k in 0..=48 * 64 {
            // The free midpoint map is a rotation in (omega q, p) and a drift at zero.
            let old = (q, p);
            let v = (2. * p - omega * omega * q / 64.) / (2. + 0.5 * (omega / 64.).powi(2));
            q += v / 64.;
            p = 2. * v - p;
            let Some(r) = track.next_if(|r| r["case"] == name && i(r, "section") == k) else {
                assert_ne!(k % 4, 0);
                active = false;
                continue;
            };
            let engaged = i(&r, "sites") > 0;
            event += usize::from(engaged && !active);
            active = engaged;
            assert_eq!(event, i(&r, "event"));
            if !active {
                assert_eq!(x(&r, "transfer"), 0.);
                close(q, x(&r, "q"), 1e-15);
                close(p, x(&r, "p"), 1e-15);
            }
            (q, p) = (x(&r, "q"), x(&r, "p"));
            close(q - old.0, (old.1 + p) / 128., 1e-16);
            work[event] += x(&r, "transfer");
            let held = x(&r, "held");
            close(held, work.iter().sum(), 1.1e-17);
            close(held, x(&r, "potential") + x(&r, "kinetic"), 1e-19);
            let total = ["held", "skin", "light", "guides", "escaped", "source"]
                .map(|a| x(&r, a))
                .iter()
                .sum();
            close(total, 0.25 + (0.25_f64 / 8.).powi(2) / 16., 3e-16);
            assert_eq!(x(&r, "light") == 0., k >= 641);
            if k < 1024 || k % 512 != 0 {
                continue;
            }
            let mut sums = [0.; 4];
            for j in 0..128 {
                let s = sites.next().unwrap();
                assert_eq!((s["case"], i(&s, "section"), i(&s, "site")), (name, k, j));
                assert_eq!(x(&s, "x"), (j as f64 + 0.5) / 64. - 1.);
                if j == 63 {
                    for key in ["q", "p"] {
                        assert_eq!(x(&s, key), x(&r, key));
                    }
                }
                let potential = (omega * x(&s, "q")).powi(2) / 128.;
                let kinetic = x(&s, "p").powi(2) / 128.;
                close(potential + kinetic, x(&s, "held"), 1e-19);
                let (a, b) = (x(&s, "w1"), x(&s, "w2"));
                if k <= 1536 {
                    close(a + b, x(&s, "held"), 1e-18);
                }
                for (sum, z) in sums.iter_mut().zip([potential, kinetic, a, b]) {
                    *sum += z;
                }
            }
            for (a, b) in
                sums.into_iter()
                    .zip([x(&r, "potential"), x(&r, "kinetic"), work[1], work[2]])
            {
                close(a, b, 1e-18);
            }
        }
        assert_eq!(event, 5);
        let ratio = 1. + work[2] / work[1];
        if name == "sixteen" {
            assert!((0.00017..0.000171).contains(&ratio));
        } else {
            assert!((3.98..3.99).contains(&ratio));
        }
    }
    assert!(track.next().is_none() && sites.next().is_none());
}

pub(super) fn check(dir: &Path) {
    let read = |name: &str| fs::read_to_string(dir.join(format!("{name}.csv"))).unwrap();
    let summaries = read("wells");
    let table = cuts(&summaries);
    profiles(&read("well_sites"), &table);
    traces(&read("well_trace"), &table);
    variants(&read("well_changes"), &table);
    motion(&read("motion"), &read("strip"));
}
