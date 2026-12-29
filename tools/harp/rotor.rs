//! Read both passive displays independently of the simulator. Work only
//! with the saved light, mechanical sections and calibration tables.
use std::{collections::BTreeMap, fs, path::Path};

const AXIAL: f64 = -0.03016342;
const SPIN: f64 = 0.397442;

struct Row<'a>(BTreeMap<&'a str, &'a str>);

impl Row<'_> {
    fn n(&self, key: &str) -> usize {
        self.0[key].parse().unwrap()
    }
    fn x(&self, key: &str) -> f64 {
        let x: f64 = self.0[key].parse().unwrap();
        assert!(x.is_finite());
        x
    }
    fn audit(&self) {
        assert_eq!(self.n("until"), 48 * self.n("n"));
        let errors = "energy_error p_error work_error local_error span_error route_error";
        for key in errors.split_whitespace() {
            assert!((0.0..5e-14).contains(&self.x(key)));
        }
        assert_eq!(self.x("unresolved"), 0.);
        assert_eq!(self.n("compression") > 0, self.x("peak") > 0.);
    }
}

fn rows(csv: &str, expected: usize) -> Vec<Row<'_>> {
    let mut lines = csv.lines();
    let header = lines.next().unwrap().split(',');
    let data: Vec<_> = lines
        .map(|line| Row(header.clone().zip(line.split(',')).collect()))
        .collect();
    assert_eq!(data.len(), expected);
    data
}

fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} vs {b}")
}

// Total absorbed energy fixes the source energy. Subtract the remaining
// translation to recover the rotation of the two unit rotors.
fn spin_squared(dose: f64, energy: f64) -> f64 {
    energy + (dose * dose - (energy - dose).powi(2)) / 1024.
}

fn pilot(pad: &[Row<'_>], planes: &[Row<'_>], trace: &[Row<'_>], original: &Row<'_>) {
    let mut counts = [0; 4];
    for r in pad {
        r.audit();
        let [n, c, j, a] = ["n", "compression", "reaction", "axial"].map(|k| r.n(k));
        assert_eq!(r.n("pair"), c);
        assert!(j >= c && (j == 0) == (c == 0));
        assert!(a == 0 || j > 0 && a >= j + 3 * n);
        assert_eq!([r.n("light"), r.n("spin")], [a; 2]);
        let trip = ["live", "bare"].map(|side| {
            let x = |k| r.x(&format!("{k}_{side}"));
            let hit = r.n(&format!("touch_{side}"));
            close(x("end"), (x("absorbed") - r.x("dose")) / 8., 1e-15);
            assert_eq!(x("end") - AXIAL, x("margin"));
            assert_eq!(hit > 0, x("margin") >= 0.);
            assert_eq!(x("inside") == 0., r.n(&format!("dark_{side}")) > 0);
            if r.0["case"] == "fitted" && matches!(n, 32 | 64) {
                let key = if side == "live" { "pad" } else { "free" };
                close(
                    spin_squared(r.x("dose"), x("absorbed")),
                    original.x(&format!("{key}_{n}")).powi(2),
                    1e-15,
                );
            }
            hit
        });
        assert!(trip[1] == 0 || trip[0] > 0);
        if trip[0] > 0 && trip[1] == 0 {
            assert!(a > 0 && trip[0] >= a)
        }
        if r.0["case"] == "fitted" {
            assert_eq!(trip.map(|v| v > 0), [n <= 64, n < 64]);
        }
        for (z, b) in counts
            .iter_mut()
            .zip([c > 0, a > 0, trip[0] > 0, trip[1] > 0])
        {
            *z += usize::from(b)
        }
        if n != 64 || !matches!(r.0["case"], "fitted" | "open" | "narrow" | "full" | "dim") {
            continue;
        }
        let same = |x: &&Row<'_>| x.0["case"] == r.0["case"] && x.n("n") == n;
        let mut state = BTreeMap::new();
        let mut energy = [0.; 2];
        let mut axis = [-r.x("dose") / 8.; 2];
        let mut words = [0; 2];
        let (mut prev, mut packet, mut changed) = (0, 0, 0);
        state.insert(0, (axis, [0.; 2]));
        for (i, p) in planes.iter().filter(same).enumerate() {
            let t = p.n("section");
            assert!(t > prev);
            packet += usize::from(t > prev + 1);
            prev = t;
            assert_eq!((p.n("packet"), p.n("plane")), (packet, i + 1));
            let mut spin = [0.; 2];
            for (j, side) in ["live", "bare"].into_iter().enumerate() {
                energy[j] += p.x(side);
                let v = p.x(&format!("axial_{side}"));
                assert!(v >= axis[j]);
                close(v, (energy[j] - r.x("dose")) / 8., 1e-15);
                words[j] += usize::from(v > axis[j]);
                if axis[j] < AXIAL && v >= AXIAL {
                    assert_eq!(t, trip[j]);
                    if j == 0 {
                        close(p.x("pad"), r.x("at_signal"), 1e-15);
                    }
                }
                axis[j] = v;
                spin[j] = p.x(&format!("spin_{side}"));
                close(
                    spin[j] * spin[j],
                    spin_squared(r.x("dose"), energy[j]),
                    1e-15,
                );
            }
            if changed == 0 && axis[0] != axis[1] {
                changed = t;
                assert_eq!((words[0], packet), (r.n("onset_word"), r.n("packet")));
                close(p.x("pad"), r.x("at_axial"), 1e-15);
            }
            state.insert(t, (axis, spin));
        }
        assert_eq!(changed, a);
        assert_eq!(words, [r.n("words_live"), r.n("words_bare")]);
        assert_eq!(axis, [r.x("end_live"), r.x("end_bare")]);
        for (i, p) in trace.iter().filter(same).enumerate() {
            let t = p.n("section");
            assert_eq!(t, (i + 1) * 8);
            let (_, (v, s)) = state.range(..=t).next_back().unwrap();
            assert_eq!(*v, [p.x("axial_live"), p.x("axial_bare")]);
            for (a, k) in s.iter().zip(["spin_live", "spin_bare"]) {
                close(*a, p.x(k), 6e-12)
            }
            close(p.x("source"), v[0] * v[0] / 16. + s[0] * s[0], 6e-12);
            let sum: f64 = ["strip", "skin", "light", "free_flight", "guides", "source"]
                .map(|k| p.x(k))
                .into_iter()
                .sum();
            close(sum, r.x("dose") + r.x("dose").powi(2) / 1024., 1e-11);
            assert!(p.x("pad") <= p.x("strip"));
            if c == 0 || t < c {
                assert_eq!(p.x("pad"), 0.);
                assert_eq!(p.x("q_live"), p.x("q_bare"));
            }
            let dark = r.n("dark_live");
            assert_eq!(p.x("light") == 0., dark > 0 && t >= dark);
        }
        let dates = match r.0["case"] {
            "narrow" => [1190, 1297, 0, 0, 0, 641],
            "full" => [0, 0, 0, 437, 437, 465],
            "dim" => [1333, 1546, 1975, 2007, 2007, 2190],
            "open" => [1333, 1546, 1975, 2010, 2498, 0],
            _ => [1333, 1546, 1975, 2010, 0, 2190],
        };
        assert_eq!([c, j, a, trip[0], trip[1], r.n("dark_live")], dates);
    }
    assert_eq!(counts, [336, 253, 211, 145]);
}

fn outcomes(r: &Row<'_>, suffix: &str) -> (bool, bool) {
    let [c, j, e, s, a, b] = [
        "compression",
        "reaction",
        "light",
        "spin",
        "dark_pad",
        "dark_free",
    ]
    .map(|key| r.n(&format!("{key}{suffix}")));
    (c > 0 && j >= c && e > j && s >= e, a > 0 && b > 0)
}

fn selection(fits: &[Row<'_>], tests: &[Row<'_>]) {
    let mut best = (f64::NEG_INFINITY, 0);
    let (mut eligible, mut positive) = (0, 0);
    for (i, r) in fits.iter().enumerate() {
        assert_eq!(r.n("id"), i);
        let [a, b] = ["free_32", "free_64"].map(|k| r.x(k));
        let [c, d] = ["pad_32", "pad_64"].map(|k| r.x(k));
        let lo = a.max(b) + 1.25 * (a - b).abs();
        let hi = c.min(d) - 1.25 * (c - d).abs();
        let m = ((lo + hi) * 5e5).round() / 1e6;
        let score = (m - lo).min(hi - m);
        assert_eq!(
            ["lower", "upper", "mark", "score"].map(|k| r.x(k)),
            [lo, hi, m, score]
        );
        let ok = m > 0.
            && ["_32", "_64"]
                .iter()
                .all(|s| outcomes(r, s) == (true, true));
        assert_eq!(r.n("eligible"), usize::from(ok));
        if ok {
            eligible += 1;
            positive += usize::from(score > 0.);
            if score > best.0 {
                best = (score, i);
            }
        }
    }
    assert_eq!((eligible, positive, best.1), (210, 37, 132));
    for (i, r) in fits.iter().enumerate() {
        assert_eq!(r.n("chosen"), usize::from(i == best.1))
    }
    let selected = &fits[best.1];
    assert_eq!(selected.x("mark"), SPIN);
    assert_eq!(
        ["gear", "yield_speed", "omega", "tap", "opening"].map(|k| selected.x(k)),
        [4., 0.025, 1.5, 0.25, 0.23]
    );
    let mut passed = Vec::new();
    let mut worst = f64::INFINITY;
    for r in tests {
        r.audit();
        assert_eq!(r.n("id"), best.1);
        assert_eq!(r.x("mark"), SPIN);
        let (chain, dark) = outcomes(r, "");
        let [n, live, free] = ["n", "trip_pad", "trip_free"].map(|k| r.n(k));
        let separates = chain && live >= r.n("spin") && free == 0;
        let pass = separates && dark;
        assert_eq!(
            ["chain", "separates", "settled", "pass"].map(|k| r.n(k)),
            [chain, separates, dark, pass].map(usize::from)
        );
        let study = r.0["study"];
        if matches!(study, "mesh" | "replay" | "coarsest") {
            for k in "dose tap opening edge gear yield_speed mu gap omega".split_whitespace() {
                assert_eq!(r.x(k), selected.x(k));
            }
        }
        for (side, date, sign) in [("pad", live, 1.), ("free", free, -1.)] {
            let x = |k| r.x(&format!("{k}_{side}"));
            close(
                spin_squared(r.x("dose"), x("absorbed")),
                x("end").powi(2),
                2e-15,
            );
            assert_eq!(date > 0, x("end") >= SPIN);
            assert_eq!(x("margin"), sign * (x("end") - SPIN));
            if study == "replay" {
                assert_eq!(x("end"), selected.x(&format!("{side}_{n}")))
            }
            if study == "mesh" {
                worst = worst.min(x("margin"))
            }
        }
        let hits = [live > 0, free > 0];
        match study {
            "replay" | "mesh" | "coarsest" => {
                assert_eq!(pass, n != 16);
                if pass {
                    passed.push(n)
                } else {
                    assert_eq!([live, free], [502, 503])
                }
            }
            "full" => assert!(live == 450 && free == 450 && live < r.n("reaction")),
            "open" => assert_eq!([live, free, r.n("dark_pad")], [2006, 2499, 0]),
            "sealed" | "narrow" | "disconnected" => assert_eq!(hits, [false, false]),
            "dose" | "share" | "dose_mesh" => {
                let d = if study == "share" {
                    r.x("tap")
                } else {
                    r.x("dose")
                };
                let delta = d / 0.25 - 1.;
                let fails = delta.abs() > 0.005
                    || (study == "dose" && d == 0.24975)
                    || (study == "dose_mesh" && (n == 24) == (delta > 0.));
                assert_eq!(
                    hits,
                    if fails {
                        [delta > 0.; 2]
                    } else {
                        [true, false]
                    }
                );
            }
            "opening" | "gear" | "gap" => assert!(pass),
            _ => panic!("unexpected study"),
        }
    }
    assert_eq!(passed, [32, 64, 24, 48, 56, 72, 96, 128, 192, 256]);
    close(worst, 0.00011341521, 2e-11);
}

// The table includes all changes of spin and every pad transition.
// Between transition samples the precise peak may be absent.
fn motion(tests: &[Row<'_>], trace: &[Row<'_>], episodes: &[Row<'_>]) {
    for n in [16, 24, 64, 128] {
        let r = tests
            .iter()
            .find(|v| v.n("n") == n && matches!(v.0["study"], "replay" | "mesh" | "coarsest"))
            .unwrap();
        let mut intervals = Vec::new();
        let mut pressed = false;
        let mut previous = [0.; 2];
        let mut absorbed = [0.; 2];
        let mut first = [0; 2];
        let mut last = None;
        for p in trace.iter().filter(|p| p.n("n") == n) {
            let t = p.n("section");
            assert!(last.map_or(t == 0, |k| t > k && t <= k + n / 8));
            last = Some(t);
            let pad = p.x("pad");
            assert!(pad >= 0. && pad <= p.x("held_live"));
            if pad > 0. && !pressed {
                intervals.push((t, 0, 0_f64))
            }
            if pad == 0. && pressed {
                intervals.last_mut().unwrap().1 = t
            }
            pressed = pad > 0.;
            if pressed {
                let v = intervals.last_mut().unwrap();
                v.2 = v.2.max(pad)
            }
            assert_eq!(p.n("episode"), intervals.len());
            for (i, (side, key)) in [("live", "pad"), ("slack", "free")].into_iter().enumerate() {
                let v = p.x(side);
                absorbed[i] += p.x(&format!("light_{side}"));
                close(v * v, spin_squared(0.25, absorbed[i]), 2e-14);
                assert!(v >= previous[i]);
                assert_eq!(p.n(&format!("touch_{side}")), usize::from(v >= SPIN));
                if previous[i] < SPIN && v >= SPIN {
                    assert_eq!(t, r.n(&format!("trip_{key}")));
                    if i == 0 {
                        close(pad, r.x("at_trip"), 1e-15)
                    }
                }
                assert_eq!(
                    p.x(&format!("remaining_{side}")) == 0.,
                    t >= r.n(&format!("dark_{key}"))
                );
                previous[i] = v;
            }
            let difference = [
                p.x("light_live") != p.x("light_slack"),
                previous[0] != previous[1],
            ];
            for (when, changed) in first.iter_mut().zip(difference) {
                if *when == 0 && changed {
                    *when = t
                }
            }
            if n == 64 && t == 2006 {
                assert_eq!((intervals.len(), pad), (3, 0.));
                close(p.x("held_live"), 0.002888647829788, 1e-15);
            }
        }
        assert_eq!(last, Some(48 * n));
        assert_eq!(first, [r.n("light"), r.n("spin")]);
        assert_eq!(previous, [r.x("end_pad"), r.x("end_free")]);
        assert_eq!(
            (intervals[0].0, intervals[0].1),
            (r.n("compression"), r.n("release"))
        );
        let mut peak = 0_f64;
        let mut events = episodes.iter().filter(|e| e.n("n") == n);
        for (i, &(a, b, high)) in intervals.iter().enumerate() {
            let e = events.next().unwrap();
            assert_eq!(
                [e.n("episode"), e.n("start"), e.n("release")],
                [i + 1, a, b]
            );
            assert!(high <= e.x("peak") * (1. + 1e-12));
            peak = peak.max(e.x("peak"));
        }
        assert!(events.next().is_none());
        assert_eq!(peak, r.x("peak"));
        if n == 64 {
            let dates = intervals
                .iter()
                .map(|&(a, b, _)| (a, b))
                .collect::<Vec<_>>();
            let expected = [
                (260, 541),
                (885, 1063),
                (1336, 1416),
                (2556, 2656),
                (2808, 0),
            ];
            assert_eq!(dates, expected);
            assert_eq!(
                [r.n("reaction"), first[1], r.n("trip_pad"), r.n("dark_pad")],
                [495, 944, 2006, 2449]
            );
        }
    }
}

pub(super) fn check(dir: &Path) {
    let [pad, planes, trace, fit, tests, rotor, engage] = [
        "pad",
        "pad_planes",
        "pad_trace",
        "balance_fit",
        "balance",
        "rotor",
        "engagements",
    ]
    .map(|name| fs::read_to_string(dir.join(format!("{name}.csv"))).unwrap());
    let fit = rows(&fit, 220);
    let tests = rows(&tests, 42);
    pilot(
        &rows(&pad, 368),
        &rows(&planes, 598),
        &rows(&trace, 1920),
        &fit[0],
    );
    selection(&fit, &tests);
    motion(&tests, &rows(&rotor, 2026), &rows(&engage, 22));
}
