//! Cross-table tests independent of the generator. These operate on
//! the unsorted populations. Selection and scoring never edit a row.
use super::{near, visit, Row};
use std::collections::{HashMap, HashSet};

fn dry(r: Row<'_>) -> bool {
    r.f("swept") < 1. && r.f("max_work") < 0.5
}

fn equilibrium() {
    let mut ready = HashMap::new();
    let mut stored = HashSet::new();
    let mut marks = [[0; 2]; 2];
    let mut totals = [0; 5];
    let mut n = 0;
    visit("bath", |r| {
        assert_eq!(n, r.u("seed"));
        n += 1;
        near(
            0.5 * ((r.f("q") - 1.5 * r.f("initial")).powi(2) + r.f("p").powi(2)),
            r.f("e0"),
        );
        near(r.f("pen_in") - r.f("pen_back"), r.f("ink") - r.f("e0"));
        assert_eq!(r.yes("locked"), r.i("side") != 0 && r.f("ink") < 0.28125);
        assert_eq!(r.yes("locked"), r.u("stable") > 0);
        assert!(r.u("stable") <= r.u("tail"));
        totals[(1 + r.i("side")) as usize] += 1;
        totals[3] += usize::from(r.yes("locked"));
        totals[4] += usize::from(r.i("first") >= 0);
        assert!(r.f("error") < 1e-9);
        if r.i("initial") == 0 && r.f("e0") < 0.28125 {
            let key = r.u("seed");
            ready.insert(
                key,
                (
                    r.f("energy"),
                    r.f("swept"),
                    r.u("crossings"),
                    r.i("side"),
                    r.yes("locked"),
                ),
            );
            marks[usize::from(r.i("first") >= 0)][usize::from(r.yes("locked"))] += 1;
            if dry(r) && r.yes("locked") {
                stored.insert(key);
            }
        }
    });
    assert_eq!(n, 2048);
    assert_eq!(marks, [[543, 78], [14, 14]]);
    assert_eq!(stored.len(), 78);
    visit("balance", |r| {
        assert_eq!(r.u("n"), 2048);
        assert_eq!(r.u("left") + r.u("middle") + r.u("right"), 2048);
        near(r.f("tip"), r.f("record") + r.f("work"));
        if r.u("time") == 128 {
            assert_eq!(
                ["left", "middle", "right", "stored", "hit"].map(|k| r.u(k)),
                totals
            );
            assert_eq!(r.u("new_false"), stored.len());
        }
    });
    let mut last = [0; 4];
    let mut ages = HashSet::new();
    visit("aging", |r| {
        let seed = r.u("seed");
        let time = r.u("time");
        let (_, _, _, side, lock) = ready[&seed];
        assert!(lock && ages.insert((seed, time)));
        assert_eq!(side, r.i("side_128"));
        assert_eq!(r.yes("clean_128"), stored.contains(&seed));
        assert_eq!(r.yes("same"), r.yes("stored") && r.i("side") == side);
        for (test, k) in [("continuous", "first_exit"), ("confined", "first_loss")] {
            assert_eq!(r.yes(test), r.i(k) < 0);
        }
        if stored.contains(&seed) && time == 1024 {
            for (c, k) in last
                .iter_mut()
                .zip(["stored", "same", "continuous", "confined"])
            {
                *c += i32::from(r.yes(k));
            }
            if r.yes("continuous") {
                assert!(dry(r));
            }
        }
    });
    assert_eq!(last, [45, 17, 7, 3]);
    let mut count = [0; 4];
    let mut confined = 0;
    visit("ceiling", |r| {
        assert!(r.f("energy") < 0.5 && dry(r));
        near(r.f("ceiling").powi(2), 2. * r.f("energy"));
        assert!(r.f("swept") <= r.f("ceiling"));
        let i = match r.s("case") {
            "scaled" => {
                let (e, u, n, side, lock) = ready[&r.u("seed")];
                near(r.f("energy") * 64., e);
                near(8. * r.f("swept"), u);
                assert_eq!(
                    (r.u("crossings"), r.i("side"), r.yes("stored")),
                    (n, side, lock)
                );
                0
            }
            "fixed" => {
                assert_eq!(r.u("crossings"), 0);
                1
            }
            "focus" => {
                confined += i32::from(r.yes("ready"));
                2
            }
            "free" => {
                near(r.f("pen_in"), 0.);
                3
            }
            _ => unreachable!(),
        };
        if r.yes("ready") && r.yes("stored") {
            count[i] += 1;
        }
    });
    assert_eq!(confined, 34);
    assert_eq!(count, [92, 0, 4, 0]);
}

fn visits() {
    let mut contingency = [[0; 2]; 2];
    let mut lost = 0;
    let mut held = 0;
    let mut keys = HashSet::new();
    visit("atlas", |r| {
        assert!(keys.insert((
            r.i("phase"),
            r.s("lever").to_owned(),
            r.s("omega").to_owned(),
            r.s("ridge").to_owned()
        )));
        near(r.f("bare"), 1.002239123579);
        let (before, after) = (r.f("plain") >= 1., r.f("peak") >= 1.);
        assert_eq!(r.i("plain_first") >= 0, before);
        assert_eq!(r.i("first") >= 0, after);
        assert!(r.f("swept") >= r.f("peak"));
        if r.u("crossings") == 0 {
            near(r.f("plain"), r.f("peak"));
        }
        if r.i("phase") >= 0 {
            contingency[usize::from(before)][usize::from(after)] += 1;
            if before
                && r.f("swept") < 1.
                && r.i("first_ridge") > 0
                && r.i("first_ridge") < r.i("plain_first")
            {
                lost += 1;
                held += i32::from(r.yes("captured"));
            }
        }
    });
    assert_eq!(contingency, [[3391, 239], [107, 1383]]);
    assert_eq!((lost, held), (104, 49));
    let mut edge = [0; 3];
    visit("resolution", |r| {
        near(r.f("tip"), r.f("work") + r.f("ink") - r.f("initial_ink"));
        near(
            r.f("pen_in") - r.f("pen_back"),
            r.f("ink") - r.f("initial_ink"),
        );
        if r.s("scene") == "edge" && r.s("ends") == "Turned" && r.s("source") == "blank" {
            let j = match r.s("load") {
                "bare" => 0,
                "plain" => 1,
                "record" => {
                    assert!(r.yes("stored") && r.f("swept") < 0.87);
                    2
                }
                _ => unreachable!(),
            };
            edge[j] += i32::from(r.i("first") >= 0);
        }
    });
    assert_eq!(edge, [18, 20, 0]);
    visit("fork", |r| {
        assert_eq!(r.f("before"), 0.);
        assert!(r.f("difference") > 0.);
    });
    let mut plain = 0;
    let mut gains = [0; 2];
    let mut prices = [0.; 6];
    // Keep the six experiments together. Equal totals can hide changes
    // of identity on nearly half the paired seeds.
    let mut row = 0;
    let mut outcomes = [[0usize; 6]; 6];
    let mut like = false;
    let mut replaced = [[0usize; 2]; 2];
    let mut start_ink = 0.;
    visit("paired", |r| {
        let j = ["bare", "plain", "blank", "like", "opposite", "heat"]
            .iter()
            .position(|&v| v == r.s("case"))
            .unwrap();
        assert_eq!((r.u("seed"), j), (row / 6, row % 6));
        row += 1;
        if j == 0 {
            start_ink = r.f("start_ink");
        }
        near(r.f("start_ink"), start_ink);
        let visit = r.i("first") >= 0;
        let stored = r.yes("stored");
        let ordered = stored && r.i("first") > 0 && r.i("first") < r.i("ridge_tick");
        let measures = [
            visit,
            r.f("swept") >= 1.,
            stored,
            stored && visit,
            ordered,
            stored && dry(r),
        ];
        for (count, yes) in outcomes[j].iter_mut().zip(measures) {
            *count += usize::from(yes);
        }
        if j == 3 {
            like = stored;
        }
        if j == 5 {
            replaced[usize::from(like)][usize::from(stored)] += 1;
        }
        prices[j] = r.f("energy");
        near(r.f("price"), if j < 3 { 0. } else { 20. });
        near(r.f("tip"), r.f("work") + r.f("ink") - r.f("start_ink"));
        if j == 1 {
            plain = r.i("first");
        }
        if j == 2 && (plain >= 0) != (r.i("first") >= 0) {
            gains[usize::from(plain < 0)] += 1;
        }
        if j == 5 {
            for p in prices[..3].iter() {
                near(*p, prices[0]);
            }
            for p in prices[3..].iter() {
                near(*p, prices[0] + 20.);
            }
        }
    });
    assert_eq!(row, 512 * 6);
    assert_eq!(gains, [7, 9]);
    assert_eq!(
        outcomes,
        [
            [18, 18, 0, 0, 0, 0],
            [20, 20, 0, 0, 0, 0],
            [22, 22, 71, 6, 0, 64],
            [481, 482, 180, 165, 6, 14],
            [22, 22, 73, 7, 1, 66],
            [169, 173, 173, 67, 22, 100],
        ]
    );
    assert_eq!(replaced, [[227, 105], [112, 68]]);
    let mut matches = 0;
    visit("twins", |r| {
        let clean = r.yes("ready") && dry(r) && r.yes("stored") && r.f("delta") < 1e-8;
        assert_eq!(r.yes("clean"), clean);
        near(r.f("energy"), 21.779889970771);
        matches += i32::from(clean);
    });
    assert_eq!(matches, 13);
    visit("windows", |r| {
        if r.f("epsilon") == 1e-6 {
            let date = match r.s("channel") {
                "whole" => 0,
                "local" => 247,
                "tip" => 276,
                "ink" => 281,
                _ => unreachable!(),
            };
            assert_eq!(r.i("first_above"), date);
            assert_eq!(r.i("through"), date - 1);
        }
    });
}
fn bodies() {
    let mut fit = (i64::MIN, 0);
    visit("fit", |r| {
        assert_eq!(
            r.i("score"),
            4 * r.i("strict") + r.i("like") - 2 * r.i("blank")
        );
        if r.i("score") > fit.0 {
            fit = (r.i("score"), r.u("id"));
        }
    });
    assert_eq!(fit, (46, 120));
    let mut loads = HashMap::new();
    let mut counts = [[0; 5]; 7];
    let mut effect = [[0; 2]; 2];
    let mut made = 0;
    let mut reached = 0;
    visit("loads", |r| {
        let k = r.s("case");
        let j = [
            "blank", "like", "opposite", "heat", "plain", "free", "apart",
        ]
        .iter()
        .position(|&s| s == k)
        .unwrap();
        near(r.f("load_in") - r.f("load_back"), r.f("gain"));
        near(r.f("work") + r.f("pen"), r.f("tip"));
        assert!(r.f("error") < 1e-9);
        if r.i("purchase") >= 0 {
            assert!(r.f("bought") >= 20. / 235. && r.u("longest") > 128);
            assert!(r.i("blind") >= 0 && r.i("blind") <= r.i("purchase"));
        }
        if r.i("strict") >= 0 {
            assert!(
                r.i("first") > 0
                    && r.i("first") < r.i("ridge_tick")
                    && r.i("ridge_tick") < r.i("output_tick")
            );
            assert_eq!(r.i("output_side"), r.i("ridge_side"));
            assert_eq!(r.i("purchase"), r.i("strict"));
        }
        if r.yes("cold") {
            return;
        }
        let s = r.u("seed");
        assert!((8192..8704).contains(&s));
        for (v, k) in
            counts[j]
                .iter_mut()
                .zip(["first", "ridge_tick", "blind", "purchase", "strict"])
        {
            *v += i32::from(r.i(k) >= 0);
        }
        if j == 0 && r.i("purchase") >= 0 && dry(r) {
            made += 1;
        }
        if j == 1 && r.yes("end") {
            reached += 1;
        }
        assert!(loads
            .insert(
                (s, j),
                (
                    r.i("first"),
                    r.i("purchase"),
                    r.i("strict"),
                    r.f("bought"),
                    r.f("energy")
                )
            )
            .is_none());
    });
    assert_eq!(
        counts,
        [
            [24, 13, 80, 5, 0],
            [479, 453, 455, 409, 152],
            [23, 10, 82, 5, 0],
            [116, 88, 143, 74, 14],
            [476, 0, 108, 0, 0],
            [248, 173, 0, 0, 0],
            [512, 0, 35, 0, 0]
        ]
    );
    assert_eq!((made, reached), (3, 49));
    for s in 8192..8704 {
        effect[usize::from(loads[&(s, 5)].0 >= 0)][usize::from(loads[&(s, 1)].0 >= 0)] += 1;
        for j in 1..7 {
            near(loads[&(s, j)].4, loads[&(s, 0)].4 + 20.);
        }
    }
    assert_eq!(effect, [[28, 236], [5, 243]]);
    let mut passes = [0; 4];
    let mut reproduced = 0;
    visit("after", |r| {
        let seed = r.u("seed");
        let strict = r.i("strict") >= 0;
        let after = r.f("after") >= 20. / 235.;
        let extra = r.f("extra") >= 20. / 235.;
        let later = r.i("last_swept") >= 0 && r.i("last_swept") < r.i("ridge_tick");
        let clear = strict && after && extra && later;
        assert_eq!(clear, r.yes("clear"));
        if seed == 8230 && r.s("source") == "like" {
            assert!(clear);
            reproduced += 1;
        }
        if r.u("rate") == 32 && !r.yes("probe") && !r.yes("inside") {
            let (mark, buy, target, price, _) =
                loads[&(seed, usize::from(r.s("source") == "like"))];
            assert_eq!(
                (mark, buy, target),
                (r.i("first"), r.i("buy"), r.i("strict"))
            );
            near(price, r.f("bought"));
            if strict {
                for (n, b) in passes.iter_mut().zip([after, extra, later, clear]) {
                    *n += i32::from(b);
                }
            }
        }
    });
    assert_eq!(passes, [152, 144, 18, 16]);
    assert_eq!(reproduced, 20);
}
pub(super) fn check() {
    equilibrium();
    visits();
    bodies();
}
