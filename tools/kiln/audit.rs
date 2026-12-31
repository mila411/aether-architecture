//! Reconstruct the local energy budgets, the thresholds and two
//! independent thermal predictions from the numerical records.
use super::{close, near, one, table, Row, BUDGET, CAP, DOSE, WORK};
fn sum(r: &Row, keys: &[&str]) -> f64 {
    keys.iter().map(|k| r.f(k)).sum()
}
fn same(r: &Row, t: &Row, keys: &[&str]) -> bool {
    keys.iter().all(|k| r.s(k) == t.s(k))
}
fn initial(r: &Row) -> f64 {
    10. * (r.i("a").pow(2) + r.i("c").pow(2)) as f64
}
fn radius(m: f64) -> f64 {
    (2.5 * (m + 1e-10 * (1. + m))).sqrt()
}

fn predecessor(reads: &[Row]) {
    let old = super::parse(include_str!("../../docs/skein/again.csv"));
    let mut count = 0;
    for r in reads {
        if !r.is("boundary", "pinned") || (r.i("a") > 0 && r.u("q") != 2) {
            continue;
        }
        let scene = match r.s("phase") {
            "first" => "first",
            "repeat" => "twice",
            "late" => "wait",
            _ => continue,
        };
        let t = one(&old, |x| {
            same(r, x, &["a", "c", "q"]) && x.is("reader", r.s("press")) && x.is("scene", scene)
        });
        assert_eq!(t.i("slip").max(0), r.i("first"));
        for (now, then) in [
            ("dry", "dry"),
            ("m1", "mech"),
            ("defect", "lost"),
            ("work", "work"),
        ] {
            close(r.f(now), t.f(then), 5.1e-13);
        }
        count += 1;
    }
    assert_eq!(count, 48);
}
fn budgets() {
    let reads = table("reads");
    predecessor(&reads);
    let books = table("books");
    assert_eq!(reads.len(), books.len());
    for (r, b) in reads.iter().zip(&books) {
        assert!(same(
            r,
            b,
            &["boundary", "q", "press", "a", "c", "sign", "phase"]
        ));
        assert!(r.f("error") < BUDGET);
        near(r.f("radius0"), radius(r.f("m0")));
        near(r.f("radius1"), radius(r.f("m1")));
        near(r.f("t0"), b.f("s0b") / 8.);
        near(r.f("t1"), b.f("s1b") / 8.);
        for k in ["0", "1"] {
            let heat = ["s", "b", "p"]
                .into_iter()
                .flat_map(|x| {
                    let names = if x == "p" { "ac" } else { "abc" };
                    names.chars().map(move |c| b.f(&format!("{x}{k}{c}")))
                })
                .sum::<f64>();
            near(heat, r.f(&format!("h{k}")));
        }
        for (j, net) in [
            ("a", b.f("aa")),
            ("b", sum(b, &["ab", "cb"])),
            ("c", b.f("cc")),
        ] {
            let v = |key: &str| b.f(&format!("{key}{j}"));
            near(v("s1") - v("s0"), v("s") + net - v("g"));
            near(v("b1") - v("b0"), v("d") + v("g") + v("r") - v("v"));
            if j != "b" {
                near(v("p1") - v("p0"), v("p") - net - b.f(&format!("{j}b")));
            }
        }
        near(
            r.f("generated"),
            sum(b, &["sa", "sb", "sc", "da", "db", "dc", "pa", "pc"]),
        );
        near(r.f("returned"), sum(b, &["ra", "rb", "rc"]));
        near(r.f("vented"), sum(b, &["va", "vb", "vc"]));
        let returns = matches!(r.s("boundary"), "closed" | "vent");
        near(r.f("returned"), if returns { r.f("defect") } else { 0. });
        if !r.is("boundary", "vent") {
            assert_eq!(r.f("vented"), 0.);
        }
        if r.is("boundary", "pinned") {
            for key in ["aa", "ab", "cc", "cb"] {
                assert_eq!(b.f(key), 0.);
            }
            assert_eq!(r.f("bias1"), 0.);
        }
        near(r.f("m0") - r.f("m1"), sum(r, &["generated", "defect"]));
        near(
            r.f("h1") - r.f("h0"),
            sum(r, &["generated", "returned"]) - r.f("vented"),
        );
        assert_eq!(r.u("first") > 0, r.f("dry") > 0.);
        assert!(r.f("dry") <= b.f("sb") + 1e-12);
        if matches!(r.s("phase"), "write" | "wait") {
            near(r.f("work"), 0.);
        } else {
            near(r.f("work"), WORK);
        }
    }
    let mut closed = [0; 2];
    let chunks = reads.chunks_exact(5);
    assert!(chunks.remainder().is_empty());
    for g in chunks {
        let [w, t, x, z, y] = g else { unreachable!() };
        for (r, phase) in g.iter().zip(["write", "wait", "first", "repeat", "late"]) {
            assert!(
                same(w, r, &["boundary", "q", "press", "a", "c", "sign"]) && r.is("phase", phase)
            );
        }
        if initial(w) == 20. && w.is("boundary", "closed") {
            let mild = w.is("press", "Mild");
            closed[usize::from(mild)] += 1;
            assert_eq!(x.f("dry") + y.f("dry"), 0.);
            assert_eq!(z.f("dry") > 0., mild);
            assert!([x, y, z].iter().all(|s| s.f("future") < 0.028));
        }
        near(w.f("m0"), initial(w));
        for (before, after) in [(w, t), (w, x), (x, z), (t, y)] {
            near(before.f("m1") + after.f("work"), after.f("m0"));
            for key in ["h", "bias", "span", "rms", "t"] {
                near(before.f(&format!("{key}1")), after.f(&format!("{key}0")));
            }
        }
    }
    assert_eq!(closed, [20, 20]);
    println!("Skein. 48 common responses and 40 pairs of closed single reads checked.");
    let age = table("age");
    let mut previous = f64::INFINITY;
    for q in [2, 4, 8] {
        let [a, o] = [-1, 1].map(|sign| {
            one(&age, |x| {
                x.u("q") == q
                    && x.is("boundary", "export")
                    && x.u("time") == 256
                    && x.i("c") == sign
            })
        });
        let gap = a.f("mean") - o.f("mean");
        near(
            gap * 222.,
            o.f("defect") - a.f("defect") + o.f("motion") - a.f("motion"),
        );
        assert!(gap > 0. && gap < previous);
        previous = gap;
    }
    for r in age {
        let e = initial(&r);
        close(r.f("motion") + r.f("generated") + r.f("defect"), e, BUDGET);
        close(
            r.f("heat") + r.f("vented") - r.f("returned"),
            r.f("generated"),
            BUDGET,
        );
        let h = 8. * sum(&r, &["skin_a", "skin_b", "skin_c"])
            + 64. * sum(&r, &["body_a", "body_b", "body_c"])
            + sum(&r, &["path_a", "path_c"]);
        near(h, r.f("heat"));
        near(h / 222., r.f("mean"));
        near(r.f("radius"), radius(r.f("motion")));
        assert!(r.f("error") < BUDGET);
    }
}
fn transport() {
    let mut err = 0_f64;
    for r in table("packet") {
        let h = 1. / (64. * r.f("q"));
        let p = r.f("stream");
        let rho = (1. + h * r.f("scatter")).recip();
        let n = r.u("n");
        let cross = (1..n)
            .map(|i| (n - i) as f64 * rho.powi(i as i32))
            .sum::<f64>();
        let var = 4. * h * h * (n as f64 * p + 2. * p * p * cross);
        near(r.f("time"), n as f64 * h);
        near(r.f("mean"), 0.);
        assert!(n < 48 * r.u("q") && r.f("error") < BUDGET);
        err = err.max((r.f("variance") - var).abs());
        near(r.f("variance"), var);
        near(r.f("energy"), 1.);
        assert!(r.f("minimum") >= 0. && r.f("motion") == 0.);
    }
    println!("Packet second moment. Largest absolute discrepancy {err:e}.");
    let flux = table("flux");
    let mut rms = 0.;
    for r in &flux {
        let n = r.u("n");
        let h = 1. / (64. * r.f("q"));
        near(r.f("time"), n as f64 * h);
        near(r.f("motion"), 0.);
        near(r.f("heat"), 20.);
        if n == 0 {
            assert_eq!(r.f("span"), 0.);
            rms = r.f("rms");
        } else {
            assert!(r.f("rms") <= rms + 1e-13);
            rms = r.f("rms");
        }
        if n == 1 {
            near(
                r.f("tb"),
                20. / 222. + h * (r.f("left") + r.f("right")) / (16. * (1. + h)),
            );
        }
        if r.i("retain") == 0 {
            assert_eq!(r.f("span"), 0.);
            close(r.f("rms"), (r.f("heat") / 222. - 20. / 222.).abs(), 1e-29);
        }
        if r.i("retain") == 1 {
            let mirror = one(&flux, |x| {
                same(x, r, &["q", "a", "c", "n"]) && x.i("retain") == -1
            });
            for key in ["ta", "tb", "tc"] {
                near(r.f(key) + mirror.f(key), 40. / 222.);
            }
            near(r.f("rms"), mirror.f("rms"));
            if n > 0 {
                assert!(r.f("span") > 0.);
            }
        }
    }
}
fn gate() {
    let g = table("gate");
    let mut lower = 0_f64;
    let mut upper = f64::INFINITY;
    let mut cases = 0;
    let mut omitted = 0;
    for r in &g {
        let dose = DOSE * r.f("scale");
        for k in ["w1", "wl", "w2"] {
            near(r.f(k), dose);
        }
        for (n, d) in [("n1", "dry1"), ("nl", "dryl"), ("n2", "dry2")] {
            assert_eq!(r.u(n) > 0, r.f(d) > 0.);
        }
        if matches!(r.s("mode"), "test" | "high") {
            near(r.f("e1"), initial(r) + dose);
            near(r.f("el"), initial(r) + dose);
            near(r.f("e2"), initial(r) + 2. * dose);
        }
        if !matches!(r.s("mode"), "high" | "test") {
            let slide = match r.s("mode") {
                "slow" | "turn" | "vent" | "creep" | "still" => false,
                "fast" | "straight" => true,
                "export" => r.i("a") != r.i("c"),
                _ => unreachable!(),
            };
            assert_eq!(r.f("dry2") > 0., slide);
        }
        if !r.is("mode", "test") {
            continue;
        }
        if initial(r) != 20. {
            omitted += 1;
            assert_eq!(sum(r, &["dry1", "dryl", "dry2"]), 0.);
            continue;
        }
        let high = one(&g, |x| {
            x.is("mode", "high") && same(r, x, &["q", "a", "c", "sign", "scale"])
        });
        assert_eq!(
            sum(high, &["write_dry", "wait_dry", "dry1", "dryl", "dry2"]),
            0.
        );
        for branch in [
            [("wait_peak", "wait_dry"), ("peakl", "dryl")],
            [("peak1", "dry1"), ("peak2", "dry2")],
        ] {
            for (peak, dry) in std::iter::once(("write_peak", "write_dry")).chain(branch) {
                assert_eq!(high.f(peak) > CAP, r.f(dry) > 0.);
                if r.f(dry) > 0. {
                    break;
                }
                near(high.f(peak), r.f(peak));
            }
        }
        if r.f("scale") != 1. {
            continue;
        }
        assert!(r.f("r0") < 1. && r.f("rl") < 1. && r.f("r1") < 1.);
        assert!(r.f("future") < CAP && high.f("future") < CAP);
        assert_eq!(sum(r, &["write_dry", "wait_dry", "dry1", "dryl"]), 0.);
        assert_eq!(r.f("dry2") > 0., r.i("a") != r.i("c"));
        for k in ["write_peak", "wait_peak", "peak1", "peakl", "future"] {
            lower = lower.max(high.f(k));
        }
        if r.i("a") == r.i("c") {
            lower = lower.max(high.f("peak2"));
        } else {
            upper = upper.min(high.f("peak2"));
        }
        cases += 1;
    }
    assert_eq!((cases, omitted), (22, 10));
    assert!(lower < CAP && CAP < upper);
    println!(
        "{cases} intact settings. Common sufficient cold-cap interval ({lower:.10}, {upper:.10})."
    );
}
fn interventions() {
    let prior = table("prior");
    for r in &prior {
        near(
            20. - r.f("removed_motion") + r.f("added_heat") - r.f("removed_heat"),
            r.f("m0") + r.f("h0"),
        );
        near(
            r.f("total"),
            sum(r, &["m0", "h0", "extra2"]) + 2. * DOSE - r.f("rest2"),
        );
        assert_eq!(r.u("first") > 0, r.f("dry2") > 0.);
        assert!(r.f("future") < CAP && r.f("error") < BUDGET);
        assert_eq!(r.f("dry1"), 0.);
        let lost = matches!(r.s("control"), "even" | "flat_after" | "bias" | "reverse");
        assert_eq!(r.f("dry2") > 0., lost || r.i("a") != r.i("c"));
        if r.is("control", "even") {
            let other = one(&prior, |x| {
                same(r, x, &["q", "a", "control"]) && x.i("c") == -r.i("c")
            });
            // The mean uses the measured sum of the section energies.
            // Account for its rounding even in an exactly flat field.
            close(r.f("rms0"), (r.f("h0") / 222. - 20. / 222.).abs(), 1e-29);
            for k in ["m0", "span0", "bias0"] {
                assert_eq!(r.f(k), 0.);
            }
            for k in [
                "dry1", "peak1", "span1", "bias1", "t1", "dry2", "peak2", "first", "total",
            ] {
                assert_eq!(r.s(k), other.s(k));
            }
            assert!(r.f("span1") > 0. && r.f("dry2") > 0.);
        }
    }
    for r in table("edits") {
        near(
            r.f("before") - r.f("removed_motion") + r.f("added_heat") - r.f("removed_heat"),
            r.f("motion") + r.f("heat"),
        );
        near(r.f("work"), DOSE);
        near(r.f("total"), sum(&r, &["motion", "heat", "work"]));
        assert_eq!(r.u("first") > 0, r.f("dry") > 0.);
        let opposed = r.i("a") != r.i("c");
        let slide = match r.s("control") {
            "late" | "added" | "subtracted" | "no_primer_skin" => false,
            "flat" | "skin_only" | "same_skin" => true,
            "intact" | "rest" | "thermal" | "no_current" => opposed,
            "swap_skin" => !opposed,
            _ => unreachable!(),
        };
        assert_eq!(r.f("dry") > 0., slide);
        assert!(
            r.f("hand") < 1. && r.f("offset") < 1. && r.f("future") < CAP && r.f("error") < BUDGET
        );
        if !matches!(r.s("control"), "intact" | "late") {
            assert_eq!(r.f("motion"), 0.);
        }
        if !matches!(r.s("control"), "intact" | "late" | "rest" | "subtracted") {
            near(r.f("heat"), 20. + DOSE);
        }
    }
    let timing = table("delay");
    assert_eq!(timing.iter().filter(|r| r.f("dry") > 0.).count(), 81);
    for r in timing {
        let before = 20. + if r.is("primer", "true") { DOSE } else { 0. };
        near(sum(&r, &["motion", "heat"]), before);
        near(r.f("radius"), radius(r.f("motion")));
        near(r.f("total"), before + DOSE);
        assert!(r.f("future") < CAP && r.f("error") < BUDGET);
        if r.is("primer", "false") {
            assert_eq!(r.f("dry"), 0.)
        }
        assert_eq!(r.u("first") > 0, r.f("dry") > 0.);
    }
}
fn horizon() {
    let f = table("front");
    let shifted = f
        .iter()
        .filter(|r| r.u("tick_a") != r.u("tick_o"))
        .collect::<Vec<_>>();
    assert_eq!(shifted.len(), 2);
    assert!(shifted
        .iter()
        .all(|r| r.u("q") == 4 && r.u("tick_a").abs_diff(r.u("tick_o")) == 1));
    for r in &f {
        let h = 1. / (64. * r.f("q"));
        let k = r.u("cells");
        let width = 2. * h * k as f64;
        near(width, r.f("width"));
        near(r.f("export_a"), r.f("added_a"));
        near(r.f("export_o"), r.f("added_o"));
        let rho = (1. + h).recip();
        let mut signal = (r.f("aa") - r.f("oa") + r.f("ac") - r.f("oc")) * rho;
        for _ in 0..k {
            signal *= 0.25 * (1. + rho);
        }
        let edge = h * signal / 16.;
        close(edge, r.f("predicted"), 1e-10 * edge.abs());
        close(edge, r.f("edge"), 5e-16);
        assert_eq!(sum(r, &["early_a", "early_o", "late_a", "late_o"]), 0.);
        assert!(r.f("dry_a") > 0. && r.f("dry_o") > 0. && r.f("future") < CAP);
        if width == 3. {
            for key in ["cone", "first", "sensitive", "gap2", "gap8", "predicted"] {
                near(r.f(key), 0.);
            }
            assert_eq!(r.f("dry_a"), r.f("dry_o"));
        } else {
            assert_eq!(r.u("cone"), k + 1);
            assert!((r.f("dry_a") - r.f("dry_o")) * r.f("sign") > 0.);
            assert!(edge * r.f("sign") > 0.);
            assert!(r.u("first") >= r.u("cone"));
            if r.u("sensitive") > 0 {
                assert!(r.u("sensitive") >= r.u("first"));
            }
        }
        if r.i("sign") == -1 {
            let twin = one(&f, |x| same(r, x, &["cells", "q"]) && x.i("sign") == 1);
            for k in ["gap2", "gap8", "predicted"] {
                near(twin.f(k), -r.f(k));
            }
        }
        assert!(r.f("error") < BUDGET);
    }
}
/// Check a matched thermal twin without prescribing its binary result.
/// The unrestricted trajectory predicts the first exception by itself.
fn refinement(swaps: &[Row]) {
    let g = table("gate");
    let b = table("balance");
    for r in &b {
        let intact = one(&b, |x| {
            same(r, x, &["q", "a", "c"]) && x.is("control", "base")
        });
        let old = one(&b, |x| {
            same(r, x, &["q", "a"]) && r.i("c") == -x.i("c") && x.is("control", "base")
        });
        assert_eq!(r.f("primer_dry") + r.f("write_dry"), 0.);
        for k in ["intact_dry", "removed", "added"] {
            near(r.f(k), intact.f(k));
        }
        assert_eq!(r.u("intact_step"), intact.u("intact_step"));
        near(r.f("removed"), r.f("added"));
        near(r.f("heat"), 20. + DOSE);
        near(r.f("work"), DOSE);
        near(r.f("total"), 20. + 2. * DOSE);
        let d = r.f("delta");
        let share = r.f("share");
        assert!((0.0..=1.).contains(&share));
        near(r.f("local"), -share * d);
        near(r.f("far"), (share - 1.) * d);
        near(r.f("backing"), intact.f("backing") + r.f("local") / 64.);
        near(r.f("skin"), intact.f("skin") + d / 8.);
        if r.is("control", "base") {
            assert_eq!((share, d), (0., 0.));
        } else {
            assert!(r.is("control", "swap"));
            // Remove the donor's uniform top-up before copying its skin.
            near(r.f("skin"), old.f("skin") - old.f("added") / 222.);
        }
        let t = r.f("temperature");
        near(r.f("free"), r.f("force") * (1. + 15. * t / (1. + t)));
        assert_eq!(r.f("free") > CAP, r.u("cross") > 0);
        assert_eq!(r.u("cross"), r.u("first"));
        assert_eq!(r.u("first") > 0, r.f("dry") > 0.);
        assert!(r.u("first") <= r.u("at") && r.u("at") <= 32 * 64 * r.u("q"));
        near(r.f("peak"), r.f("free").min(CAP));
        assert!(r.f("future") < CAP && r.f("error") < BUDGET);
        if r.u("q") <= 16 {
            let prev = one(&g, |x| {
                same(r, x, &["q", "a", "c"])
                    && x.is("mode", "test")
                    && x.i("sign") == 1
                    && x.f("scale") == 1.
            });
            assert_eq!(r.u("intact_step"), prev.u("n2"));
            near(r.f("intact_dry"), prev.f("dry2"));
        }
        if r.u("q") <= 8 && matches!(share, 0.0 | 1.0) {
            let name = if r.is("control", "base") {
                "none"
            } else if share == 0. {
                "both"
            } else {
                "local"
            };
            let x = one(swaps, |x| {
                same(r, x, &["q", "a", "c"]) && x.is("control", name)
            });
            assert_eq!(r.u("first"), x.u("first"));
            near(r.f("dry"), x.f("dry"));
            near(r.f("skin"), x.f("temperature"));
        }
    }
    // Demand a single cap across resolutions at the final read only.
    // Unrestricted peaks must separate the sets that should hold and slip.
    for (control, share, hold) in [("base", 0., -1), ("swap", 0., 1), ("swap", 1., 1)] {
        let mut lower = 0_f64;
        let mut upper = f64::INFINITY;
        for q in [2, 4, 8, 16, 32] {
            for c in [-1, 1] {
                let r = one(&b, |r| {
                    r.u("q") == q
                        && r.i("a") == -1
                        && r.i("c") == c
                        && r.is("control", control)
                        && r.f("share") == share
                });
                assert_eq!(r.f("intact_dry") > 0., c == 1);
                assert_eq!(r.u("intact_step") > 0, c == 1);
                if c == hold {
                    lower = lower.max(r.f("free"));
                } else {
                    upper = upper.min(r.f("free"));
                }
            }
        }
        if control == "base" {
            assert!(lower < CAP && CAP < upper)
        } else {
            assert!(lower > upper)
        }
        println!("{control}, local fraction {share}. Required hold {lower:.8}, required slip {upper:.8}.");
    }
    assert_eq!(b.iter().filter(|r| r.u("cross") > 0).count(), 38);
    for r in b
        .iter()
        .filter(|r| r.is("control", "base") && r.i("c") == 1)
    {
        let mut trials = b
            .iter()
            .filter(|x| x.u("q") == r.u("q") && x.i("c") == 1 && x.is("control", "swap"));
        let first = trials.find(|x| x.u("first") > 0).map(|x| x.f("share"));
        assert_eq!(
            first,
            match r.u("q") {
                2 | 4 => None,
                8 => Some(0.25),
                16 | 32 => Some(0.),
                _ => unreachable!(),
            }
        );
        let share = first.map_or_else(|| "none".to_owned(), |x| x.to_string());
        println!(
            "Mesh {}. First sampled local fraction with opposed slip after exchange {share}.",
            r.u("q")
        );
    }
}

fn sources() {
    let edited = table("edits");
    let inputs = table("input");
    let g = table("gate");
    let d = table("delay");
    let mut n = 0;
    let unit = (DOSE / 4.).sqrt();
    for r in &inputs {
        let prime = r.is("primer", "true");
        let long = r.u("gap") == 64;
        let opposed = r.i("a") != r.i("c");
        let kinetic = |v: f64| 4. * v * v;
        for (enabled, v, paid, out) in [
            (prime, r.f("v1"), r.f("in1"), r.f("out1")),
            (true, r.f("v2"), r.f("in2"), r.f("out2")),
        ] {
            let bill = if enabled {
                match r.s("source") {
                    "dose" => (DOSE, 0.),
                    "kick" => (DOSE + 8. * v * unit, 0.),
                    "impact" => (DOSE, kinetic(v)),
                    _ => unreachable!(),
                }
            } else {
                (0., 0.)
            };
            near(paid, bill.0);
            near(out, bill.1);
        }
        let price = r.f("in2") - r.f("out2");
        near(kinetic(r.f("speed")) - kinetic(r.f("v2")), price);
        near(20. + price + r.f("in1") - r.f("out1"), r.f("final_total"));
        near(
            r.f("speed"),
            match r.s("source") {
                "dose" => r.f("v2").hypot(unit),
                "kick" => r.f("v2") + unit,
                "impact" => unit,
                _ => unreachable!(),
            },
        );
        assert!(r.f("future") < CAP && r.f("error") < BUDGET);
        assert_eq!(r.u("first1"), 0);
        assert_eq!(r.f("dry1"), 0.);
        assert_eq!(r.u("first2") > 0, r.f("dry2") > 0.);
        if !prime || long {
            assert_eq!(r.f("dry2") > 0., prime && opposed);
        }
        if r.is("source", "dose") {
            if long {
                let x = one(&g, |x| {
                    same(x, r, &["q", "a", "c"])
                        && x.i("sign") == 1
                        && x.is("mode", "test")
                        && x.f("scale") == 1.
                });
                near(r.f("dry2"), x.f(if prime { "dry2" } else { "dryl" }));
                near(r.f("skin"), x.f(if prime { "t1" } else { "tl" }));
            }
            if r.i("a") == -1 && (long || r.u("q") < 8) {
                let x = one(&d, |x| {
                    same(x, r, &["q", "a", "c", "primer"]) && x.u("delay") == r.u("gap")
                });
                near(r.f("dry2"), x.f("dry"));
                assert_eq!(r.u("first2"), x.u("first"));
            }
        }
        n += 1;
    }
    let swaps = table("swap");
    refinement(&swaps);
    for r in &swaps {
        let base = one(&edited, |x| {
            same(r, x, &["q", "a", "c"]) && x.is("control", "thermal")
        });
        let donor = one(&edited, |x| {
            same(r, x, &["q", "a"]) && x.i("c") == -r.i("c") && x.is("control", "intact")
        });
        let amount = 8. * (donor.f("skin") - base.f("skin"));
        let control = r.s("control");
        let skin = matches!(control, "skin" | "both" | "local");
        let ends = matches!(control, "ends" | "both");
        near(r.f("skin_change"), if skin { amount } else { 0. });
        near(r.f("far_change"), if ends { -amount } else { 0. });
        near(
            r.f("local_change"),
            if control == "local" { -amount } else { 0. },
        );
        near(
            r.f("temperature"),
            if skin {
                donor.f("skin")
            } else {
                base.f("skin")
            },
        );
        near(
            r.f("total"),
            20. + DOSE + sum(r, &["skin_change", "far_change", "local_change"]),
        );
        assert!(r.f("error") < BUDGET && r.f("future") < CAP);
        assert_eq!(r.u("first") > 0, r.f("dry") > 0.);
        // Remote, missing and purely local repayments are distinct trials.
        if control != "local" {
            assert_eq!(r.u("first") > 0, (r.i("a") != r.i("c")) ^ skin);
        } else {
            let exception = r.u("q") == 8 && r.i("a") == -1 && r.i("c") == 1;
            assert_eq!(r.u("first") > 0, r.i("a") == r.i("c") || exception);
        }
        if ends {
            let other = one(&swaps, |x| {
                same(x, r, &["q", "a", "c"]) && x.is("control", if skin { "skin" } else { "none" })
            });
            assert!(r.u("visible") > 96 * r.u("q") && r.u("visible") > r.u("first"));
            assert_eq!(r.u("first"), other.u("first"));
            near(r.f("dry"), other.f("dry"));
        } else {
            assert_eq!(r.u("visible"), usize::from(skin));
        }
        if matches!(control, "both" | "none") {
            let original = one(&edited, |x| {
                same(x, r, &["q", "a", "c"])
                    && x.is("control", if skin { "swap_skin" } else { "thermal" })
            });
            assert_eq!(r.u("first"), original.u("first"));
            near(r.f("dry"), original.f("dry"));
        }
    }
    println!(
        "{n} paid inputs and {} compensation experiments.",
        swaps.len()
    );
}

pub fn check() {
    sources();
    horizon();
    budgets();
    transport();
    gate();
    interventions();
}
