use super::{case, close, one, parse, sign, table, MARK, Q};
use std::{collections::BTreeSet, fs};

fn search() {
    let grid = table("screen");
    let cases = table("shortlist");
    assert_eq!(grid.iter().map(|a| a.u("tested")).sum::<usize>(), 591750);
    assert_eq!(grid.iter().map(|a| a.u("passing")).sum::<usize>(), 6225);
    let mut chosen = Vec::new();
    let mut rows = cases.chunks_exact(3);
    for (i, a) in grid.iter().enumerate() {
        assert_eq!(a.u("id"), i + 1);
        if a.u("tested") == 0 {
            assert_eq!(a.f("margin"), -999.);
            continue;
        }
        assert_eq!(a.u("tested"), 150);
        let margin = [
            -a.f("raw"),
            -a.f("only"),
            2. - a.f("coast"),
            2. - a.f("omit"),
            2. - a.f("ratio"),
        ]
        .into_iter()
        .fold(f64::INFINITY, f64::min)
            - 1.;
        close(margin, a.f("margin"), 2e-9);
        let min = 4. * (a.f("C_drag") * MARK + 7. / 96. * MARK * MARK);
        close(a.f("foot_kinetic") / min, a.f("ratio"), 1e-9);
        assert_eq!(margin > 0., a.u("passing") != 0);
        if margin <= 0. {
            continue;
        }
        for (r, n) in rows.next().unwrap().iter().zip(["main", "omit", "only"]) {
            assert_eq!(r.u("id"), i + 1);
            assert!(r.is("case", n));
            assert!(r.f("energy_error").abs() < 1e-16 && r.f("impulse_error").abs() < 1e-14)
        }
        if a.u("direct") != 0 && a.u("lift") != 0 && a.u("peak") > 672 + 4 * a.u("lift") {
            chosen.push(a)
        }
    }
    assert!(rows.next().is_none() && rows.remainder().is_empty());
    assert_eq!(chosen.len(), 31);
    let top = chosen
        .into_iter()
        .max_by(|a, b| a.f("margin").total_cmp(&b.f("margin")))
        .unwrap();
    assert_eq!(top.u("id"), 848);
    assert_eq!((top.u("peak"), top.u("blank")), (726, 775));
    assert_eq!(
        cases
            .iter()
            .filter(|a| a.is("case", "omit") && a.u("C_first") == 0)
            .count(),
        596
    );
}

fn previous() {
    let old = |name| parse(&fs::read_to_string(format!("docs/felt/{name}.csv")).unwrap());
    let marks = old("marks");
    let forks = old("fork");
    let prev = table("previous");
    let pair = table("fork");
    for a in prev.iter().filter(|r| r.is("feet", "fixed")) {
        let q = a.u("q");
        let input = a.s("case");
        if a.is("name", "pair") {
            for site in ["B", "C"] {
                let before = one(&marks, |r| {
                    r.u("q") == q
                        && r.is("site", site)
                        && r.is("device", "pair")
                        && r.is("case", input)
                });
                close(a.f(site), before.f("x"), 1e-18)
            }
        } else {
            let source = one(&forks, |r| r.u("q") == q);
            let (b, c) = if input == "main" {
                ("B", "C")
            } else {
                ("B2", "C2")
            };
            a.near("B", source.f(b));
            a.near("C", source.f(c));
        }
    }
    for q in Q {
        let a = one(&pair, |r| {
            r.u("q") == q && r.is("feet", "32") && r.is("shared", "1")
        });
        assert_eq!((a.u("sign_conflicts"), a.u("opposite_fates")), (0, 1));
        assert!(a.f("peak_gap") > 0. && a.f("B0") >= MARK && a.f("B1") < MARK)
    }
    for (foot, input, label) in [
        ("0.5", "both", 0),
        ("1", "main", 1),
        ("65536", "both", 1),
        ("65536", "main", 0),
    ] {
        let r = one(&prev, |r| {
            r.u("q") == 4
                && r.is("name", "pair")
                && r.is("shared", "1")
                && r.is("feet", foot)
                && r.is("case", input)
        });
        assert_eq!(sign(r.f("C")), label);
        if label == 0 {
            assert_eq!(r.u("first"), 0)
        }
    }
}

fn limits() {
    let grid = table("friction");
    let turns = table("round");
    for q in Q {
        for d in [1.875, 1.90625, 1.9375, 1.96875, 2.] {
            for n in ["round", "no_return", "two_lines"] {
                let a = one(&grid, |r| {
                    r.is("case", n) && r.u("q") == q && r.f("drag") == d
                });
                if d == 1.9375 {
                    let main = case(&turns, q, n);
                    assert_eq!(a.u("first"), main.u("first_gap"));
                    a.near("gap", main.f("gap"))
                }
                if d == 2. && q == 2 && n != "two_lines" {
                    assert!(a.u("first") > 0 && a.u("first") < a.u("third"))
                } else if n == "round" {
                    assert!(a.u("first") > a.u("third") && a.f("gap") <= -MARK)
                } else {
                    assert_eq!(a.u("first"), 0)
                }
            }
        }
    }
    let survey = table("survey");
    for (q, n) in [(2, 142), (4, 141), (8, 141), (16, 141)] {
        let mut yes = 0;
        let mut near = 0;
        for a in survey.iter().filter(|a| a.u("q") == q) {
            let contrast = a.u("eligible") == 1
                && a.u("release") <= 680 * q + 1
                && a.u("during") == 0
                && a.f("B").abs() < MARK
                && a.f("C") <= -MARK
                && a.f("only_end") <= -MARK
                && a.u("omit_first") == 0;
            assert_eq!(a.u("contrast") == 1, contrast);
            if contrast {
                yes += 1;
                if [0.95, 1.05].contains(&a.f("value")) {
                    near += 1
                }
            }
        }
        assert_eq!((yes, near), (n, 22))
    }
    let old = parse(&fs::read_to_string("docs/felt/roads.csv").unwrap());
    let rows = table("roads");
    let mut lost = 0;
    let mut transferred = 0;
    let mut cells = [[0_usize; 2]; 2];
    let mut delayed = BTreeSet::new();
    let mut zero = 0;
    let mut chosen = old
        .iter()
        .enumerate()
        .filter(|(_, a)| a.is("path", "step") && a.u("q") == 4);
    for v in rows.chunks_exact(4) {
        let (index, o) = chosen.next().unwrap();
        for (r, device) in v.iter().zip(["cut", "round", "no_return", "two_lines"]) {
            assert!(r.is("device", device) && r.u("row") == index + 1);
            for k in ["case", "n", "past", "speed"] {
                assert_eq!(o.s(k), r.s(k))
            }
            assert_eq!(r.u("launch"), o.u("strike"));
            assert!(r.f("dE").abs() < 1e-16 && r.f("dP").abs() < 1e-14);
        }
        let [a, b, c, d] = [&v[0], &v[1], &v[2], &v[3]];
        cells[usize::from(sign(a.f("C")) != 0)][usize::from(sign(a.f("g")) != 0)] += 1;
        if a.f("speed") == 0. {
            zero += 1;
            assert!(v
                .iter()
                .all(|r| r.f("B") == 0. && r.f("C") == 0. && r.f("g") == 0.))
        }
        if a.u("B_blank") > 0 && sign(a.f("B")) == 0 {
            lost += 1;
            if sign(a.f("C")) != 0 {
                transferred += 1
            }
        }
        if b.u("g_first") >= 6817
            && sign(b.f("g")) != 0
            && c.u("g_first") == 0
            && d.u("g_first") == 0
        {
            assert!(b.is("past", "bare") && b.u("n") == 64 && b.u("g_blank") == 0);
            assert!(delayed.insert(b.s("case")));
        }
    }
    assert!(chosen.next().is_none());
    assert_eq!((zero, lost, transferred), (12, 284, 85));
    assert_eq!(cells, [[68, 179], [2, 83]]);
    println!("Cut at time 64 · C hand by gap (blank, marked) {cells:?}");
    assert_eq!(delayed, BTreeSet::from(["base", "dose2", "dose3"]));
}

pub fn check() {
    search();
    previous();
    limits();
    println!("Exploratory selection, fixed controls, friction sweep and 332 inherited preparations")
}
