//! Checks on external work, conditional blanks, negative controls and
//! mechanical outputs. The bit is a nonzero slide. Dissipation can
//! continue to distinguish histories when the bit has collapsed.
use super::{close, one, table, Row, KICK};

fn boundary(r: &Row, old: &str, work: &str, new: &str) {
    close(r.f(old) - r.f("exported") + r.f(work), r.f(new), 2e-9);
    assert!(r.f("exported") >= -1e-10 && r.f(work) > 0.);
}
fn screen() {
    for r in table("touch") {
        for (field, peak, date) in [
            ("hand", "max_hand", "first_hand"),
            ("offset", "max_offset", "first_offset"),
        ] {
            assert!(r.f(field) <= r.f(peak));
            assert_eq!(r.f(peak) >= 1., r.i(date) > 0);
        }
        if matches!(r.s("keep"), "Mixed" | "PathHeat") {
            close(r.f("cost"), 0.5 * r.f("speed").powi(2), 1e-9)
        }
    }
    for r in table("tune") {
        close(r.f("speed") * r.f("mass").sqrt(), r.f("scale"), 1e-10);
        close(
            r.f("peak_radius").powi(2),
            2.5 * (r.f("mech") + 1e-10 * (1. + r.f("mech"))),
            1e-8,
        );
    }
    for r in table("stock") {
        assert!(r.f("force") < 16. && r.f("pre_peak") < 16.);
        if matches!(r.s("keep"), "Local" | "PathHeat") {
            close(r.f("energy"), 0.5 * KICK * KICK, 1e-9)
        }
    }
}
fn warmth() {
    let cases = table("reach");
    for r in &cases {
        boundary(r, "start", "work", "ready");
        if matches!(r.s("keep"), "Level" | "Flat") {
            close(r.f("heat"), 2.75, 1e-10);
            close(r.f("ready"), 2.75 + r.f("speed").powi(2) / 2., 1e-10);
        }
        assert_eq!(r.f("peak_offset") >= 1., r.i("first_offset") > 0);
        assert!(r.f("heat1") >= r.f("heat") - 1e-10);
    }
    for q in [2, 4, 8, 16, 32] {
        let case = |mode, c, speed| {
            one(&cases, |r| {
                r.u("mesh") == q
                    && r.is("keep", mode)
                    && r.i("a") == -1
                    && r.i("c") == c
                    && r.f("speed") == speed
                    && r.u("prior_time") == 64
                    && r.is("law", "warm")
            })
        };
        for mode in ["Level", "PathHeat"] {
            let a = case(mode, -1, 5.5625);
            let b = case(mode, 1, 5.5625);
            assert!(a.f("peak_offset") < 1. && b.f("peak_offset") > 1.);
            assert!(a.f("radius0").max(b.f("radius0")) < 0.005);
            assert!(a.f("near") < 0.001 && b.f("near") > 0.7);
        }
        let flat = case("Flat", 1, 5.5625).f("peak_offset");
        assert!(flat > 1.);
        close(flat, case("Flat", -1, 5.5625).f("peak_offset"), 1e-12);
        if q == 2 || q >= 16 {
            assert_eq!(case("PathHeat", -1, 5.625).f("peak_offset") > 1., q >= 16);
        }
    }
    for r in table("reach_trace") {
        close(r.f("force"), 4. * r.f("spring"), 3e-10);
        close(r.f("hand") - r.f("offset"), r.f("spring"), 2e-10);
        assert!(r.f("heat") >= 0.);
        let p = &cases[r.u("id") - 1];
        assert!(r.f("offset").abs() <= p.f("peak_offset") + 1e-9);
        if r.u("n") == 512 * p.u("mesh") {
            close(r.f("work"), p.f("work_b"), 1e-9)
        }
    }
}
fn bit(r: &Row) -> bool {
    let yes = r.i("slip") >= 0;
    assert_eq!(yes, r.f("dry") > 0.);
    assert!(r.f("peak") <= 1.);
    if yes {
        close(r.f("peak"), 1., 1e-11)
    }
    yes
}
fn slide() {
    let joint = table("joint");
    for r in &joint {
        boundary(r, "before", "cost", "after_kick");
        assert!(r.i("pre_slip") < 0);
        bit(r);
    }
    let trial = |q, limit, speed, keep| {
        one(&joint, |r| {
            r.u("q") == q
                && r.is("law", "warm")
                && r.i("a") == -1
                && r.i("c") == 1
                && r.f("limit") == limit
                && r.f("speed") == speed
                && r.is("keep", keep)
        })
    };
    for mode in ["PathHeat", "Local", "Together"] {
        let r = trial(16, 16., 5.4375, mode);
        assert_eq!(r.f("offset") > 1., mode == "Together");
    }
    assert!(bit(trial(2, 5.5, 5.5625, "Whole")));
    let mut intact = 0;
    for r in table("press") {
        boundary(&r, "previous", "work", "ready");
        close(
            r.f("ready"),
            r.f("output") + r.f("heat") + r.f("pad") + r.f("lost"),
            2e-9,
        );
        assert!(r.f("pre_radius") < 0.009 && r.i("pre_bound") > 0 && r.i("pre_slip") < 0);
        assert!(r.f("force_bound") < r.f("min_cap") && r.i("after_bound") > 0);
        close(
            r.f("force_bound").powi(2),
            8. * (r.f("output") + 1e-10 * (1. + r.f("output"))),
            1e-9,
        );
        if r.is("dose", "paid") {
            close(r.f("work"), 0.5 * KICK * KICK, 1e-9)
        }
        let same = r.i("a") == r.i("c");
        let mild = r.is("reader", "Mild");
        let expected = match r.s("keep") {
            "Whole" | "Both" => mild != same,
            "PathHeat" => !same || !mild,
            "NoPathHeat" | "Local" => same && !mild,
            "None" | "Motion" => !mild,
            _ => unreachable!(),
        };
        if r.is("keep", "Whole") {
            intact += 1;
            assert_eq!(r.f("exported"), 0.)
        }
        assert_eq!(bit(&r), expected, "press {}", r.u("id"));
    }
    assert_eq!(intact, 224);
}
fn repeat() {
    let all = table("again");
    for group in all.chunks_exact(7) {
        let get = |tag| one(group, |r| r.is("scene", tag));
        let first = get("first");
        let mild = first.is("reader", "Mild");
        for r in group {
            assert_eq!(
                (r.i("a"), r.i("c"), r.s("reader"), r.u("q")),
                (first.i("a"), first.i("c"), first.s("reader"), first.u("q"))
            );
            close(r.f("stock") - r.f("exported"), r.f("pre"), 1e-10);
            assert!(r.f("exported") >= 0.);
            close(r.f("pre") + r.f("work"), r.f("after") + r.f("lost"), 2e-9);
            close(r.f("work"), 0.5 * KICK.powi(2), 1e-9);
            assert!(r.f("pre_radius") < 0.016 && r.f("force_bound") < r.f("min_cap"));
        }
        assert_eq!(bit(get("wait")), bit(first));
        assert_eq!(bit(get("twice")), mild);
        if first.i("a") * first.i("c") != 0 {
            assert_eq!(bit(first), mild != (first.i("a") == first.i("c")));
        }
        if first.i("a") == 0 && first.i("c") == 0 {
            assert_eq!(bit(first), !mild)
        }
        for (tag, road, pads) in [
            ("idle_idle", "wait", "wait"),
            ("idle_used", "wait", "twice"),
            ("used_idle", "twice", "wait"),
            ("used_used", "twice", "twice"),
        ] {
            let r = get(tag);
            close(r.f("pre_path"), get(road).f("pre_path"), 1e-10);
            close(r.f("pre_local"), get(pads).f("pre_local"), 1e-10);
            close(r.f("stock"), get(road).f("pre") + get(pads).f("pre"), 1e-10);
        }
    }
}
pub fn check() {
    screen();
    warmth();
    slide();
    repeat();
    println!("Readout · 224 intact probes, 624 interventions and 24 sets of repeated reads");
}
