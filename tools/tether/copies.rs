//! Re-evaluate the finite sensitivity test, including the common path
//! in the two-ended comparison, and check the pairwise exchanges.
use super::*;

fn decisions() {
    let search = table("search");
    let mut counts = BTreeMap::new();
    for s in &search {
        let u = counts.entry(&s["pass"]).or_insert([0; 3]);
        u[0] += 1;
        if &s["status"] == "ok" {
            u[1] += 1;
            let both =
                s.f("x") >= CLEAR && ["one", "two", "background"].iter().all(|k| s.f(k) < CLEAR);
            assert_eq!(s.u("strong"), usize::from(both));
            u[2] += s.u("strong");
        } else {
            assert_eq!(s.u("strong"), 0)
        }
    }
    assert_eq!(counts["pilot"], [216, 187, 0]);
    assert_eq!(counts["refine"], [360, 360, 92]);
    assert_eq!(counts["hands"], [384, 384, 82]);
    let cases = table("cuts");
    let copies = table("branches");
    let mut groups = copies.chunks_exact(8);
    let mut delayed = [0; 2];
    let mut varied = [0; 2];
    let mut resolved = [0; 2];
    for s in &cases {
        if &s["status"] != "ok" {
            assert_eq!(s.u("strong"), 0);
            continue;
        }
        let set = groups.next().unwrap();
        let ends = &s["split"] == "ends";
        let rate = s.u("q") * 64;
        let cells = ((s.f("l") + s.f("r")) * rate as f64).round() as usize;
        assert!(s.f("speed") > 0. && s.f("e_one") > 0. && s.f("e_two") > 0. && s.f("path") > 0.);
        let local = if ends {
            0.2 * s.f("ptr").powi(2) + 0.5 * s.f("v").powi(2)
        } else {
            s.f("path")
        };
        close(local, s.f("e_one"), 1e-20);
        close(
            s.f("e_two"),
            0.5 * (s.f("mass") * s.f("u").powi(2) + s.f("k") * s.f("y").powi(2)),
            1e-20,
        );
        let names = [
            "intact", "one", "two", "base", "flip2", "flip1", "scale1", "scale2",
        ];
        for (i, b) in set.iter().enumerate() {
            assert_eq!(b.key(11), s.key(11));
            assert_eq!(&b["copy"], names[i]);
            let cost = local * (1. - b.f("f1").powi(2)) + s.f("e_two") * (1. - b.f("f2").powi(2));
            close(cost, b.f("removed"), 1e-17);
            if i >= 4 {
                close(b.f("removed"), 0., 1e-17)
            }
            assert_eq!(b.u("positive") > 0, b.f("high") >= CLEAR);
            assert_eq!(b.u("negative") > 0, b.f("low") <= -CLEAR);
            assert!(b.f("error").abs() < 1e-16 && b.f("heat") >= 0.);
        }
        close(set[1].f("impulse"), s.f("mass") * s.f("u"), 1e-17);
        close(
            set[3].f("impulse"),
            set[1].f("impulse") + set[2].f("impulse"),
            1e-17,
        );
        if ends {
            close(set[2].f("impulse"), s.f("v"), 1e-17)
        }
        for (a, b) in set.iter().zip(["full", "one", "two", "background"]) {
            assert_eq!(a.f("high"), s.f(b))
        }
        assert_eq!(s.u("road_first"), set[0].u("first"));
        assert_eq!(s.f("road_delta"), 0.);
        assert_eq!(s.f("ordinary_x"), set[0].f("x"));
        assert_eq!(s.f("x"), set[0].f("x"));
        let strong = s.f("x") >= CLEAR && set[1..4].iter().all(|b| b.u("positive") == 0);
        assert_eq!(s.u("strong"), strong as usize);
        if strong {
            assert!(s.u("first") > s.u("tick") + cells);
            close(
                s.f("x"),
                s.f("at_one") + s.f("at_two") - s.f("at_base"),
                1e-17,
            );
            assert!(s.f("nonadd").abs() < 1e-17)
        }
        let d = ends as usize;
        match &s["pass"] {
            "selected" | "clock" => resolved[d] += s.u("strong"),
            "material" => varied[d] += s.u("strong"),
            "delay" => delayed[d] += s.u("strong"),
            "grip" => (),
            _ => unreachable!(),
        }
        if &s["pass"] == "selected" {
            assert!(set[1..4].iter().all(|r| r.u("first") == 0));
            assert_eq!(s.u("first"), [7882, 8272][d]);
            assert_eq!(s.u("tick"), [7290, 7387][d]);
            assert!(s.f("peak_nonadd") < 1e-17);
            assert!(set[5].f("x") < 0. && set[4].u("first") > s.u("first"))
        }
    }
    assert!(groups.next().is_none());
    assert_eq!(delayed, [12, 43]);
    assert_eq!((resolved, varied), ([10, 10], [10, 10]));
    let mix = table("mix");
    for s in cases.iter().filter(|r| &r["pass"] == "selected") {
        let mut first = 0;
        let mut change = 0;
        let mut last = 0;
        for t in mix.iter().filter(|r| r["split"] == s["split"]) {
            let j = t.u("tick");
            assert!(j > last);
            last = j;
            let x = t.f("intact");
            assert_eq!(x, t.f("ordinary"));
            close(x, t.f("one") + t.f("two") - t.f("base"), 1e-17);
            if first == 0 && x.abs() >= CLEAR {
                first = j
            }
            if change == 0 && x != t.f("one") {
                change = j
            }
        }
        assert_eq!(first, s.u("first"));
        assert_eq!(last, 48 * 256);
        assert!(change > s.u("tick") + ((s.f("l") + s.f("r")) * 256.) as usize)
    }
}

fn exchange() {
    let grid = table("calibration");
    let mut passed = 0;
    let mut eligible = 0;
    let mut margin = 0f64;
    for r in grid {
        if &r["status"] != "ok" {
            assert_eq!(r.u("strong"), 0);
            continue;
        }
        eligible += 1;
        let high = r.f("pointer").max(r.f("recipient")).max(r.f("line"));
        let good = r.f("x") >= CLEAR && high < CLEAR;
        assert_eq!(r.u("strong"), good as usize);
        close(
            r.f("margin"),
            (r.f("high") / CLEAR - 1.).min(1. - high / CLEAR),
            1e-14,
        );
        if good {
            passed += 1;
            margin = margin.max(r.f("margin"))
        }
    }
    assert_eq!((eligible, passed), (509, 5));
    close(margin, 0.08227248094624928, 1e-12);
    let trials = table("exchange");
    let mut good = Vec::new();
    let mut stable = 0;
    for group in trials.chunks_exact(20) {
        let r = &group[0];
        let q = r.u("q");
        let cut = group[4].u("tick");
        for a in group {
            assert_eq!(r.key(3), a.key(3));
            assert!(a.f("balance").abs() < 1e-15 && a.f("error").abs() < 2e-14);
            assert!(a.f("nonadd").abs() < 1e-16)
        }
        for (a, n) in group.iter().zip(PAST) {
            assert_eq!(&a["past"], n);
            assert_eq!(&a["copy"], "road")
        }
        if [48, 56].contains(&r.u("offset")) {
            assert!(group[0].f("x") >= CLEAR && group[1].f("x") >= CLEAR);
            assert_eq!(group[2].u("first"), 0);
            assert!(group[3].f("x") >= CLEAR);
        }
        for v in group[4..].chunks_exact(4) {
            for (b, k) in v.iter().zip(["both", "pointer", "recipient", "line"]) {
                assert_eq!(b.u("tick"), cut);
                assert_eq!(v[0].key(5), b.key(5));
                assert_eq!(&b["copy"], k);
                assert_eq!(b.u("positive") > 0, b.f("high") >= CLEAR);
                if b["source"] != b["past"] {
                    assert_eq!(b.u("changed"), cut + 84 * q + 1)
                } else {
                    assert_eq!(b.u("changed"), 0)
                }
            }
            close(
                v[1].f("removed"),
                24. * v[0].f("u").powi(2) + 4. * v[0].f("y").powi(2),
                1e-17,
            );
            close(
                v[2].f("removed"),
                0.2 * v[0].f("ptr").powi(2) + 0.5 * v[0].f("v").powi(2),
                1e-17,
            );
            close(v[3].f("taken"), 48. * v[0].f("u") + v[0].f("v"), 1e-17);
        }
        let x = &group[8];
        let y = &group[16];
        for k in ["path", "ptr", "v"] {
            assert_eq!(x.f(k), group[4].f(k));
            assert_eq!(y.f(k), group[12].f(k));
        }
        for k in ["u", "y"] {
            assert_eq!(x.f(k), group[12].f(k));
            assert_eq!(y.f(k), group[4].f(k));
        }
        assert_eq!(x.f("exchange"), -y.f("exchange"));
        assert_eq!(x.f("impulse"), -y.f("impulse"));
        let hit = x.f("x") >= CLEAR && group[9..12].iter().all(|a| a.u("positive") == 0);
        if r.main() && hit {
            good.push(r.u("offset"))
        }
        if r.u("offset") == 56 {
            assert!(hit && x.f("exchange") > 0. && x.u("first") > cut + 84 * q);
            if r.main() {
                assert_eq!((cut, x.u("first")), (7550, 8005))
            }
            stable += 1;
        }
        if r.u("offset") == 48 {
            assert_eq!(hit, q == 2)
        }
    }
    good.sort_unstable();
    assert_eq!(good, (50..=64).step_by(2).collect::<Vec<_>>());
    assert_eq!(stable, 10);
}
pub fn verify() {
    decisions();
    exchange();
    println!("Checked 1,500 search entries, the isolated components and both exchange directions");
}
