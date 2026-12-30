//! A cap smaller than the load of an unslipped trajectory must have
//! caused a first slip no later than that sample. No integration here.
use super::{close, table, KICK};
use std::collections::BTreeMap;
pub fn check() {
    let data = table("margin");
    let mut cases = BTreeMap::new();
    let mut writing = BTreeMap::new();
    for (index, r) in data.iter().enumerate() {
        assert_eq!(r.u("id"), index + 1);
        let (q, c, pm) = (r.u("q"), r.i("c"), r.u("permille"));
        let weak = match r.s("reader") {
            "Mild" => 0.25,
            "Strong" => 3.,
            _ => unreachable!(),
        };
        assert!(matches!(q, 2 | 4 | 8 | 16) && c.abs() == 1);
        assert!(matches!(r.u("time"), 16 | 32));
        let e = r.f("after");
        assert!(e >= 0. && r.f("speed") > 0. && r.f("error") < 1e-9);
        close(r.f("probe"), 0.5 * KICK * KICK * (pm as f64 / 1000.), 1e-10);
        close(
            r.f("tail"),
            (8. * (e + 1e-10 * (1. + e))).sqrt() * (1. + weak),
            1e-9,
        );
        assert!(r.f("tail") < r.f("threshold") && r.f("threshold") < 64.);
        let pre = r.f("pre_peak");
        assert!((0.0..7.).contains(&pre));
        close(
            *writing.entry((q, c, r.s("reader"))).or_insert(pre),
            pre,
            0.,
        );
        assert!(cases.insert((q, c, r.s("reader"), pm), r).is_none());
    }
    let mut overlap = Vec::new();
    for pm in [
        900, 925, 950, 960, 970, 975, 980, 985, 990, 995, 1000, 1005, 1010, 1015, 1020, 1025, 1030,
        1040, 1050, 1075, 1100,
    ] {
        let all = (980..=1020).contains(&pm);
        let mut low = 0_f64;
        let mut high = 64_f64;
        for q in [2, 4, 8, 16] {
            if q == 16 && !all {
                continue;
            }
            for c in [-1, 1] {
                for material in ["Mild", "Strong"] {
                    let row = cases[&(q, c, material, pm)];
                    low = low.max(row.f("pre_peak"));
                    let peak = row.f("threshold");
                    if (material == "Mild") == (c == 1) {
                        high = high.min(peak);
                    } else {
                        low = low.max(peak);
                    }
                }
            }
        }
        if all && (low..high).contains(&CAP) {
            overlap.push(pm);
        }
        if pm == 1000 {
            close(low, 7.0142346985893, 1e-10);
            close(high, 7.0894989823044, 1e-10);
        }
    }
    assert_eq!(overlap, [995, 1000, 1005, 1010]);
    for q in [2, 4, 8, 16] {
        assert_eq!(cases[&(q, 1, "Mild", 990)].f("threshold") > CAP, q != 2);
        assert_eq!(cases[&(q, -1, "Mild", 1015)].f("threshold") > CAP, q >= 8);
        for pm in [990, 1015] {
            assert!(cases[&(q, -1, "Strong", pm)].f("threshold") > CAP);
            assert!(cases[&(q, 1, "Strong", pm)].f("threshold") < CAP);
        }
    }
    // The independent low-cap runs include paid doses on q=2 and 4.
    let mut matched = 0;
    for r in table("press") {
        if r.is("law", "lag")
            && r.i("a") == -1
            && r.is("dose", "paid")
            && r.is("keep", "Whole")
            && r.is("writer", r.s("reader"))
        {
            let row = cases[&(r.u("q"), r.i("c"), r.s("reader"), 1000)];
            close(row.f("pre_peak"), r.f("pre_peak") * CAP, 1e-9);
            close(row.f("probe"), r.f("work"), 1e-9);
            let slips = row.f("threshold") > CAP;
            assert_eq!(slips, r.i("slip") > 0);
            if !slips {
                close(row.f("threshold"), r.f("peak") * CAP, 1e-9);
            }
            matched += 1;
        }
    }
    assert_eq!(matched, 8);
}
const CAP: f64 = 7.0625;
