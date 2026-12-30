//! Rebuild the preparation budget, charges and independent duration
//! inequalities using the printed data, including all erasure controls.
use super::{close, one, table, Row, KICK};
use std::collections::BTreeSet;

fn prefix(r: &Row, q: usize) -> bool {
    r.u("mesh") <= q && !matches!(r.s("design"), "cross" | "unwind")
}
fn falls() {
    let f = table("fall");
    let mut seen = BTreeSet::new();
    let mut complete = [(0, 0, 0); 5];
    for r in &f {
        let q = r.u("mesh");
        let law = r.s("law");
        assert!(seen.insert((q, law, r.s("design"), r.i("a"), r.i("c"), r.i("prior"))));
        let initial = r.f("initial_energy");
        let cost = r.f("mech") + r.f("path_left") + r.f("path_right") + r.f("pads") + r.f("lost");
        close(initial, cost, 1e-8);
        close(
            r.f("charge"),
            r.f("charge0") - r.f("flow_left") + r.f("flow_right") + r.f("geom_left")
                - r.f("geom_right"),
            1e-8,
        );
        let e = r.f("mech");
        let factor = if r.is("design", "unwind") { 8.5 } else { 2.5 };
        close(r.f("radius").powi(2), factor * (e + 1e-10 * (1. + e)), 2e-8);
        if r.i("blank_bound") >= 0 {
            assert!(r.f("radius") < 1.);
            for key in [
                "hand_first",
                "offset_first",
                "hand_back",
                "offset_back",
                "alone",
            ] {
                assert!(r.i(key) < r.i("blank_bound"));
            }
        }
        if law == "ideal" {
            close(r.f("charge"), r.f("charge0"), 1e-9);
            assert_eq!(r.f("path_left") + r.f("path_right"), 0.)
        }
        if matches!(law, "ideal" | "warm" | "cold") {
            assert_eq!(r.f("geom_left").abs() + r.f("geom_right").abs(), 0.)
        }
        if prefix(r, 16) {
            close(
                initial,
                10. * (r.f("a").powi(2) + r.f("c").powi(2)) + 0.5 * (KICK * r.f("prior")).powi(2),
                1e-9,
            );
            close(r.f("charge0"), 2. * (r.f("c") - r.f("a")), 1e-9);
        }
        if prefix(r, 4) {
            assert!(r.i("ends_blank") >= 0);
            let i = ["ideal", "cold", "warm", "swell", "flex"]
                .iter()
                .position(|x| *x == law)
                .unwrap();
            let n = &mut complete[i];
            n.0 += 1;
            if r.i("alone") >= 0 {
                n.1 += 1;
                assert!(r.i("alone") >= r.i("ends_blank"))
            }
            if r.i("blank_bound") >= 0 {
                n.2 += 1
            }
        }
    }
    assert_eq!(
        complete,
        [
            (216, 116, 20),
            (216, 84, 216),
            (216, 18, 216),
            (216, 20, 216),
            (216, 16, 216)
        ]
    );
    let traces = table("fall_trace");
    for r in &traces {
        let p = &f[r.u("id") - 1];
        close(
            p.f("initial_energy"),
            r.f("mech") + r.f("pad_heat") + r.f("path_heat") + r.f("lost"),
            1e-8,
        );
        close(
            r.f("charge"),
            p.f("charge0") - r.f("flow") + r.f("geometry"),
            1e-8,
        );
    }
    let sites = table("profiles");
    let mut profiles = 0;
    for p in f
        .iter()
        .filter(|r| traces.iter().any(|s| s.u("id") == r.u("id")))
    {
        let frame = one(&traces, |r| {
            r.u("id") == p.u("id") && r.u("n") == 64 * p.u("mesh") * p.u("horizon")
        });
        let h = 1. / (64. * p.f("mesh"));
        let mut heat = [0.; 2];
        let mut charge = 0.;
        let mut mech = 0.;
        for s in sites.iter().filter(|s| s.u("id") == p.u("id")) {
            profiles += 1;
            let i = s.u("road");
            heat[i] += 2. * h * s.f("heat");
            for (a, b) in [("out_f", "out_b"), ("inside_f", "inside_b")] {
                charge += h * (1. - 2. * i as f64) * (s.f(a) - s.f(b));
                mech += 4. * h * (s.f(a).powi(2) + s.f(b).powi(2));
            }
        }
        close(
            charge - frame.f("a") / 2. + frame.f("b") + frame.f("c") / 2.,
            p.f("charge"),
            1e-8,
        );
        close(heat[0], p.f("path_left"), 1e-9);
        close(heat[1], p.f("path_right"), 1e-9);
        assert!(mech <= p.f("mech") + 1e-9);
    }
    assert_eq!(profiles, sites.len());
}

// Compute the *minimum* energy at a forced crossing. Eliminating
// the other coordinates gives a second way to check a reported interval.
fn safe(r: &Row, t: f64) -> bool {
    let d = 3. + 0.5 * t * r.f("rate");
    let i = r.f("i32");
    let e = r.f("e32");
    let mut yes = true;
    for (w, target, field) in [(1., 1., "centre"), (0.5, 1., "ends")] {
        let mean = i * w / d;
        let width = 1.25 - w * w / d;
        let side = if w == 1. { 1. } else { -1. };
        let need = (i * i / d + (mean - target) * (mean - target) / width) * 0.5;
        yes &= side * (mean - target) > 0. && need > e + 1e-9 * (1. + e);
        if t == r.f("grant").max(0.) {
            close(
                (r.f(field) - mean).powi(2),
                (2. * (e + 1e-9 * (1. + e)) - i * i / d) * width,
                5e-7,
            );
            close(r.f("floor"), i * i / (2. * d), 3e-6);
        }
    }
    yes
}
fn retention() {
    for r in table("hold") {
        let grant = r.i("grant");
        let rate = if r.u("denom") == 0 {
            0.
        } else {
            0.75 * r.f("arms") * (1. + r.f("soft")) / r.f("denom")
        };
        close(rate, r.f("rate"), 1e-15);
        close(r.f("reach"), 3., 1e-12);
        assert!(r.f("ratio") <= 1.);
        let time = r.f("time") - 32.;
        let change = r.f("charge") - r.f("i32");
        assert!(change * change <= rate * time * (r.f("e32") - r.f("mech") + 1e-8) + 1e-10);
        if grant < 0 {
            assert!(!safe(&r, 0.));
            continue;
        }
        assert!(r.f("centre") > 1. && r.f("ends") < 1.);
        assert!(safe(&r, grant as f64));
        if rate > 0. {
            assert!(!safe(&r, grant as f64 + 1.));
            assert!(r.f("next_centre") <= 1. || r.f("next_ends") >= 1.);
        }
        if r.i("broken") >= 0 {
            assert!(r.i("broken") - r.i("start") > 64 * r.i("q") * grant);
        }
        if (1..=4096).contains(&r.u("denom")) {
            assert!(r.i("bound") >= 0)
        }
    }
}

fn geometry() {
    let t = table("shape");
    for r in &t {
        close(r.f("roughness") * r.f("energy_in"), r.f("change"), 1e-9);
        assert!((0.0..=1.).contains(&r.f("roughness")));
    }
    let mut last = f64::INFINITY;
    for q in [2, 4, 8, 16, 32] {
        let read = |law| one(&t, |r| r.is("law", law) && r.u("q") == q && r.i("c") == 1);
        let lag = read("lag");
        assert!((0.897..0.901).contains(&lag.f("peak_hand")));
        assert!(lag.f("roughness") < last);
        last = lag.f("roughness");
        if q >= 8 {
            assert!(read("flex").f("peak_hand") < 0.1)
        }
    }
    for r in table("ripple") {
        let p = &t[r.u("id") - 1];
        assert!(r.f("ab").abs().max(r.f("cb").abs()) <= p.f("peak_input") + 1e-8);
        assert!(r.f("hand").abs() <= p.f("peak_hand") + 1e-8);
    }
    let mut stretched = 0;
    let mut marked = 0;
    for r in table("sight") {
        assert!(r.f("dy") < 2e-14 && r.f("dv") < 2e-14);
        assert!(r.f("force_error") < 2e-12 && r.f("rate_error") < 3e-13);
        assert!(r.f("de") > 0.05 && r.f("clean_gap") > 0.02);
        close(r.f("drive_gap"), 4. * r.f("de"), 2e-10);
        assert_eq!(r.u("prefix") + 1, r.u("first_split"));
        assert!(r.f("offset_road") < 0.77);
        let strong = r.f("speed").abs() == 5.4375;
        assert_eq!(r.f("offset_skin") >= 1., strong);
        if strong {
            assert!(r.f("offset_skin") > 1.20);
            marked += 1;
        } else {
            assert!(r.f("offset_skin") < 0.1);
        }
        if r.f("swell") == 0. {
            assert_eq!(r.f("travel_effect"), 0.)
        } else {
            assert!(r.f("travel_effect") > 0.0005);
            stretched += 1
        }
    }
    assert_eq!(stretched, 72);
    assert_eq!(marked, 72);
}

pub fn check() {
    falls();
    retention();
    geometry();
    println!("Budgets · 864 softened releases, 57 finite-life tests and 108 observer pairs");
}
