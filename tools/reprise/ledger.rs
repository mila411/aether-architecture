//! Follow each incident plane into the heat and motion at the cut.
//! Reconstruct stop classes and dark windows from individual histories.
use super::*;

fn optical() -> BTreeMap<String, (usize, f64, i8)> {
    let mut inputs = BTreeMap::new();
    for root in ["docs/witness", "docs/witness/reserve"] {
        let roads = parse(&fs::read_to_string(format!("{root}/roads.csv")).unwrap());
        let p = parse(&fs::read_to_string(format!("{root}/planes.csv")).unwrap());
        let mut sums: BTreeMap<String, [f64; 4]> = BTreeMap::new();
        for plane in p {
            let e = sums.entry(plane.key(2)).or_default();
            for (i, key) in PAST.iter().enumerate() {
                let v = f64::from_bits(u64::from_str_radix(&plane[key], 16).unwrap());
                assert!(v >= 0. && v.is_finite());
                e[i] += v;
                if plane.base() && (1496..1974).contains(&plane.u("k")) {
                    assert_eq!(v, 0.)
                }
            }
        }
        for (j, r) in roads.iter().enumerate() {
            assert_eq!(&r["past"], PAST[j % 4]);
            assert_eq!(r.u("valid"), 1);
            let e = sums[&r.key(2)][j % 4];
            close(e, r.f("absorbed"), 1e-14);
            let total = e + r.f("dose").powi(2) / 1024.;
            let side = match &r["stop"] {
                "LIP" => -1,
                "ROOF" => 1,
                "-" => 0,
                _ => panic!("unknown stop"),
            };
            assert!(inputs
                .insert(r.key(3), (r.u("impact"), total, side))
                .is_none());
        }
    }
    assert_eq!(inputs.len(), 332);
    inputs
}

fn charge(r: &Row, events: &[Row], input: (usize, f64, i8)) {
    let (hit, total, side) = input;
    let name = &r["device"];
    let m = match name {
        "heavy" => 2.,
        "light" => 0.5,
        _ => 1.,
    };
    let e = if name == "soft" { 0.5 } else { 1. };
    let f = match name {
        "mixed" => 0.0003,
        "hold" => 0.02,
        _ => 0.,
    };
    let b = match name {
        "linear" => 0.,
        "stiff" => 4000.,
        _ => 3200.,
    };
    assert_eq!(hit, r.u("hit"));
    assert!(r.f("error") < 1e-12 && r.f("impulse") < 1e-15);
    let mut sum = r.f("stored");
    for col in ["impact", "seat_heat", "drag", "rub"] {
        assert!(r.f(col) >= 0.);
        sum += r.f(col)
    }
    close(sum, total, 1e-13);
    let y = r.f("y");
    relative(r.f("strain"), 0.225 * y * y + 0.25 * b * y.powi(4), 1e-14);
    if r.u("held") != 0 {
        assert!(r.f("u") == 0. && y != 0. && y.abs() * (0.45 + b * y * y) <= f);
    }
    if side == 0 {
        assert!(events.is_empty() && r.f("received") == 0. && r.u("held") == 0);
        return;
    }
    assert!(r.f("speed") * f64::from(side) > 0.);
    let mut seq = String::new();
    let mut last = 0.;
    let mut misses = 0;
    let mut impact = 0.;
    let mut first = 0.;
    let mut seat = 0.;
    let mut passes = 0;
    let mut work = 0.;
    let mut delivered = 0.;
    let mut available = 0.;
    let mut held_by_arm = 0.;
    for (i, d) in events.iter().enumerate() {
        let at = d.f("at");
        assert!(at > last && at <= 48. * r.f("n"));
        assert_eq!(at.ceil(), d.f("k"));
        last = at;
        let v = d.f("speed");
        let q = d.f("work");
        match &d["event"] {
            "strike" => {
                assert_eq!(i, 0);
                assert_eq!(at, r.f("at"));
                assert_eq!(v, r.f("speed"));
                assert_eq!(d.u("k"), hit);
                let frac = if name == "absorber" {
                    0.
                } else {
                    (1. + e) / (1. + m)
                };
                relative(q, 0.5 * m * (frac * v).powi(2), 1e-14);
                assert_eq!(q, r.f("received"));
                let loss = if name == "absorber" {
                    0.5 * v * v
                } else {
                    0.5 * m * (1. - e * e) / (1. + m) * v * v
                };
                impact += loss;
                available = q;
                // The pointer also retains its strain at the input face.
                let x: f64 = if v < 0. { 0.01 } else { 0.03652916731650427 };
                held_by_arm = 0.2 * x * x + 0.5 * v * v - loss - q;
            }
            "seat" => {
                if seat == 0. {
                    seat = at
                }
                assert_eq!(q, 0.);
                work += held_by_arm;
                held_by_arm = 0.;
            }
            "return" | "miss" => {
                if passes == 0 {
                    assert_eq!(at, r.f("first_pass"))
                }
                passes += 1;
                let kinetic = 0.5 * m * v * v;
                if f == 0. {
                    close(kinetic, available, 1e-16)
                } else {
                    assert!(kinetic <= available + 1e-16)
                }
                if &d["event"] == "miss" {
                    assert_eq!(q, 0.);
                    misses += 1;
                } else {
                    assert!(q > 0. && held_by_arm == 0.);
                    let loss = 0.5 * m * (1. - e * e) / (1. + m) * v * v;
                    relative(q, 0.5 * ((1. + e) * m * v / (1. + m)).powi(2), 1e-14);
                    if seq.is_empty() {
                        first = at;
                        assert_eq!(q, r.f("work_back"))
                    }
                    impact += loss;
                    available = kinetic - loss - q;
                    delivered += q + loss;
                    held_by_arm = q;
                    seq.push(if v > 0. { 'P' } else { 'N' });
                }
            }
            _ => panic!("missing contact law"),
        }
    }
    assert!(!events.is_empty());
    assert_eq!(seat, r.f("seat"));
    assert_eq!(first, r.f("back"));
    assert_eq!(r.u("misses"), misses);
    if seq.is_empty() {
        seq.push('-');
        assert_eq!(r.f("work_back"), 0.)
    }
    assert_eq!(&r["signs"], seq);
    close(
        r.f("received"),
        delivered + r.f("strain") + 0.5 * m * r.f("u").powi(2) + r.f("drag"),
        1e-15,
    );
    close(r.f("impact"), impact, 1e-16);
    close(r.f("seat_heat"), work, 1e-15);
}

fn overlap(g: &[Row], start: &str, last: &str) -> (usize, usize) {
    let a = g.iter().map(|v| v.u(start)).max().unwrap();
    let b = g.iter().map(|v| v.u(last)).min().unwrap();
    if b < a {
        (0, 0)
    } else {
        (a, b)
    }
}
fn verdict(g: &[Row], s: &Row, prefix: &str, col: &str) -> bool {
    let ((q, end), (v, last)) = (overlap(g, "quiet", "until"), overlap(g, "read", "last"));
    for (a, b) in [("quiet", q), ("until", end), ("read", v), ("last", last)] {
        assert_eq!(s.u(&format!("{prefix}{a}")), b);
    }
    let mut correct = true;
    let mut matched = true;
    for (i, r) in g.iter().enumerate() {
        let sign = if i < g.len() / 2 { 1. } else { -1. };
        correct &= r.f("speed") * sign < 0. && r.f("received") > 0.;
        matched &= r.f("first_pass") == r.f("back")
            && r.f("work_back") > 0.
            && r["signs"].starts_with(if r.f("speed") < 0. { 'P' } else { 'N' });
        if r.u("quiet") != 0 {
            assert!(
                r.f("quiet") >= r.f("seat")
                    && r.u("quiet") > s.u("end_burst")
                    && r.u("until") < s.u("next")
            );
        }
        if r.u("read") != 0 {
            assert!(r.f("read") >= r.f("back") && r.u("last") < s.u("next"));
        }
    }
    if g.len() == 4 {
        assert_eq!(
            (s.u("first"), s.u("matched")),
            (correct as usize, matched as usize)
        );
    }
    let ok = correct && matched && q > 0 && v > end;
    assert_eq!(s.u(col), ok as usize);
    ok
}
pub fn verify() {
    let input = optical();
    let runs = table("runs");
    let contacts = table("contacts");
    let windows = table("windows");
    assert_eq!(runs.len(), 4 * windows.len());
    let mut start = 0;
    let mut tally = [0; 5];
    for (g, s) in runs.chunks_exact(4).zip(windows) {
        for (r, p) in g.iter().zip(PAST) {
            assert_eq!(r.key(5), s.key(5));
            assert_eq!(&r["past"], p);
            let mut end = start;
            while end < contacts.len() && contacts[end].data[..6] == r.data[..6] {
                end += 1
            }
            charge(
                r,
                &contacts[start..end],
                input[&format!("{},{}", r.key(2), p)],
            );
            start = end;
        }
        assert_eq!(
            s.u("paid"),
            g.iter().filter(|x| x.f("received") > 0.).count()
        );
        assert_eq!(
            s.u("oriented"),
            g.iter()
                .enumerate()
                .filter(|(i, r)| if *i < 2 {
                    r.f("speed") < 0.
                } else {
                    r.f("speed") > 0.
                })
                .count()
        );
        assert_eq!(s.u("held"), g.iter().filter(|x| x.u("held") > 0).count());
        assert_eq!(
            s.u("marks"),
            g.iter()
                .enumerate()
                .filter(|(i, r)| r.u("held") > 0
                    && if *i < 2 {
                        r.f("y") <= -CLEAR
                    } else {
                        r.f("y") >= CLEAR
                    })
                .count()
        );
        assert_eq!(
            s.u("returns"),
            g.iter()
                .map(|x| x["signs"].trim_matches('-').len())
                .sum::<usize>()
        );
        assert_eq!(
            s.u("misses"),
            g.iter().map(|x| x.u("misses")).sum::<usize>()
        );
        let done = verdict(g, &s, "", "four");
        verdict(&g[1..3], &s, "pair_", "pair");
        if s.main() && &s["device"] == "recall" {
            tally[0] += 1;
            tally[1] += s.u("paid");
            tally[2] += s.u("oriented");
            tally[3] += usize::from(done);
            tally[4] += s.u("returns");
            assert_eq!(s.u("matched"), usize::from(&s["case"] != "narrow"))
        }
    }
    assert_eq!(start, contacts.len());
    assert_eq!(tally, [83, 320, 223, 9, 320]);
    println!("332 incoming histories, 320 paid nominal returns, 97 initial errors. Checked {} individual events",contacts.len());
}
