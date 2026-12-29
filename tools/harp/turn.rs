//! Equal-energy cuts, local engagement and comparisons against the
//! corresponding free spring. No motion is advanced by these checks.
use super::table::{close, n, rows, x, Row};
use std::{fs, path::Path};

const GRIDS: [usize; 11] = [16, 24, 32, 48, 56, 64, 72, 96, 128, 192, 256];
const MODES: [&str; 4] = ["Untouched", "ReverseQ", "ReverseP", "ReverseBoth"];

fn compare_original(r: &Row<'_>, d: &Row<'_>, live: &Row<'_>, bare: &Row<'_>) {
    for (k, v) in [
        ("first", "onset"),
        ("site", "site"),
        ("start", "start2"),
        ("end", "end2"),
    ] {
        assert_eq!(n(r, k), n(d, v));
    }
    for (k, v) in [
        ("work", "w2"),
        ("local_first", "h1"),
        ("local_gain", "h2"),
        ("local_at_hit", "h_touch"),
    ] {
        close(x(r, k), x(d, v), 5e-17);
    }
    for (k, v) in [
        ("reaction", "reaction"),
        ("beam", "power_change"),
        ("spin", "spin_change"),
        ("listen", "trip"),
        ("held", "at10"),
        ("highest", "peak_q"),
        ("end_live", "spin"),
    ] {
        assert_eq!(x(r, k), x(live, v));
    }
    assert_eq!(x(r, "end_bare"), x(bare, "spin"));
    assert_eq!(n(r, "listen_bare"), n(bare, "trip"));
}

fn contact(r: &Row<'_>, d: &Row<'_>, quarter: usize) {
    let [m, cut, start, end, first] = ["n", "cut", "start", "end", "first"].map(|k| n(r, k));
    assert!(n(d, "end1") < cut && cut < start && start < end && end < 10 * m);
    assert_eq!(start, n(d, "start2"));
    let [gap, omega, pad] = ["gap", "omega", "pad"].map(|k| x(d, k));
    let [whole, local] = ["work", "local_gain"].map(|k| x(r, k));
    let [peak, last, highest] = ["peak_pad", "end_pad", "highest"].map(|k| x(r, k));
    close(x(r, "initial") + whole, x(r, "held"), 5e-17);
    assert!(first > start && first < 48 * m);
    let positive = match r["mode"] {
        "ReverseQ" => quarter == 28,
        "ReverseBoth" => false,
        _ => true,
    };
    assert!(if positive { whole > 0. } else { whole < 0. });
    assert_eq!(first <= end, r["mode"] != "ReverseQ");
    assert_eq!(first <= 10 * m, r["mode"] != "ReverseQ");
    if first > 10 * m {
        assert!(r["mode"] == "ReverseQ" && first > 15 * m && first < 17 * m);
        assert!(highest < gap && r["site"] == "-1");
        for key in [
            "peak_pad",
            "end_pad",
            "local_first",
            "local_gain",
            "local_at_hit",
        ] {
            assert_eq!(x(r, key), 0.);
        }
        return;
    }
    let site = n(r, "site");
    assert_eq!(
        site,
        if r["mode"] == "Untouched" {
            n(d, "site")
        } else {
            2 * m - 1
        }
    );
    assert!(highest > gap && peak > 0. && last >= 0. && last <= peak);
    assert_eq!(last == 0., r["mode"] == "ReverseBoth");
    // The first site's density at the cut bounds what a free harmonic
    // orbit can reach. The recorded local receipt is a density too.
    let limit = 0.5 * (omega * gap).powi(2);
    let initial = x(r, "local_first");
    let hit = x(r, "local_at_hit");
    assert!(initial > 0. && initial < limit && limit < hit && local > 0.);
    close(initial + local, hit, 5e-17);
    // No cell at the peak can hold more stop energy than implied by
    // the greatest displacement between the cut and time 10.
    let lower = peak * m as f64 / (0.5 * (pad * (highest - gap)).powi(2));
    assert!(lower >= 1. - 1e-12 && lower <= 2. * m as f64);
    if r["mode"] == "ReverseBoth" {
        if m == 64 {
            assert!((2.43..2.44).contains(&lower))
        }
        if m == 256 {
            assert!((8.73..8.74).contains(&lower))
        }
    }
}

fn light(r: &Row<'_>, live: &Row<'_>) -> [usize; 2] {
    let [first, j, beam, spin] = ["first", "reaction", "beam", "spin"].map(|k| n(r, k));
    assert!(first < j && j + 3 * n(r, "n") < beam && beam == spin);
    assert_eq!(beam, n(live, "power_change"));
    assert!(0. < x(r, "end_live") && x(r, "end_live") < x(r, "end_bare"));
    for k in ["light", "bare_light", "unresolved"] {
        assert_eq!(x(r, k), 0.)
    }
    for k in ["balance", "momentum", "work_error"] {
        assert!((0.0..1e-14).contains(&x(r, k)))
    }
    // Bin by which instrument spoke, even when both or neither did.
    [["early", "early_bare"], ["listen", "listen_bare"]].map(|keys| {
        let [guarded, free] = keys.map(|k| {
            let t = n(r, k);
            assert!(t == 0 || (spin < t && t <= 48 * n(r, "n")));
            usize::from(t > 0)
        });
        2 * guarded + free
    })
}

// For a free run elastic energy minus half the total is a sinusoid
// at twice the numerical rotation angle. No choice of phase is needed.
fn quiet(cases: &[Row<'_>], m: usize, omega: f64) {
    let theta = 2. * (omega / (2. * m as f64)).atan();
    let z = |i: usize| x(&cases[i], "elastic") - 0.5 * x(&cases[i], "initial");
    for i in (4..20).step_by(4) {
        close(
            z(i - 4) + z(i + 4),
            2. * (theta * m as f64 / 2.).cos() * z(i),
            3e-19,
        );
    }
    // Reversing both coordinates commutes with the intervening
    // rotation. Check equality of the recorded outcomes for the
    // original and half-turned groups across all six intervention dates.
    for i in [0, 3] {
        for r in cases[i..].iter().step_by(4) {
            for (k, v) in &cases[i] {
                if !matches!(*k, "cut" | "elastic" | "initial" | "local_first") {
                    assert_eq!(r[k], *v);
                }
            }
        }
    }
}

pub(super) fn check(dir: &Path) {
    let [turn, duet, controls] = ["turn", "duet", "duet_controls"]
        .map(|key| fs::read_to_string(dir.join(format!("{key}.csv"))).unwrap());
    let data = rows(&turn, 264);
    let d = rows(&duet, 113);
    let c = rows(&controls, 904);
    let mut reports = [[[0; 4]; 2]; 4];
    let mut shorter = [0; 4];
    for (m, group) in GRIDS.into_iter().zip(data.chunks_exact(24)) {
        let base = |r: &&Row<'_>| r["case"] == "base" && n(r, "n") == m;
        let d = d.iter().find(base).unwrap();
        let control = |which| {
            c.iter()
                .filter(base)
                .find(|r| r["branch"] == which)
                .unwrap()
        };
        let live = control("live");
        let mut previous = 0;
        let crest = &group[8..12]; // t = 25/4
        for (j, four) in group.chunks_exact(4).enumerate() {
            let quarter = j + 23;
            let [a, q, p, b] = four else { unreachable!() };
            assert!(previous < n(p, "first") && n(p, "first") < n(a, "first"));
            previous = n(p, "first");
            assert_eq!(x(p, "local_first"), x(b, "local_first"));
            compare_original(a, d, live, control("bare"));
            let total = x(a, "initial");
            let elastic = x(a, "elastic");
            close(total, x(d, "w1"), 3e-18);
            assert!(0. < elastic && elastic < total);
            if quarter != 25 {
                assert!(elastic < x(&crest[0], "elastic"));
                assert!(x(q, "work") > x(&crest[1], "work"));
                assert!(x(p, "work") < x(&crest[2], "work"));
            } else {
                assert!((0.8221..0.8225).contains(&(elastic / total)));
            }
            if quarter == 24 {
                assert_eq!(n(p, "first"), 8 * m + 1);
                match m {
                    16 => assert!(n(p, "first") < n(b, "first")),
                    24 | 32 => assert_eq!(n(p, "first"), n(b, "first")),
                    _ => assert!(n(p, "first") > n(b, "first")),
                }
                close(elastic, x(control("no_q"), "carried"), 1e-19);
                close(total - elastic, x(control("no_p"), "carried"), 1e-19);
                if m == 64 {
                    assert_eq!([a, q, p, b].map(|r| n(r, "first")), [600, 1067, 513, 512]);
                    assert_eq!([a, q, p, b].map(|r| n(r, "listen")), [2009, 0, 2009, 0]);
                }
            }
            for (i, r) in four.iter().enumerate() {
                assert_eq!(
                    (n(r, "n"), n(r, "cut"), r["mode"]),
                    (m, quarter * m / 4, MODES[i])
                );
                assert_eq!((r["initial"], r["elastic"]), (a["initial"], a["elastic"]));
                contact(r, d, quarter);
                let shift = n(a, "end").checked_sub(n(r, "end")).unwrap();
                assert!(shift <= 1);
                shorter[i] += shift;
                for (bucket, key) in reports[i].iter_mut().zip(light(r, live)) {
                    bucket[key] += 1;
                }
            }
        }
        quiet(group, m, x(d, "omega"));
    }
    assert_eq!(shorter, [0, 8, 0, 6]);
    // Per mode and band, neither, unguarded only, guarded only, both.
    assert_eq!(
        reports,
        [
            [[18, 24, 24, 0], [12, 0, 54, 0]],
            [[65, 1, 0, 0], [40, 16, 2, 8]],
            [[43, 12, 11, 0], [13, 2, 51, 0]],
            [[66, 0, 0, 0], [48, 12, 0, 6]],
        ]
    );
}
