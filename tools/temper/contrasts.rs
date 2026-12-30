//! Controls with the same incoming signals, a different clock of arrest,
//! a reversed preparation or a different receiver.
use super::{close, one, outcomes::residual, table, Q};
use std::collections::{BTreeMap, BTreeSet};

fn neighbours() {
    let mut count = [0; 3];
    let mut materials = BTreeSet::new();
    for x in table("neighbours") {
        let t = x.i("fork");
        let loss = x.i("a_loss");
        let delay = 256 * x.i("q");
        let change = x.i("change");
        let b = x.i("b_back");
        let p = x.i("b_p_back");
        let induced = x.i("verdict") == 1;
        let screen = induced
            && x.f("a_p") > 1.
            && x.f("a_e") < 0.
            && x.i("a_slide") == -1
            && x.f("a_peak") < 1.
            && x.f("held_p") > 1.
            && t < loss
            && loss < change
            && (0..t).contains(&x.i("b_loss"))
            && (0..t).contains(&x.i("b_p_loss"))
            && p > change
            && x.i("h_p_back") == -1
            && x.f("work") > 0.;
        assert_eq!(screen, x.u("strict") == 1);
        let early = screen && b.min(p) > t + delay && b.max(p) < loss + delay;
        assert_eq!(early, x.u("before_loss") == 1);
        if screen {
            assert_eq!(change, t + delay + 1);
            assert_eq!(x.u("declining"), 1);
            assert_eq!(x.i("late_input"), loss + delay + 1);
            assert_eq!([x.i("late_y"), x.i("late_p")], [b, p]);
        } else {
            assert_eq!(x.i("late_input"), -1);
        }
        let clean = early
            && x.i("b_sign") == -1
            && x.i("p_sign") == -1
            && x.u("h_p_entries") == 1
            && [
                "p_opposite",
                "b_opposite",
                "h_slide",
                "h_opposite",
                "h_back",
            ]
            .iter()
            .all(|s| x.i(s) == -1);
        assert_eq!(x.u("clean"), usize::from(clean));
        if clean {
            materials.insert(["z", "ma", "mc", "ka"].map(|s| x.s(s).to_owned()));
        }
        for (i, match_case) in [induced, screen, clean].into_iter().enumerate() {
            count[i] += usize::from(match_case)
        }
    }
    assert_eq!(count, [381, 228, 208]);
    assert_eq!(materials.len(), 74);
    println!(
        "Neighbours · {count:?} · {} distinct material choices in the last group",
        materials.len()
    );
}
fn release() {
    let cases = table("unwind");
    for q in Q {
        let pick = |mode: &str, time, held| {
            one(&cases, |x| {
                x.u("q") == q && x.u("held") == held && x.u("time") == time && x.is("mode", mode)
            })
        };
        for mode in ["full", "constant_cap"] {
            let a = pick(mode, 28, 0);
            let b = pick(mode, 28, 1);
            assert_eq!(a.i("verdict"), 1);
            let cut = 1248 * q;
            let t = cut + 256 * q + 1;
            assert_eq!(a.u("change"), t);
            assert!(a.u("a_first") < cut && cut < a.u("a_loss") && a.u("a_loss") < t);
            assert!(a.f("ap") > 1. && a.f("ae") < 0. && a.f("a_flow") > 0.);
            assert!(a.i("a_slide") == -1 && a.i("b_slide") == -1 && b.i("a_slide") == -1);
            if mode == "constant_cap" {
                assert!(a.i("c_slide") == -1 && b.i("c_slide") == -1)
            }
            for (lost, back, opposite) in [
                ("b_loss", "b_back", "b_opposite"),
                ("b_p_loss", "b_p_back", "b_p_opposite"),
            ] {
                assert!(a.u(lost) < cut && a.u(back) > t && a.u(back) - 256 * q < a.u("a_loss"));
                assert_eq!([a.i(opposite), b.i(back), b.i(opposite)], [-1; 3]);
            }
            assert!(a.f("b_peak") > 1.04 && b.f("b_peak") < 0.9 && a.f("b_work") > 0.);
        }
        for held in [0, 1] {
            let long = pick("full", 96, held);
            assert!(long.i("verdict") == 0 && long.u("b_opposite") > 28 * 64 * q);
            let slow = pick("slow", 28, held);
            assert!(
                slow.i("b_back") < slow.i("change")
                    && slow.i("b_back") >= 0
                    && slow.i("b_p_back") == -1
            );
            for mode in ["no_heat_response", "elastic_b"] {
                assert_eq!(pick(mode, 28, held).i("b_back"), -1)
            }
        }
    }
    let data = table("release");
    let live = |t| one(&data, |x| x.u("held") == 0 && x.u("step") == t);
    let twin = |t| one(&data, |x| x.u("held") == 1 && x.u("step") == t);
    for x in &data {
        let t = x.i("step");
        for [y, e, p] in [["ay", "ae", "ap"], ["by", "be", "bp"], ["cy", "ce", "cp"]] {
            close(x.f(y) - x.f(e), x.f(p), 0.);
        }
        assert_eq!(x.i("emitted"), if t <= 4096 { -1 } else { t - 4096 });
        if x.is("held", "1") && t > 19968 {
            close(x.f("ap"), live(19968).f("ap"), 1e-12)
        }
    }
    assert!(live(22566).f("ap") < 1. && live(22566).f("ap") > 0.99);
    for key in ["by", "be", "bv", "bp", "tb", "ab", "cb"] {
        assert_eq!(live(24064).f(key), twin(24064).f(key))
    }
    assert!(live(24065).f("ab") < twin(24065).f("ab"));
    for (t, key) in [(25498, "by"), (25707, "bp")] {
        let x = live(t);
        assert!(x.f(key) <= -1. && x.f("emitted_p") > 1. && x.f("emitted_flow") < 0.);
    }
    close(live(25498).f("work"), 0.7384488186273304, 1e-12);
    assert!(live(27095).f("ap") <= -1.);
    assert!(twin(31818).f("by") >= 1. && live(33541).f("by") >= 1.);
}

fn warmth() {
    let rows = table("warmth");
    for group in rows.chunks(4) {
        let b = &group[0];
        let em = (b.f("y0").powi(2) + b.f("v0").powi(2) + 4. * b.f("e0").powi(2)) / 2.;
        let eh = b.f("skin0") + b.f("body0");
        for (i, x) in group.iter().enumerate() {
            residual(x);
            assert_eq!(x.s("mode"), ["both", "heat", "motion", "empty"][i]);
            close(x.f("export_m"), if i % 2 == 1 { em } else { 0. }, 1e-14);
            close(x.f("export_h"), if i >= 2 { eh } else { 0. }, 1e-14);
            for (label, export) in [("initial_m", "export_m"), ("initial_h", "export_h")] {
                close(x.f(label) + x.f(export), b.f(label), 1e-12);
            }
            close(
                x.f("invariant") - x.f("y0"),
                b.f("invariant") - b.f("y0"),
                1e-12,
            );
            if x.i("first") >= 0 {
                assert!((x.u("cut")..=2 * x.u("cut")).contains(&x.u("first")))
            }
        }
    }
    for q in Q {
        let pick = |f, mode: &str, prior| {
            one(&rows, |x| {
                x.u("flight") == f && x.is("mode", mode) && x.u("q") == q && x.i("prior") == prior
            })
        };
        let a = pick(64, "heat", 1);
        let b = pick(64, "heat", -1);
        for s in [
            "skin0", "body0", "first", "first_p", "sign", "sign_p", "work", "max", "min", "abs_p",
        ] {
            assert_eq!(a.s(s), b.s(s))
        }
        assert!(a.i("sign") == 1 && a.i("sign_p") == 1 && a.f("work") > 0.);
        assert!(pick(64, "motion", 1).f("max") < 0.81 && pick(64, "both", 1).f("max") > 1.);
        assert_eq!(pick(64, "empty", 1).f("max"), pick(64, "both", 0).f("max"));
        if matches!(q, 2 | 16) {
            assert_eq!(pick(8, "heat", 1).f("max") > 1., q == 16)
        }
    }
}
fn provenance() {
    let mut total = 0;
    let mut strands = 0;
    for x in table("mirror") {
        total += x.u("until");
        strands += x.u("unequal_strands");
        for k in [
            "unequal_drive",
            "unequal_receiver",
            "unequal_heat",
            "unequal_work",
        ] {
            assert_eq!(x.u(k), 0)
        }
    }
    assert_eq!((total, strands), (5_527_040, 2_665_984));
    for x in table("origins") {
        residual(&x);
        let paid = if x.is("site", "remote") { 2. } else { 2.5 };
        close(
            x.f("initial_m") + x.f("initial_h") + x.f("prep_loss"),
            x.f("prep_m") + paid,
            1e-12,
        );
        assert!(x.f("peak_e_diff") > 0.49 && x.f("peak_skin_diff") > 0.55);
        assert!(x.f("late_y_diff") > 0.15);
        if x.u("feedback") == 0 {
            assert!(x.f("peak_y_diff") < 1e-12 && x.f("peak_v_diff") < 1e-12);
        } else {
            assert!(x.f("peak_y_diff") > 0.3)
        }
    }
    for x in table("paths") {
        if x.u("tick") <= 1024 && x.is("feedback", "0") {
            let decay = (257f64 / 256.).powi(-(x.u("tick") as i32));
            close(x.f("drive_remote"), -2. * decay, 1e-13);
            close(x.f("e_local") - x.f("e_remote"), 0.5 * decay, 1e-13);
            close(x.f("y_local"), x.f("y_remote"), 1e-13);
            close(x.f("v_local"), x.f("v_remote"), 1e-13);
        }
    }
    println!("Mirrors · {total} equal B states, {strands} unequal incoming pairs");
}
fn events() {
    let rows = table("frames");
    let mut by_step = BTreeMap::new();
    for x in &rows {
        close(x.f("ay") - x.f("ae"), x.f("ap"), 0.);
        close(x.f("by") - x.f("be"), x.f("bp"), 0.);
        assert!(by_step
            .insert((x.s("name"), x.u("held"), x.u("step")), x)
            .is_none());
    }
    for event in table("events") {
        let x = by_step[&(event.s("name"), event.u("held"), event.u("step"))];
        let kind = event.s("kind");
        let v = x.f(&kind[..2]);
        assert_eq!(
            kind[2..].parse::<i64>().unwrap(),
            i64::from(v >= 1.) - i64::from(v <= -1.)
        );
        for k in ["ay", "ap", "by", "bp", "work"] {
            assert_eq!(event.f(k), x.f(k))
        }
        assert_eq!(event.f("arriving_a"), x.f("ab"));
        assert_eq!(event.f("arriving_c"), x.f("cb"));
    }
    let mut dates = [0; 2];
    let cuts = table("cuts");
    for x in &cuts {
        let c = x.i("verdict");
        if c != 0 {
            dates[usize::from(c < 0)] += 1;
            let t = x.u(if c == 1 { "b_back" } else { "h_back" });
            assert!(t >= x.u("first_change") && x.u("b_loss") < t);
        }
    }
    assert_eq!(dates, [216, 213]);
    // Control for the different copy times in the named presets. Nothing has
    // reached A through time 4, so the first 65 cuts act identically.
    for q in [4, 16, 32] {
        for n in 0..=128 {
            let cut = 4 * n * q;
            let run = |name: &str| {
                one(&cuts, |x| {
                    x.u("q") == q && x.u("cut") == cut && x.is("name", name)
                })
            };
            let quiet = run("quiet");
            let stop = run("stop");
            let reversal = quiet.i("verdict") == 1 && stop.i("verdict") == -1;
            assert_eq!(reversal, n <= 67);
            if n <= 64 {
                for x in [quiet, stop] {
                    assert_eq!(x.u("first_change"), 512 * q + 1);
                    assert_eq!(x.f("a_offset"), 0.);
                }
            }
            if reversal {
                assert!(quiet.i("b_p_back") > 0 && quiet.i("h_p_back") == -1);
                assert!(stop.i("b_p_back") == -1 && stop.i("h_p_back") > 0);
            }
            if n == 70 {
                assert_eq!([quiet.i("verdict"), stop.i("verdict")], [1, 0]);
            }
        }
    }
    let old = table("lamella");
    for x in &old {
        for k in ["d_momentum", "d_arm", "d_pad", "d_energy", "thermal_error"] {
            assert!(x.f(k).abs() < 1e-12);
        }
        close(x.f("end"), x.f("y") - x.f("e"), 1e-12);
    }
    let select = |rate: &str| {
        one(&old, |x| {
            x.is("name", "firm")
                && x.u("q") == 16
                && x.u("time") == 800
                && x.is("spring", "0")
                && x.is("rate", rate)
                && x.is("feedback", if rate == "0" { "0" } else { "1" })
        })
    };
    let wet = select("0.125");
    assert!(wet.f("e").abs() < 1e-9 && wet.f("end").abs() > select("0").f("end").abs());
}
pub(super) fn check() {
    neighbours();
    release();
    warmth();
    provenance();
    events();
}
