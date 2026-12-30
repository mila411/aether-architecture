use super::{close, one, sign, table, Row, MARK as T, Q};
fn balance(a: &Row) {
    let e = ["E", "dry", "slip", "num", "export_E"]
        .iter()
        .map(|k| a.f(k))
        .sum::<f64>();
    close(e, a.f("E0"), 4e-18);
    close(a.f("P") + a.f("export_P"), a.f("P0"), 1e-16);
    close(a.f("E0"), 0.5 * a.f("P0").powi(2), 1e-18);
    for k in ["dry", "slip", "num", "dry_d"] {
        assert!(a.f(k) >= 0.)
    }
}
fn bound(a: &Row, m: &Row, level: bool) {
    let (h, r, kh, kr, fh, fr, arm) = if level {
        (0.03125, 0.03125, 0.0625, 0.0625, 0.75, 0.75, 0.5)
    } else {
        (1., 0.125, 0.0625, 0.25, 6., 1.9375, 1.)
    };
    let x = a.f("x");
    let y = x - a.f("g");
    let d = a.f("d");
    let hold = a.is("mode", "locked");
    let ch = arm * x + (1. - arm) * y - d;
    let force = if hold || a.is("mode", "free") {
        0.
    } else {
        let c = if m.names.contains_key("play") {
            m.f("play")
        } else {
            m.f("c")
        };
        let j = if m.names.contains_key("K") {
            m.f("K")
        } else {
            m.f("j")
        };
        j * (ch - ch.clamp(-c * T, c * T))
    };
    let slow = (a.f("diff") * (1. + 1e-8) + 1e-30).max(0.);
    let cap = a.f("peak");
    assert!(cap + 1e-18 >= (slow / 0.25).sqrt());
    let mass = h + r + 0.03125;
    let acc =
        4. * (cap + (slow / (2. * mass)).sqrt() + 1e-14) / (mass + 2. / (64. * a.u("q") as f64));
    close(a.f("acc"), acc, 1e-15);
    let mut min = f64::INFINITY;
    for (key, load, mass, limit) in [
        ("h_load", kh * x + a.f("g") / 8. + force * arm, h, fh),
        ("r_load", kr * y - a.f("g") / 8. + force * (1. - arm), r, fr),
        (
            "d_load",
            m.f("k") * d - force,
            m.f("m"),
            if hold { 1000. } else { m.f("f") },
        ),
    ] {
        close(a.f(key), load, 1e-17);
        min = min.min(limit * T - load.abs() - mass * acc - 1e-14)
    }
    close(a.f("slack"), min, 1e-17)
}
fn ring() {
    let cases = table("ring");
    let seats = table("seats");
    assert_eq!(seats.len(), 3 * cases.len());
    let mut n = 0;
    let mut selected = [0; 4];
    let mut count = 0;
    for (a, s) in cases.iter().zip(seats.chunks_exact(3)) {
        let q = a.u("q");
        let after = q * 1704 + 1;
        let u = s.iter().map(|r| r.f("P0")).sum::<f64>() / (3. * 56.46875);
        assert_eq!(a.u("after"), after);
        for (i, z) in s.iter().enumerate() {
            assert_eq!(
                (z.u("id"), z.u("q"), z.s("mode"), z.u("seat")),
                (a.u("id"), q, a.s("mode"), i)
            );
            assert_eq!(z.f("g_peak"), 0.);
            balance(z);
            if a.u("test") == 1 {
                bound(z, a, true);
                close(z.f("u"), u, 1e-18);
                assert_eq!(z.f("u"), s[0].f("u"));
                assert_eq!(z.f("diff"), s[0].f("diff"))
            }
        }
        let locked = a.u("test") == 1 && s.iter().all(|v| v.f("slack") > 0.);
        assert_eq!(a.u("fixed"), locked as usize);
        for k in ["export_E", "export_P"] {
            close(s.iter().map(|v| v.f(k)).sum(), 0., 1e-17)
        }
        let p = &s[0];
        let r = &s[1];
        let same = ["n_g", "n_d", "n_g_rate", "n_d_rate"]
            .iter()
            .all(|k| a.u(k) == 0);
        assert_eq!(same as usize, a.u("equal"));
        if same {
            assert_eq!(p.f("d"), r.f("d"))
        }
        if a.is("mode", "mixed") {
            let split = (p.u("x_again") > 0) != (r.u("x_again") > 0);
            let end = sign(p.f("x")) != sign(r.f("x"));
            if q == 4 {
                for (i, v) in [true, same, same && split, same && split && end && locked]
                    .into_iter()
                    .enumerate()
                {
                    selected[i] += v as usize
                }
            }
            if a.u("id") == 3327 {
                assert_eq!(q, Q[count]);
                count += 1;
                n += a.u("until") + 1;
                assert!(same && locked && end && split);
                assert_eq!(
                    (p.u("x_first"), p.u("x_loss")),
                    (r.u("x_first"), r.u("x_loss"))
                );
                assert!(p.u("x_loss") < after && p.u("x_loss") > p.u("x_first"));
                assert_eq!(p.u("x_again"), 0);
                assert!(r.u("x_again") > a.u("x") && a.u("x") > after);
                assert_eq!(a.u("B_in"), q * 1192 + 1);
                assert_eq!(a.u("C_in"), after);
                // The first unequal incident components leave identical
                // rounded reactions for one more step on the finest grid.
                let response = after + usize::from(q == 128);
                assert_eq!([a.u("dry"), a.u("sent")], [response; 2]);
                assert!(a.f("max_dry") > 0.7 * T && a.f("space") > 0. && a.f("margin") > 0.);
                assert!(a.u("move0") < after && a.u("move1") < after);
                assert_eq!(sign(p.f("d")), if q < 8 { 0 } else { -1 });
                assert_eq!((sign(p.f("x")), sign(r.f("x"))), (0, -1))
            }
        }
    }
    assert_eq!((n, count), (5201927, 7));
    assert_eq!(selected, [224, 60, 11, 8]);
    let nominal = one(&cases, |r| {
        r.u("id") == 3327 && r.u("q") == 4 && r.is("mode", "mixed")
    });
    assert_eq!(
        [nominal.u("x"), nominal.u("move0"), nominal.u("move1")],
        [6852, 2808, 2808]
    );
    let trace = table("pairing");
    for pair in trace.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        if b.u("t") != a.u("t") + 1 || !b.is("mode", "mixed") {
            continue;
        }
        for j in 0..2 {
            let v = |r: &Row, k: &str| r.f(&format!("{k}{j}"));
            let dv = v(b, "p") + v(b, "v") - v(a, "p") - v(a, "v");
            let dry = 256. * (v(b, "j") - 6. / 256. * dv) - 0.25 * (v(b, "d") + v(a, "d"));
            close(dry, v(b, "f"), 5e-17)
        }
        assert_eq!(b.f("d0"), b.f("d1"));
        if b.u("t") == 6817 {
            assert!(b.f("f0") != b.f("f1") && b.f("x0") == b.f("x1"))
        }
    }
    println!("Ring · {n} equal samples · {selected:?} material counts")
}
fn paths() {
    let support = table("support");
    let level = table("level");
    let round = table("round");
    for a in &support {
        balance(a);
        if a.is("road", "level") {
            assert_eq!((a.f("g_speed"), a.f("g_peak")), (0., 0.))
        }
        if a.u("test") == 1 {
            let is_level = a.is("road", "level");
            let g = if is_level { &level } else { &round };
            bound(a, &g[a.u("id") - 1], is_level);
            assert_eq!(a.u("fixed"), usize::from(a.f("slack") > 0.))
        }
    }
    for q in Q {
        let path = |id, mode| {
            one(&support, |r| {
                r.u("id") == id && r.u("q") == q && r.is("mode", mode) && r.is("history", "bare")
            })
        };
        let a = path(3327, "normal");
        let b = path(3327, "cut");
        assert_eq!(a.f("pre_x"), b.f("pre_x"));
        assert_eq!(a.f("d"), b.f("d"));
        assert!(a.u("x_again") > 1704 * q && b.u("x_again") == 0);
        assert_eq!(path(99, "normal").u("g_first"), 0);
        assert!(path(99, "free").u("g_first") > 1704 * q);
        assert!(path(78, "free").f("d_peak") < T && path(78, "normal").f("d") < -T);
        for id in [3327, 78, 99] {
            for mode in ["normal", "free", "locked", "cut"] {
                assert_eq!(path(id, mode).u("fixed"), 1)
            }
        }
    }
    let mut c = [0; 5];
    for e in table("exchange") {
        let level_road = e.is("road", "level");
        let m = if level_road { &level } else { &round };
        let a = &m[e.u("id") - 1];
        assert_eq!(a.u("id"), e.u("id"));
        let d = a.f("d").abs() >= T && a.f("free_d_peak") < T;
        c[usize::from(!level_road)] += d as usize;
        c[2] += usize::from(sign(a.f("d")) != sign(e.f("d")));
        c[3] += usize::from(sign(a.f("g")) != sign(e.f("g")));
        c[4] += usize::from(sign(a.f("x")) != sign(e.f("x")));
        assert!(e.f("dE").abs() < 1e-19 && e.f("dP").abs() < 1e-16)
    }
    assert_eq!(c, [160, 1264, 0, 2, 43]);
    let input = super::parse(&std::fs::read_to_string("docs/felt/roads.csv").unwrap());
    let mut results = [0; 3];
    for s in table("sources").chunks_exact(3) {
        let [a, b, r] = [&s[0], &s[1], &s[2]];
        let h = &input[a.u("row") - 1];
        assert!(h.is("path", "step") && h.u("q") == 4);
        for p in s {
            assert_eq!(p.f("speed"), h.f("speed"));
            assert!(p.f("dE").abs() < 4e-18 && p.f("dP").abs() < 1e-16)
        }
        assert_eq!(
            [a.s("mode"), b.s("mode"), r.s("mode")],
            ["normal", "free", "cut"]
        );
        let i = [78, 3327, 99].iter().position(|n| *n == a.u("id")).unwrap();
        results[i] += match a.u("id") {
            78 => a.f("d").abs() >= T && b.f("d_peak") < T,
            3327 => a.u("x_again") > 0 && r.u("x_again") == 0,
            99 => a.f("g_peak") < T && b.f("g").abs() >= T,
            _ => panic!("unknown road"),
        } as usize;
    }
    assert_eq!(results, [24, 62, 3]);
    println!("Response exchanges {c:?} and earlier strikes {results:?}")
}
pub fn check() {
    paths();
    ring()
}
