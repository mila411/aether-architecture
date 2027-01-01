//! Reconstruct populations and the design ranking from complete tables.
use super::{near, visit, Row};
use std::collections::{BTreeMap, BTreeSet};
fn counts(test: bool) -> usize {
    usize::from(test)
}
fn baseline() {
    let mut tally = [0; 10];
    let mut cold = 0;
    let mut single = BTreeSet::new();
    let mut most = 0;
    let mut fired = [0; 4];
    visit("survey", |r| {
        let seed = r.u("seed");
        let mode = match r.s("case") {
            "thermal" => 0,
            "across" => 1,
            "reverse" => 2,
            "along" => 3,
            _ => unreachable!(),
        };
        if seed < 512 {
            fired[mode] += counts(r.u("one") > 0);
        }
        assert!(r.f("error") < 1e-7 && r.f("violation") < 1e-10);
        if mode != 0 {
            return;
        }
        for (n, k) in [
            "initial", "occupied", "births", "starts", "quarter", "one", "two", "four", "eight",
            "gone",
        ]
        .iter()
        .enumerate()
        {
            tally[n] += counts(r.i(k) > 0);
        }
        if r.u("one") > 0 {
            cold += counts(r.u("initial") == 0);
            assert!(single.insert(seed));
            assert_eq!(r.u("ties"), 1);
            assert!(r.u("born") > 0 && r.u("first") >= r.u("born") + 16);
        }
        most = most.max(r.u("longest"));
    });
    assert_eq!(tally, [413, 112, 2044, 1955, 1778, 1029, 458, 89, 5, 1013]);
    assert_eq!((cold, most, fired), (765, 159, [274, 240, 244, 362]));
    let mut hit = [0; 11];
    let mut k = 0;
    visit("material", |r| {
        hit[k % 11] += counts(r.u("one") > 0);
        assert_eq!(r.u("seed"), k / 11);
        assert!(r.f("error") < 2e-6);
        k += 1;
    });
    assert_eq!(hit, [2, 42, 206, 242, 129, 146, 123, 146, 147, 56, 209]);
    visit("threshold", |r| {
        let total = r.f("energy");
        if r.u("seed") <= 2 {
            assert!(total <= 16. / 14. + 1e-10);
            assert_eq!(r.u("initial") + r.u("births"), 0);
        }
        if r.s("case") != "light" {
            assert_eq!(r.u("touches"), 0);
        }
    });
    let mut life = BTreeMap::new();
    let mut costs = BTreeMap::new();
    visit("reaction", |r| {
        assert!(single.contains(&r.u("seed")) && r.f("error") < 1e-7);
        if r.s("arm") == "free" {
            assert_eq!(r.f("work"), 0.);
        }
        assert!(costs
            .insert(
                (r.u("seed"), r.s("arm").to_string()),
                (r.i("collapse"), r.i("loose"), r.f("work"))
            )
            .is_none());
    });
    visit("duration", |r| {
        let arm = r.s("arm");
        let n = r.u("seed");
        assert!(single.contains(&n));
        if arm != "early" {
            let c = costs[&(n, arm.to_string())];
            assert_eq!((r.i("first"), r.i("lose")), (c.0, c.1));
            near(r.f("labour"), c.2);
        }
        let censor = |s: &str| match r.i(s) {
            -1 => 513,
            t => t,
        };
        let x = [censor("first"), censor("long")];
        assert!(x[0] <= x[1] && x[1] <= 513 && censor("lose") <= x[0]);
        assert_eq!(r.yes("opposed"), r.i("fold") == r.i("side"));
        if r.i("return") > 0 {
            assert!(r.i("return") > x[0]);
        }
        let j = match arm {
            "free" => 0,
            "off" => 1,
            "early" => 2,
            _ => unreachable!(),
        };
        life.entry(n).or_insert([[0; 2]; 3])[j] = x;
    });
    assert_eq!(single, life.keys().copied().collect());
    let mut totals = [[[0; 3]; 2]; 2];
    for v in life.values() {
        for (i, z) in totals.iter_mut().enumerate() {
            for (j, a) in z.iter_mut().enumerate() {
                let d = v[0][j] - v[i + 1][j];
                a[(d.signum() + 1) as usize] += 1;
            }
        }
    }
    assert_eq!(
        totals,
        [
            [[104, 471, 454], [114, 419, 496]],
            [[107, 586, 336], [125, 555, 349]]
        ]
    );
    assert_eq!(life[&1846][0], [45, 222]);
    assert_eq!(life[&1624], [[130, 130], [131, 131], [131, 131]]);
}
fn histories() {
    let mut n = [0; 4];
    let mut partners = BTreeSet::new();
    visit("elsewhere", |r| {
        assert!(r.i("quiet") >= 8);
        if r.yes("partner") {
            partners.insert(r.u("seed"));
        }
        match r.u("ties_far") {
            0 => n[0] += 1,
            1 => {
                let d = r.u("site").abs_diff(r.u("away"));
                assert!((3..=13).contains(&d));
                assert!(r.u("far") >= r.u("quiet") + 17);
                n[1 + counts(r.i("later") != r.i("side"))] += 1;
            }
            _ => n[3] += 1,
        }
    });
    assert_eq!(n, [529, 249, 250, 1]);
    let mut kinds = [[0; 3]; 3];
    let mut joint = BTreeSet::new();
    let mut past = 0;
    visit("partners", |r| {
        assert!(partners.remove(&r.u("seed")));
        assert!(r.f("cost") < 1e-10);
        past += counts(r.yes("inception") && r.u("past") >= 16);
        for (k, label) in ["short", "one", "two"].iter().enumerate() {
            if r.u(&format!("ties_{label}")) == 1 {
                let a = r.i(&format!("a_{label}"));
                let b = r.i(&format!("b_{label}"));
                let i = if a == b {
                    0
                } else if a == r.i("side") {
                    1
                } else {
                    2
                };
                kinds[k][i] += 1;
                if k == 1 {
                    joint.insert(r.u("seed"));
                }
            }
        }
    });
    assert!(partners.is_empty());
    assert_eq!(past, 175);
    assert_eq!(kinds, [[92, 30, 34], [33, 6, 7], [11, 4, 1]]);
    let mut dates = BTreeMap::new();
    let mut valid = BTreeMap::new();
    let mut bound = 0;
    visit("refine", |r| {
        assert!(joint.contains(&r.u("seed")));
        dates
            .entry(r.u("seed"))
            .or_insert_with(BTreeSet::new)
            .insert(["meet", "dest", "quiet", "a", "b"].map(|s| r.i(s)));
        bound += counts(r.u("rate") == 64 && r.f("bound") > 0.);
        if r.i("a") != r.i("b")
            && r.yes("absent")
            && ["bound", "prior", "after"].iter().all(|s| r.f(s) > 0.)
        {
            valid
                .entry(r.u("seed"))
                .or_insert_with(Vec::new)
                .push(r.u("rate"));
        }
    });
    assert_eq!(bound, 44);
    assert_eq!(
        valid.keys().copied().collect::<Vec<_>>(),
        [14, 91, 322, 336, 1526, 1624]
    );
    assert!(valid.values().all(|v| *v == [32, 64, 128, 256]));
    assert_eq!(dates.keys().copied().collect::<BTreeSet<_>>(), joint);
    assert_eq!(
        dates
            .iter()
            .filter(|(_, g)| g.len() > 1)
            .map(|(&n, _)| n)
            .collect::<Vec<_>>(),
        [610, 992]
    );
    let mut phase = [[0; 2]; 4];
    let mut tests = BTreeMap::new();
    visit("nearby", |r| {
        assert!(r.f("delta").abs() < 1e-10);
        if r.i("bond") < 0 {
            return;
        }
        let angle = r.f("angle");
        let j = [1. / 65536., 1. / 1024., 1. / 64., 0.25]
            .iter()
            .position(|&v| v == angle.abs())
            .unwrap();
        let ok = r.yes("absent") && ["expected", "old_min", "bound"].iter().all(|s| r.f(s) > 0.);
        let key = (r.u("seed"), r.u("bond"), j, angle > 0.);
        if r.u("copy") == 0 {
            assert!(tests.insert(key, ok).is_none());
        } else {
            let f = tests.remove(&key).unwrap();
            phase[j][counts(ok && f)] += 1;
        }
    });
    assert!(tests.is_empty());
    assert_eq!(phase, [[0, 96], [10, 86], [56, 40], [90, 6]]);
}
fn design() {
    let mut pool = Vec::new();
    visit("screen", |r| {
        if r.yes("paid") && r.s("result") == "direct" {
            pool.push((r.u("id"), r.f("reserve"), r.yes("first")));
        }
    });
    assert_eq!(pool.len(), 130);
    assert_eq!(pool.iter().filter(|q| q.2).count(), 110);
    pool.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    pool.truncate(24);
    let mut scores = BTreeMap::new();
    let mut index = 0;
    visit("train", |r| {
        let id = r.u("id");
        assert_eq!(id, pool[index / 32].0);
        let entry = scores.entry(id).or_insert((0, 0));
        if r.s("result") == "direct" {
            entry.0 += counts(r.yes("paid"));
            entry.1 += 1;
        }
        index += 1;
    });
    pool.sort_by(|a, b| {
        scores[&b.0]
            .cmp(&scores[&a.0])
            .then(b.1.total_cmp(&a.1))
            .then(a.0.cmp(&b.0))
    });
    assert_eq!((pool[0].0, scores[&pool[0].0].0), (1103, 20));
    let mut source = BTreeMap::new();
    let mut hits = [0; 7];
    let ix = |r: Row<'_>| {
        [0., 1. / 65536., 1. / 4096., 1. / 256., 1. / 16., 0.25, 1.]
            .iter()
            .position(|&n| n == r.f("temp"))
            .unwrap()
    };
    let mut attempts = BTreeMap::new();
    visit("reserved", |r| {
        assert_eq!(r.u("id"), pool[0].0);
        let key = (ix(r), r.u("seed"));
        assert!((8192..8704).contains(&key.1));
        if key.0 == 0 {
            assert_eq!(key.1, 8192);
        }
        let passed = r.yes("paid");
        if passed {
            assert_eq!(r.s("result"), "direct");
            assert!(r.i("pa") == r.i("fa") && r.i("pb") == r.i("fb") && r.i("pa") == -r.i("pb"));
            assert!(r.f("bound") > 0. && r.f("gain_a").min(r.f("gain_b")) >= 0.5);
            assert!(r.yes("first"));
        }
        match r.s("launch") {
            "both" => {
                assert!(attempts.insert(key, passed).is_none());
                if passed {
                    hits[key.0] += 1;
                    assert_eq!((r.i("old"), r.i("new")), (5, 8));
                    for (j, suffix) in ["a", "b"].into_iter().enumerate() {
                        source.insert(
                            (key, j),
                            (r.f(&format!("gain_{suffix}")), r.u("back"), r.u("next")),
                        );
                    }
                }
            }
            "reverse" => assert_eq!(attempts[&key], passed),
            "light" | "axial" | "none" => assert!(!passed),
            _ => unreachable!(),
        }
    });
    assert_eq!(hits, [1, 512, 509, 143, 0, 0, 0]);
    assert_eq!(attempts.len(), 3073);
    let mut amp = [0; 4];
    let mut present = BTreeSet::new();
    let mut losses = [0; 3];
    let mut extra = 0;
    visit("replay", |r| {
        let k = ((ix(r), r.u("seed")), r.u("copy"));
        let (gain, back, next) = source[&k];
        assert_eq!((r.u("back"), r.u("next")), (back, next));
        assert!(r.yes("developed") && r.yes("absent") && r.yes("passed"));
        assert!(["old_min", "new_min", "bound", "swapped"]
            .iter()
            .all(|k| r.f(k) > 0.));
        let j = [32, 64, 128, 256]
            .iter()
            .position(|&n| n == r.u("rate"))
            .unwrap();
        amp[j] += 1;
        assert!(
            r.f("middle_error") < 1e-9
                && r.f("final_error") < 1e-6
                && r.f("closure") < 1e-10
                && r.f("energy_error") < 5e-6
                && r.f("off_error") < 5e-6
        );
        assert!(r.f("swap_cost").abs() < 1e-10 && r.f("gain") >= 0.5);
        super::close(
            r.f("left") + r.f("right"),
            r.f("gain"),
            [1e-6, 3e-8, 1e-9, 1e-10][j],
        );
        if j == 1 {
            assert!(present.insert(k));
            assert!(r.i("lost") >= 0 && r.i("off_lost") >= 0);
            losses[(1 + (r.i("lost") - r.i("off_lost")).signum()) as usize] += 1;
            super::close(r.f("gain"), gain, 1e-6);
            extra += counts(r.f("off_min") > 0.);
        }
    });
    assert_eq!(present.len(), source.len());
    assert_eq!(
        (amp, losses, extra),
        ([76, 2330, 76, 76], [214, 2116, 0], 264)
    );
    visit("translations", |r| {
        assert_eq!(r.f("error"), 0.);
        assert_eq!(
            (r.u("old"), r.u("new")),
            ((5 + r.u("shift")) % 12, (8 + r.u("shift")) % 12)
        );
    });
    let mut valid = [[0; 4]; 3];
    visit("writing", |r| {
        assert!(present.contains(&((ix(r), r.u("seed")), r.u("copy"))));
        if r.yes("exists") {
            let x = &mut valid[r.u("offset") / 32];
            x[0] += 1;
            x[1] += counts(r.f("old_min") > 0. && r.f("bound") > 0. && r.yes("absent"));
            x[2] += counts(r.f("same") > 0.);
            x[3] += counts(r.f("flipped") > 0.);
            assert!(r.f("cost").abs() < 1e-10);
        }
    });
    assert_eq!(
        valid,
        [[2186, 1779, 4, 0], [1554, 569, 0, 0], [16, 9, 0, 0]]
    );
}
fn classify(r: Row<'_>) -> &'static str {
    if r.i("first") < 0 {
        return "none";
    }
    if r.i("n1") > 1 {
        return "tie1";
    }
    if r.i("second") < 0 {
        return "one";
    }
    if r.i("n2") > 1 {
        return "tie2";
    }
    if r.i("gap") < 0 {
        return "no_gap";
    }
    assert!(r.i("gap") > r.i("first") && r.i("gap") < r.i("second"));
    if r.f("lower") <= 0. {
        return "unresolved";
    }
    let d = r.u("i").abs_diff(r.u("j"));
    if !(3..=9).contains(&d) {
        return "overlap";
    }
    if !r.yes("absent") {
        return "returned";
    }
    if r.f("gain") < 0.5 {
        return "work";
    }
    if r.i("a") == r.i("b") {
        "repeat"
    } else {
        "reverse"
    }
}
fn blind() {
    let mut trials = [[0; 5]; 3];
    let mut first = None;
    let mut three = Vec::new();
    let mut gain = BTreeMap::new();
    visit("blind", |r| {
        let n = r.u("seed");
        assert_eq!(n % 12, r.u("shift"));
        let id = match r.s("start") {
            "prepared" => 0,
            "local" => 1,
            "thermal" => 2,
            _ => unreachable!(),
        };
        assert_eq!(classify(r), r.s("result"));
        let same = ["first", "n1", "i", "a", "second", "n2", "j", "b", "gap"].map(|k| r.i(k));
        let pair = r.s("pair");
        if matches!(pair, "repeat" | "reverse") {
            gain.insert((n, r.u("copy")), r.f("gain"));
            assert_eq!(r.f("temp"), 1. / 256.);
        }
        if r.i("copy") == 0 {
            assert!(first
                .replace((n, id, same, r.s("result").to_owned(), pair.to_owned()))
                .is_none());
        } else {
            let (seed, ix, v, aa, p) = first.take().unwrap();
            assert_eq!((seed, ix), (n, id));
            assert_eq!(p, pair);
            if id == 2 {
                assert_eq!(v, same);
            }
            let mut label = "failed";
            let good = |s: &str| matches!(s, "repeat" | "reverse");
            if good(&aa) && good(r.s("result")) {
                label = if same[2] != v[2] || same[6] != v[6] {
                    "locations"
                } else if same[3] == v[3] {
                    "same_input"
                } else if same[7] == v[7] {
                    "same_output"
                } else if same[3] == same[7] {
                    "repeat"
                } else {
                    "reverse"
                };
            }
            assert_eq!(pair, label);
            let z = &mut trials[id];
            z[0] += 1;
            z[1] += counts(pair == "repeat");
            z[2] += counts(pair == "reverse");
            z[3] += counts(pair == "locations");
            z[4] += counts(matches!(pair, "same_input" | "same_output"));
            if good(pair) {
                three.push(n);
            }
        }
    });
    assert_eq!(
        trials,
        [[1025, 0, 0, 9, 0], [1025, 2, 1, 12, 1], [1025, 0, 0, 0, 2]]
    );
    assert_eq!(three, [12331, 12393, 12402]);
    let mut seen = [[0; 3]; 4];
    visit("receivers", |r| {
        let j = [32, 64, 128, 256]
            .iter()
            .position(|&k| k == r.u("rate"))
            .unwrap();
        let count = &mut seen[j];
        assert!(r.f("old_min") > 0. && r.i("lost") >= r.i("loose") && r.i("loose") > 0);
        if r.yes("off") {
            assert!(r.f("new_min") < 0. && r.f("other") < 0.);
            count[1] += 1;
            count[2] += counts(r.u("longest") > r.u("rate"));
        } else {
            assert!(
                r.yes("absent") && r.f("bound") > 0. && r.f("new_min") > 0. && r.f("gain") >= 0.5
            );
            assert_eq!(r.f("work"), 0.);
            if j == 1 {
                near(gain[&(r.u("seed"), r.u("copy"))], r.f("gain"));
            }
            count[0] += 1;
        }
    });
    assert_eq!(seen, [[6, 6, 1]; 4]);
}
pub fn check() {
    baseline();
    histories();
    design();
    blind();
}
