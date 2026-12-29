use super::{close, fs, parse, table, BTreeMap, BTreeSet, Row, MARK, Q};
fn atlas() {
    let prior = parse(&fs::read_to_string("docs/tether/runs.csv").unwrap());
    let mut strikes = BTreeMap::new();
    for x in &prior {
        if &x["device"] == "echo" && x.u("q") == 4 && &x["edge"] == "start" {
            let k = format!("{},{}", x.key(2), &x["past"]);
            assert!(strikes.insert(k, (x.u("strike"), x.f("speed"))).is_none())
        }
    }
    assert_eq!(strikes.len(), 332);
    let mut counts = BTreeMap::new();
    let mut settings = BTreeSet::new();
    for r in table("roads") {
        assert_eq!((r.u("strike"), r.f("speed")), strikes[&r.key(3)]);
        assert!(r.f("error").abs() < 1e-16);
        let speed = r.f("speed");
        let s = if speed == 0. { 0. } else { speed.signum() };
        assert_eq!(r.f("stop"), s);
        assert_eq!(r.u("zero_A"), 0);
        if r.u("q") != 4 {
            continue;
        }
        settings.insert(r.key(2));
        let c = counts.entry(r["path"].to_string()).or_insert([0; 4]);
        c[0] += 1;
        if s == 0. {
            continue;
        }
        c[1] += 1;
        c[2] += usize::from(r.u("rest_AB") > 0);
        c[3] += usize::from(r.u("blank_AB") > 0);
        assert!(r.u("near") > 0 && r.u("far") > 0);
        if r.u("rest_AB") > 0 {
            assert!(r.u("rest_AB") < r.u("near"))
        }
    }
    assert_eq!(settings.len(), 83);
    assert_eq!(counts.len(), 4);
    for (k, c) in counts {
        let n = if k == "step" { 17 } else { 0 };
        assert_eq!(c, [332, 320, n, n])
    }
    let mut outcomes = [0; 4];
    let arr = table("range");
    for group in arr.chunks_exact(6) {
        let key = group[0].key(3);
        assert!(group
            .iter()
            .all(|r| r.key(3) == key && r.f("error").abs() < 1e-16));
        let [a, b, h, s, p, y] = group else {
            unreachable!()
        };
        let blank = |r: &Row| r.u("fixed") > 0 && r.u("blank_B") > 0 && r.f("B").abs() < MARK;
        let kept = |r: &Row| r.u("fixed") > 0 && r.u("blank_B") == 0 && r.f("B") >= MARK;
        let wrote = |r: &Row| {
            blank(r) && r.f("C") >= MARK && r.u("blank_C") == 0 && r.u("blank_B") < r.u("first_C")
        };
        outcomes[0] += usize::from(blank(a) && kept(b));
        outcomes[1] += usize::from(blank(a) && kept(h));
        outcomes[2] += usize::from(wrote(s));
        outcomes[3] += usize::from(p.u("fixed") > 0 && p.u("first_C") == 0 && wrote(y));
    }
    assert_eq!(outcomes, [13, 7, 16, 3]);
    println!("332 exact Tether strikes or absences · no pre-return resets · selected outcome counts {outcomes:?}");
}

fn fork() {
    let mut x = 0;
    let mut first = 0;
    for r in table("fork_trace") {
        let j = r.u("tick");
        let sign = |a: f64| {
            if a >= MARK {
                1.
            } else if a <= -MARK {
                -1.
            } else {
                0.
            }
        };
        assert_eq!(r.f("sign"), sign(r.f("C")));
        assert_eq!(r.f("sign2"), sign(r.f("C2")));
        assert_eq!(r.f("sign"), r.f("sign2"));
        if r.f("C") != r.f("C2") && x == 0 {
            x = j
        }
        if r.f("sign") != 0. && first == 0 {
            first = j
        }
        if j < 961 {
            assert_eq!(r.f("B"), r.f("B2"))
        }
        if j == 1171 {
            assert!(r.f("B2") < MARK && r.f("B") >= MARK)
        }
        if j < 3009 {
            assert_eq!(r.f("receive"), r.f("receive2"))
        }
    }
    assert_eq!((first, x), (2838, 3009));
    let forks = table("fork");
    let cs = table("fork_checks");
    for (&q, r) in Q.iter().zip(&forks) {
        assert_eq!(r.u("q"), q);
        let a = |case: &str| {
            cs.iter()
                .find(|s| s.u("q") == q && &s["case"] == case)
                .unwrap()
        };
        assert_eq!(r.u("flight"), 512 * q);
        assert_eq!(r.u("change_B"), 240 * q + 1);
        assert_eq!(r.u("arrival"), r.u("send") + 512 * q);
        assert!(r.u("first_C") < r.u("arrival") && r.u("arrival") <= r.u("change_C"));
        assert!(r.u("blank_B2") > 0 && r.u("blank_B2") < r.u("first_C"));
        assert_eq!(r.u("first_C"), r.u("first_C2"));
        assert_eq!(r.u("disagreements") + r.u("blank_B"), 0);
        assert!(r.f("B") >= MARK && r.f("B2").abs() < MARK && r.f("max_error_C") > 0.);
        assert!(r.u("fixed") > 0 && r.u("fixed2") > 0);
        assert_eq!(r.f("B2"), a("both").f("B"));
        assert_eq!(r.f("C"), a("main").f("C"));
        assert_eq!(a("omit").u("C_start"), 0);
        assert!(a("strict").u("C_start") > 0 && a("strict").f("C").abs() < MARK);
        assert_eq!(a("tail").u("B_last"), 0);
        close(r.f("cost"), a("tail").f("initial"), 1e-22);
    }
    for x in cs {
        let sum = ["stored", "dry", "slip", "numerical", "removed"]
            .map(|k| x.f(k))
            .iter()
            .sum();
        close(x.f("initial"), sum, 1e-19)
    }
    let grid = table("fork_search");
    let near = grid
        .iter()
        .find(|s| s.f("fc") == 1. && s.f("fx") == 6. && s.f("fy") == 4. && s.f("gap") == 0.)
        .unwrap();
    assert!(near.f("short_B") > MARK && near.f("end_B") < MARK && near.u("blank_B") == 9290);
    println!("Fate of B · equal coarse records on all seven meshes, first different C motion at tick 3009 for q=4")
}
fn variations() {
    let r = table("return");
    let choose = |q| {
        r.iter()
            .find(|a| a.u("q") == q && a.u("first") == 1 && a.f("z") == 1.)
            .unwrap()
    };
    assert!(choose(4).f("B") >= MARK && choose(32).f("B") < MARK);
    let list = table("neighbours");
    for (d, expected) in [
        ("hold", [30, 29]),
        ("pair", [30, 30]),
        ("shed", [30, 30]),
        ("echo", [27, 27]),
    ] {
        for (q, kept) in [4, 32].into_iter().zip(expected) {
            let v = list
                .iter()
                .filter(|r| r.u("q") == q && &r["device"] == d && r["parameter"].contains('_'))
                .collect::<Vec<_>>();
            assert_eq!(v.len(), 30);
            assert_eq!(v.iter().filter(|s| s.u("passes") == 1).count(), kept);
        }
    }
    let routes = table("route");
    let held = routes
        .iter()
        .filter(|r| r.u("fixed_B") > 0 && r.u("fixed_C") > 0)
        .collect::<Vec<_>>();
    assert_eq!(held.len(), 4024);
    assert!(held.iter().all(|r| r.f("margin") <= 0.));
    let search = table("search");
    assert_eq!(search.iter().filter(|s| s.u("tested") == 1).count(), 45);
    let pulse = table("pulse");
    for (device, a, b) in [("hold", 0.375, 0.5), ("pair", 0.5, 0.375)] {
        for (q, edge) in [(4, a), (32, b)] {
            let limit = pulse
                .iter()
                .filter(|s| {
                    &s["device"] == device
                        && s.u("gap") == 192
                        && s.u("q") == q
                        && s.u("fixed") > 0
                        && s.f(if device == "hold" { "B" } else { "C" }) >= MARK
                })
                .map(|s| s.f("fraction"))
                .fold(2., f64::min);
            assert_eq!(limit, edge);
        }
    }
}
pub fn check() {
    atlas();
    fork();
    variations();
}
