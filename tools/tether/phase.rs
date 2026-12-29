//! A second exchange control, including unaltered peaks, phase choices
//! and both directions. Every line compares one host to the other.
use super::*;

fn score(r: &Row) -> Option<f64> {
    assert_eq!(&r["status"], "ok");
    assert!(r.f("live") >= CLEAR && r.f("once") >= CLEAR);
    assert!(r.f("bare") <= 0. && r.f("late") == 0.);
    assert!(r.f("bare_high") < CLEAR && r.f("late_high") < CLEAR);
    assert!(r.f("balance").abs() < 2e-21 && r.f("error").abs() < 2e-17);
    assert!(r.f("nonadd") < 3e-19 && r.f("nonadd") >= 0.);
    let date = r.u(if &r["host"] == "bare" {
        "bare_tick"
    } else {
        "late_tick"
    });
    let q = r.u("q");
    assert!(date <= 1973 * q);
    assert_eq!(r.u("changed"), date + 84 * q + 1);
    assert_eq!(r.f("at_full"), r.f("x"));
    close(
        r.f("at_full"),
        r.f("at_pointer") + r.f("at_recipient") - r.f("at_line"),
        3e-19,
    );
    let (p, n) = (r.u("positive"), r.u("negative"));
    assert_eq!(p != 0, r.f("high") >= CLEAR);
    assert_eq!(n != 0, r.f("low") <= -CLEAR);
    let first = if p == 0 || n == 0 { p.max(n) } else { p.min(n) };
    assert_eq!(first, r.u("first"));
    if first == 0 {
        assert_eq!(r.f("x"), 0.)
    } else {
        assert!(first > date && first <= 48 * 64 * q);
        assert!(r.f("x").abs() >= CLEAR);
        assert_eq!(first == p, r.f("x") > 0.);
    }
    for (part, pos) in [
        ("line", "pos_line"),
        ("pointer", "pos_pointer"),
        ("recipient", "pos_recipient"),
    ] {
        assert_eq!(r.f(part) >= CLEAR, r.u(pos) != 0)
    }
    let bound = ["line", "pointer", "recipient", "bare_high", "late_high"]
        .into_iter()
        .map(|c| r.f(c))
        .fold(0f64, f64::max);
    if r.f("x") >= CLEAR && bound < CLEAR {
        assert!(first >= r.u("changed"));
        Some((r.f("high") / CLEAR - 1.).min(1. - bound / CLEAR))
    } else {
        None
    }
}
pub fn verify() {
    let all = table("phase");
    let mut matched = BTreeSet::new();
    let mut grid = BTreeSet::new();
    let mut firsts = [0; 2];
    let mut hits = [0; 2];
    let mut winner = None;
    let mut best = 0.;
    for pair in all.chunks_exact(2) {
        let a = &pair[0];
        let b = &pair[1];
        assert_eq!(a.key(8), b.key(8));
        assert_eq!((&a["host"], &b["host"]), ("bare", "late"));
        for k in ["energy", "impulse"] {
            assert_eq!(a.f(k), -b.f(k))
        }
        for k in ["live", "once", "bare", "late", "bare_high", "late_high"] {
            assert_eq!(a.f(k), b.f(k))
        }
        let (early, late) = (a.u("bare_tick"), a.u("late_tick"));
        let sc = [score(a), score(b)];
        if &a["pass"] == "grid" {
            assert!(a.main() && grid.insert(a.key(8)));
            let ages = [4, 16, 32, 48, 64, 88, 112, 136];
            assert!(ages.iter().any(|s| early == 7326 + 4 * s));
            assert!(ages.iter().any(|s| late == 7331 + 4 * s));
            for i in 0..2 {
                firsts[i] += usize::from(pair[i].f("x") >= CLEAR);
                if let Some(m) = sc[i] {
                    hits[i] += 1;
                    if m > best {
                        best = m;
                        winner = Some(&pair[i]);
                    }
                }
            }
            continue;
        }
        assert!(matched.insert(a.key(6)));
        assert_eq!((a.u("mass"), a.u("k"), a.f("g")), (24, 24, 0.525));
        match &a["pass"] {
            "shift" => {
                assert!(
                    early < late && sc[0].is_some() && a.f("energy") > 0. && b.f("x") <= -CLEAR
                );
                assert!(a.f("high") > 1.07 * CLEAR && a.u("negative") == 0);
                if a.main() {
                    assert_eq!(
                        (early, late, a.u("changed"), a.u("first")),
                        (7454, 7875, 7791, 8642)
                    );
                    close(a.f("high") / CLEAR, 1.0875969516993558, 1e-12);
                }
            }
            "younger" | "older" => {
                assert_eq!(early, late);
                assert_eq!((a.u("first"), b.u("positive")), (0, 0));
                let s = all
                    .iter()
                    .find(|r| {
                        &r["pass"] == "shift" && r.u("q") == a.u("q") && r["edge"] == a["edge"]
                    })
                    .unwrap();
                assert_eq!(
                    early,
                    s.u(if &a["pass"] == "younger" {
                        "bare_tick"
                    } else {
                        "late_tick"
                    })
                );
            }
            _ => panic!(),
        }
    }
    assert_eq!(
        (grid.len(), matched.len(), firsts, hits),
        (512, 30, [24, 5], [22, 2])
    );
    let best = winner.unwrap();
    let selected = all
        .iter()
        .find(|r| &r["pass"] == "shift" && r.main() && &r["host"] == "bare")
        .unwrap();
    assert_eq!(best.data[1..], selected.data[1..]);
    println!("Checked 512 pairs, 24 first positives requiring both ends and 30 phase controls");
}
