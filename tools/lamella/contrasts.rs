//! Check the controls against their counterparts and the claims against
//! all histories, including the missing first marks and the false reports.
use super::{one, table, Q};

pub(super) fn check() {
    let (runs, meta) = (table("trials"), table("events"));
    let get = |case: &str, q: usize, mode: &str| {
        let e = one(&meta, |r| {
            r.is("case", case)
                && r.is("mode", mode)
                && r.is("past", "mixed")
                && runs[r.u("id") - 1].u("q") == q
        });
        &runs[e.u("id") - 1]
    };
    let mut switches = [[0; 3]; 2];
    let mut equal = [0; 2];
    for (r, e) in runs.iter().zip(&meta) {
        if e.is("past", "equal") {
            if e.is("mode", "normal") {
                equal[0] += 1;
                assert_eq!(
                    (r.u("wave"), r.u("paid"), r.u("receipt"), r.f("work")),
                    (0, 0, 0, 0.)
                );
            } else {
                equal[1] += 1;
                assert!(r.u("receipt") > 0 && r.u("receipt") < r.u("wave"));
                assert_eq!(e.f("first_set") > 0., e.is("mode", "skew"));
                assert_eq!(r.u("read"), 0);
            }
        }
        for (i, (flag, side)) in [("prevent", "fixed"), ("induce", "live")]
            .into_iter()
            .enumerate()
        {
            if r.u(flag) == 0 {
                continue;
            }
            let when = (0..2)
                .map(|k| r.u(&format!("{side}{k}_back")))
                .max()
                .unwrap();
            assert!(r.u("reaction") > 0 && r.u("hand") >= r.u("reaction") && r.u("hand") < when);
            for k in 0..2 {
                assert!(r.f(&format!("{side}{k}_x")).abs() < 1.);
            }
            switches[i][0] += 1;
            switches[i][1] += usize::from(r.u("receipt") == 0);
            switches[i][2] += usize::from(r.u("receipt") > when);
        }
    }
    assert_eq!(equal, [15, 30]);
    assert_eq!(switches, [[72, 23, 0], [102, 21, 3]]);

    // The report rounds peaks to six places. Check the displayed values
    // too, as equality of the underlying tables cannot catch a transcription.
    let report = std::fs::read_to_string(format!("{}/REACTION.md", super::ROOT)).unwrap();
    for (label, mode, field) in [
        ("Locked", "normal", "fixed1_later"),
        ("Standard", "normal", "live1_later"),
        (
            "Same elasticity, high yield limit",
            "elastic",
            "live1_later",
        ),
        (
            "Reduced mass raised from 1/1024 to 1",
            "heavy",
            "live1_later",
        ),
    ] {
        let peak = |c| get(c, 16, mode).f(field);
        let write = if mode == "elastic" || field.starts_with("fixed") {
            "No"
        } else {
            "Yes"
        };
        let row = format!(
            "| {label} | {:.6} | {:.6} | {write} |",
            peak("firm"),
            peak("soft")
        );
        assert_eq!(report.lines().filter(|l| *l == row).count(), 1, "{row}");
    }

    for case in ["firm", "soft"] {
        let a = get(case, 16, "normal");
        for mode in ["elastic", "heavy", "swap"] {
            let r = get(case, 16, mode);
            assert!(r.f("work") > 0.);
            if mode == "swap" {
                assert_eq!(a.f("end_set"), -r.f("end_set"));
                assert_eq!(a.u("live1_back"), r.u("live0_back"));
                assert_eq!(a.u("fixed1_back"), r.u("fixed0_back"));
            } else {
                for k in ["fixed1_later", "fixed1_x", "fixed0_x"] {
                    assert_eq!(a.f(k), r.f(k))
                }
            }
            if mode == "elastic" {
                assert_eq!(r.u("receipt"), 0)
            }
            assert_eq!(r.u("prevent") + r.u("induce"), usize::from(mode != "heavy"));
        }
    }
    let s = table("shear");
    let search = std::fs::read_to_string(format!("{}/SEARCH.md", super::ROOT)).unwrap();
    for q in Q {
        let mut controls = [false; 2];
        let mut printed = [String::new(), String::new()];
        for (i, k) in [0.1875, 61.].into_iter().enumerate() {
            let t = one(&s, |r| {
                r.u("q") == q && r.u("until") == 192 * 64 * q && r.f("shear") == k
            });
            let r = get("firm", q, "normal");
            for key in [
                "row",
                "share",
                "bond",
                "viscosity",
                "strength",
                "compliance",
                "up",
                "tap",
                "z",
                "length",
                "mu",
                "k",
                "drag",
                "pad",
                "limit",
            ] {
                assert_eq!(t.s(key), r.s(key))
            }
            printed[i] = format!("{:.6} → {:.6}", t.f("fixed1_later"), t.f("live1_later"));
            controls[i] = t.u(if i == 0 { "induce" } else { "prevent" }) > 0;
        }
        let row = search
            .lines()
            .find(|l| l.starts_with(&format!("| {q} |")))
            .unwrap();
        let columns = row.split('|').map(str::trim).collect::<Vec<_>>();
        assert_eq!([columns[2], columns[4]], printed);
        assert_eq!(controls, [q >= 4, q >= 16]);
        assert_eq!(get("edge", q, "normal").u("prevent"), usize::from(q == 4));
    }
    let (ages, events, ends) = (table("after"), table("changes"), table("bounds"));
    let mut counts = [[0; 3]; 2];
    for (i, (a, e)) in ages.iter().zip(&events).enumerate() {
        let live = &ends[2 * i];
        let locked = &ends[2 * i + 1];
        let hold = live.u("held") * locked.u("held");
        let retained = live.u("retained");
        let j = usize::from(e.u("duration") == 800);
        counts[j][0] += 1;
        counts[j][1] += hold;
        counts[j][2] += retained;
        let q = a.u("q");
        let b = get(e.s("case"), q, "normal");
        for date in [
            "wave",
            "front",
            "receipt",
            "reaction",
            "hand",
            "live0_first",
            "fixed1_first",
            "live1_loss",
            "fixed1_loss",
        ] {
            assert_eq!(a.u(date), b.u(date));
        }
        if matches!(e.s("case"), "firm" | "soft") {
            assert_eq!(hold, 1);
            assert_eq!(a.u("prevent"), usize::from(e.is("case", "firm") && q >= 16));
            assert_eq!(a.u("induce"), usize::from(e.is("case", "soft") && q >= 4));
            for key in ["live0_x", "live1_x", "fixed0_x", "fixed1_x"] {
                assert!(a.f(key).abs() < 1.)
            }
            if q >= 8 {
                assert!(e.f("first_set") > 0. && a.f("end_set") < 0. && e.u("flips") == 1);
            }
        }
    }
    assert_eq!(counts, [[29, 26, 0], [25, 24, 25]]);

    let mirror = table("mirror");
    for case in ["base", "clear", "edge", "firm", "soft"] {
        for q in Q {
            for k in ["mirror", "common", "exchange", "unequal"] {
                let r = one(&mirror, |r| {
                    r.is("case", case) && r.u("q") == q && r.is("kind", k)
                });
                assert_eq!(r.u("until"), 2048 * q);
                assert!(r.u("inputs") > 0);
                match k {
                    "mirror" | "common" => {
                        assert_eq!(
                            (r.u("state"), r.u("cost"), r.u("difference"), r.f("gap")),
                            (0, 0, 0, 0.)
                        );
                        if k == "mirror" {
                            assert!(r.f("a_peak") > 0.);
                            assert_eq!(r.i("a0_sign"), -r.i("b1_sign"));
                            assert_eq!(r.u("a1_back"), r.u("b0_back"));
                        } else {
                            assert_eq!(r.f("a_peak"), 0.);
                        }
                    }
                    "exchange" => assert!(r.u("state") > 0 && r.u("cost") == 0),
                    _ => {
                        assert!(r.u("first") > 0 && r.u("first") < 1704 * q + 1 && r.f("gap") > 0.)
                    }
                }
            }
        }
    }
    println!("Common inputs, changes of sign, single-variable controls and later travel agree");
}
