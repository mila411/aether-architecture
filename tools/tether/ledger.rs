//! Reconstruct energy, causal fronts, the delay obstruction and outcome
//! counts from the archive and the earlier optical road.
use super::*;

fn trials() -> BTreeMap<String, Row> {
    let mut input = BTreeMap::new();
    for part in ["", "reserve/"] {
        let text = fs::read_to_string(format!("docs/witness/{part}roads.csv")).unwrap();
        for row in parse(&text) {
            assert_eq!(row.u("valid"), 1);
            assert!(input.insert(row.key(3), row).is_none())
        }
    }
    assert_eq!(input.len(), 332);
    input
}
fn check_trial(r: &Row, b: &Row, t: &Row) {
    assert_eq!(r.key(6), b.key(6));
    let rate = r.u("q") * r.u("n");
    close(b.f("initial"), t.f("dose").powi(2) / 1024., 1e-18);
    close(b.f("light"), t.f("absorbed"), 1e-14);
    let mut energy = b.f("final");
    for k in [
        "guide",
        "rub",
        "brake",
        "slip",
        "stop",
        "projection",
        "sink",
    ] {
        assert!(b.f(k) >= 0.);
        energy += b.f(k)
    }
    close(energy, b.f("initial") + b.f("light"), 2e-14);
    for k in ["error", "drift", "dp", "residual", "impulse"] {
        assert!(b.f(k).abs() < 2e-14)
    }
    let strike = r.u("strike");
    assert_eq!(strike.div_ceil(r.u("q")), t.u("impact"));
    assert_eq!(
        &t["stop"],
        if r.f("speed") < 0. {
            "LIP"
        } else if r.f("speed") > 0. {
            "ROOF"
        } else {
            "-"
        }
    );
    if strike == 0 {
        assert_eq!(r.u("near") + r.u("far") + r.u("clear"), 0);
        assert_eq!(b.f("line"), 0.);
        return;
    }
    assert_eq!((r.f("time") * rate as f64).ceil() as usize, strike);
    let (l, d, uniform) = match &r["device"] {
        "short" | "short-sink" | "pure" | "short-pin" => (13, 8, true),
        "phantom" => (22, 10, true),
        "duet" => (21, 22, false),
        "slow" => (42, 16, false),
        "uniform" | "drag" => (21, 8, true),
        "echo" | "fixed" | "free" | "sink" | "reverse" | "ring" => (21, 8, false),
        k => panic!("unknown {k}"),
    };
    let start = strike + 1;
    let near = if &r["device"] == "short-sink" {
        0
    } else {
        start + 2 * (l + if uniform { d } else { 0 }) * rate / 16
    };
    assert_eq!(r.u("join"), start + l * rate / 16);
    assert_eq!(r.u("far"), start + (l + d) * rate / 16);
    assert_eq!((r.u("near"), r.u("pull")), (near, near));
    let c = r.u("clear");
    let x = r.f("x");
    assert_eq!(
        c,
        [r.u("positive"), r.u("negative")]
            .into_iter()
            .filter(|&t| t > 0)
            .min()
            .unwrap_or(0)
    );
    assert_eq!(r.f("low") <= -CLEAR, r.u("negative") > 0);
    assert_eq!(r.f("high") >= CLEAR, r.u("positive") > 0);
    if c > 0 {
        assert!(near > 0 && c >= near && x.abs() >= CLEAR && r.f("work") >= 0.2 * x * x);
        assert_eq!(x > 0., c == r.u("positive"));
    } else {
        assert_eq!(x, 0.)
    }
    let j = r.u("both");
    if j != 0 {
        assert!(r.u("moved") == r.u("far") && r.u("moved") < r.u("seat") && r.u("seat") <= j);
        assert!(
            r.u("halt") > strike && r.u("quiet") >= r.u("halt") && r.u("quiet") <= j && j < near
        );
        assert!(r.f("stored") > 0. && r.f("stored") <= 0.5 * r.f("speed").powi(2));
        assert!(b.f("stop") > 0.)
    }
    assert_eq!(
        r.u("stayed"),
        usize::from(j != 0 && c > j && (r.u("wake") == 0 || c < r.u("wake")))
    );
}

fn windows(w: &Row, v: &[Row]) {
    assert_eq!(v.len(), 4);
    let q = w.u("q");
    let deadline = (w.u("next").saturating_sub(1)) * q;
    let mut count = [0; 5];
    for (i, r) in v.iter().enumerate() {
        assert_eq!(&r["past"], PAST[i]);
        assert_eq!(w.key(5), r.key(5));
        let sign = if i < 2 { 1. } else { -1. };
        let oriented = r.f("speed") * sign < 0.;
        let correct = r.f("x") * sign >= CLEAR;
        let stayed = r.u("stayed") == 1;
        let isolated = oriented
            && correct
            && stayed
            && r.u("clear") <= deadline
            && r.u("both") > w.u("end_burst") * q;
        for (a, b) in count
            .iter_mut()
            .zip([r.u("strike") > 0, oriented, correct, stayed, isolated])
        {
            *a += usize::from(b)
        }
    }
    assert_eq!(
        count,
        ["paid", "oriented", "correct", "stayed", "isolated"].map(|k| w.u(k))
    );
    for (a, b) in [("quiet", "until"), ("both", "end"), ("read", "last")] {
        if w.u(a) == 0 {
            assert_eq!(w.u(b), 0);
            continue;
        }
        assert!(w.u(a) > w.u("end_burst") && w.u(a) <= w.u(b) && w.u(b) < w.u("next"));
        for r in v {
            if a == "read" {
                assert!(r.u("clear") > 0 && r.u("clear") <= w.u(a) * q)
            } else {
                assert!(r.u(a) > 0 && r.u(a) <= w.u(a) * q);
                assert!(r.u("near") == 0 || r.u("near") > w.u(b) * q);
                if a == "both" {
                    assert!(r.u("wake") == 0 || r.u("wake") > w.u(b) * q)
                }
            }
        }
    }
    if count[1] == 4 && &w["device"] == "echo" && w.main() {
        // A common first-return delay would have to exceed the time
        // from the earliest strike to the last reset and fit between
        // the latest strike and the final whole dark sample.
        let reset = v.iter().map(|r| r.u("quiet")).max().unwrap();
        let earliest = v.iter().map(|r| r.u("strike")).min().unwrap();
        let latest = v.iter().map(|r| r.u("strike")).max().unwrap();
        assert!(reset - earliest > deadline - latest);
    }
    assert_eq!(
        w.u("four"),
        usize::from(
            count[1] == 4 && count[2] == 4 && w.u("quiet") != 0 && w.u("read") > w.u("until")
        )
    );
    assert_eq!(w.u("four") + w.u("pair"), 0)
}
pub fn verify() {
    let src = trials();
    let a = table("runs");
    let b = table("ledger");
    let groups = table("windows");
    assert_eq!(a.len(), 4 * groups.len());
    let mut keys = BTreeSet::new();
    let mut counts = BTreeMap::new();
    for (r, l) in a.iter().zip(&b) {
        let k = format!("{},{},{}", &r["case"], &r["n"], &r["past"]);
        check_trial(r, l, &src[&k])
    }
    for (w, r) in groups.iter().zip(a.chunks_exact(4)) {
        assert!(keys.insert(w.key(5)));
        windows(w, r);
        if w.main() {
            let line = counts.entry(&w["device"]).or_insert([0usize; 8]);
            for (m, x) in line.iter_mut().zip([
                1,
                w.u("paid"),
                w.u("oriented"),
                w.u("correct"),
                w.u("stayed"),
                w.u("isolated"),
                usize::from(w.u("correct") == 4),
                usize::from(w.u("oriented") == 4),
            ]) {
                *m += x
            }
        }
    }
    assert_eq!(counts.len(), 15);
    for n in counts.values() {
        assert_eq!(&n[..3], &[83, 320, 223]);
        assert_eq!(n[7], 9);
    }
    assert_eq!(counts["echo"], [83, 320, 223, 198, 288, 196, 6, 9]);
    assert_eq!(counts["short"], [83, 320, 223, 198, 292, 198, 6, 9]);
    assert_eq!(counts["pure"], [83, 320, 223, 70, 209, 0, 0, 9]);
    println!(
        "Checked 332 incoming roads and {} mechanical trials",
        a.len()
    )
}
