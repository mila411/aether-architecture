//! Separate the first compression from later operation using only the
//! archived fields. Only the laboratory has access to control cuts.
use super::table::{close, n, rows, x, Row};
use std::{fs, path::Path};

const BRANCH: [&str; 8] = [
    "live",
    "bare",
    "once",
    "late",
    "disconnect",
    "replace",
    "no_q",
    "no_p",
];

fn classifications(data: &[Row<'_>], controls: &[Row<'_>]) {
    let mut totals = [0; 4];
    let mut split = [0; 4];
    let mut long = [0; 2];
    let mut mesh = Vec::new();
    for (r, group) in data.iter().zip(controls.chunks_exact(8)) {
        let m = n(r, "n");
        for (i, b) in group.iter().enumerate() {
            assert_eq!(
                (b["case"], n(b, "n"), b["branch"]),
                (r["case"], m, BRANCH[i])
            );
            assert_eq!(n(b, "cut"), m * if i < 4 { 48 } else { 10 });
            assert_eq!(x(b, "light") == 0., n(b, "dark") > 0);
            assert_eq!(x(b, "peak_pad") > 0., n(b, "first") > 0);
            assert_eq!(x(b, "unresolved"), 0.);
            for k in ["balance", "momentum", "work"] {
                assert!((0.0..1e-14).contains(&x(b, k)))
            }
        }
        let [a, b, once, late, off, new, no_q, no_p] = group else {
            unreachable!()
        };
        let [w1, w2, gap] = ["w1", "w2", "gap"].map(|k| x(r, k));
        close(w1 + w2, x(a, "at10"), 1e-17);
        close(w1, x(off, "held"), 5e-17);
        close(w1, x(new, "carried"), 1e-17);
        close(w1, x(no_q, "carried") + x(no_p, "carried"), 1e-17);
        let [c, j, p, s] = ["first", "reaction", "power_change", "spin_change"].map(|k| n(a, k));
        let hit = n(r, "onset");
        assert_eq!(hit, if c <= 10 * m { c } else { 0 });
        assert_eq!(
            x(r, "h1"),
            ((x(r, "omega") * x(r, "q6")).powi(2) + x(r, "p6").powi(2)) * 0.5
        );
        close(x(r, "h1") + x(r, "h2"), x(r, "h_touch"), 5e-17);
        assert_eq!(n(b, "first"), 0);
        assert_eq!(n(b, "vs_live"), s);
        assert_eq!(
            [n(once, "first"), n(once, "release"), n(once, "again")],
            [c, n(a, "release"), 0]
        );
        let lift = n(r, "lift");
        let install = n(r, "install");
        assert_eq!(lift, n(a, "release"));
        assert!(
            10 * m < lift
                && lift <= install
                && install < n(a, "again")
                && install < n(late, "first")
        );
        assert_eq!(
            (x(a, "at10"), x(b, "at10")),
            (x(once, "at10"), x(late, "at10"))
        );

        // A first contact left in one control and a fresh receiver in
        // the other must each stay below the gap through the cut and in
        // subsequent *free* motion. No bound on another drive follows.
        let independent = [off, new]
            .iter()
            .all(|v| x(v, "peak_q") < gap && x(r, &format!("amp_{}", v["branch"])) < gap);
        let [end, begin, last] = ["end1", "start2", "end2"].map(|k| n(r, k));
        let both = n(r, "strokes") == 2
            && end < 6 * m
            && 6 * m < begin
            && last < 10 * m
            && begin < hit
            && hit <= last
            && w1 > 0.
            && w2 > 0.
            && x(r, "h1") > 0.
            && x(r, "h2") > 0.
            && independent;
        let linked = c > 0 && j >= c && p > j && s >= p;
        let reads = linked
            && n(a, "trip") >= s
            && n(b, "trip") == 0
            && n(a, "dark") > 0
            && n(b, "dark") > 0;
        assert_eq!(
            ["both", "linked", "reads"].map(|k| n(r, k)),
            [both, linked, reads].map(usize::from)
        );
        for (z, ok) in totals.iter_mut().zip([both, linked, reads, both && reads]) {
            *z += usize::from(ok)
        }
        if reads {
            for (count, r) in long.iter_mut().zip([once, late]) {
                *count += usize::from(n(r, "trip") > 0)
            }
        }
        if both && reads {
            split[2 * usize::from(n(once, "trip") > 0) + usize::from(n(late, "trip") > 0)] += 1;
        }
        if r["case"] == "base" {
            assert!(
                both && linked
                    && n(r, "last_kick") < hit
                    && n(no_q, "first") == 0
                    && n(no_p, "first") > 0
            );
            if reads {
                mesh.push(m)
            }
        }
    }
    assert_eq!(totals, [101, 110, 55, 50]);
    assert_eq!(long, [1, 38]);
    // Neither prolonged control, late alone, once alone, both controls.
    assert_eq!(split, [15, 34, 0, 1]);
    assert_eq!(mesh, [32, 48, 56, 64, 72, 96, 128, 192, 256]);
}

fn light(planes: &[Row<'_>], controls: &[Row<'_>]) {
    for m in [32, 64, 128] {
        let mut early = [0; 4];
        let mut trip = [0; 4];
        for (i, name) in BRANCH[..4].iter().enumerate() {
            let b = controls
                .iter()
                .find(|b| b["case"] == "base" && b["branch"] == *name && n(b, "n") == m)
                .unwrap();
            let [power, flag] = ["power", "hit"].map(|k| format!("{name}_{k}"));
            let mut changes = [0; 4];
            let mut early_sections = Vec::new();
            let (mut energy, mut last, mut prev) = (0., 0., 0);
            for r in planes.iter().filter(|r| n(r, "n") == m) {
                let k = n(r, "k");
                let s = x(r, name);
                let p = x(r, &power);
                assert!(k > prev && k < n(b, "dark") && s >= last && p >= 0.);
                (prev, last) = (k, s);
                energy += p / m as f64;
                close(
                    s * s,
                    energy + (0.25 * 0.25 - (0.25 - energy).powi(2)) / 1024.,
                    1e-15,
                );
                let band = (0.3964..0.39663).contains(&s) && p > 0.;
                let hit = band && p <= 8e-4;
                let low = (0.368..0.368021).contains(&s) && p > 0. && p <= 1e-5;
                let events = [
                    p != x(r, "bare_power"),
                    s != x(r, "bare"),
                    s != x(r, "live"),
                    band,
                ];
                for (first, yes) in changes.iter_mut().zip(events) {
                    if yes && *first == 0 {
                        *first = k
                    }
                }
                assert_eq!(n(r, &flag), usize::from(hit));
                if hit && trip[i] == 0 {
                    trip[i] = k
                }
                if low {
                    early_sections.push(k)
                }
            }
            early[i] = early_sections.first().copied().unwrap_or(0);
            if m == 64 && matches!(i, 0 | 2) {
                assert_eq!(early_sections, [1494, 1495, 1974])
            }
            assert_eq!(last, x(b, "spin"));
            assert_eq!(
                changes,
                ["power_change", "spin_change", "vs_live", "band"].map(|k| n(b, k))
            );
            assert_eq!(trip[i], n(b, "trip"));
        }
        let expected = match m {
            32 => ([0; 4], [1005, 0, 0, 0]),
            64 => ([1494, 0, 1494, 0], [2009, 0, 0, 2009]),
            _ => ([0, 2986, 2986, 2986], [4017, 0, 0, 4017]),
        };
        assert_eq!((early, trip), expected);
    }
}

// Infer drive by adding the two spring impulses back to the observed
// change of momentum. The crossing step uses the full secant.
fn site(data: &[Row<'_>], trace: &[Row<'_>]) {
    let d = data
        .iter()
        .find(|r| r["case"] == "base" && n(r, "n") == 64)
        .unwrap();
    let [omega, gap, pad, q0, p0] = ["omega", "gap", "pad", "q6", "p6"].map(|k| x(d, k));
    assert_eq!(
        [n(d, "site"), n(d, "last_kick"), n(d, "onset")],
        [50, 563, 600]
    );
    for branch in ["", "_disconnect", "_replace", "_no_q", "_no_p", "_bare"] {
        let mut q = if matches!(branch, "_replace" | "_no_q") {
            0.
        } else {
            q0
        };
        let mut p = if matches!(branch, "_replace" | "_no_p") {
            0.
        } else {
            p0
        };
        let stop = |q: f64| {
            if branch == "_bare" {
                0.
            } else {
                0.5 * (pad * (q - gap).max(0.)).powi(2)
            }
        };
        let [pos, mom] = ["q", "p"].map(|s| format!("{s}{branch}"));
        let (mut kick, mut contact, mut work) = (0, 0, 0.);
        for (i, r) in trace.iter().enumerate() {
            let k = i + 385;
            assert_eq!([n(r, "n"), n(r, "site"), n(r, "k")], [64, 50, k]);
            let (y, z) = (x(r, &pos), x(r, &mom));
            let midpoint = (z + p) / 2.;
            close(y - q, midpoint / 64., 5e-18);
            let slope = if y == q {
                assert_eq!(stop(q), 0.);
                0.
            } else {
                (stop(y) - stop(q)) / (y - q)
            };
            let drive = z - p + (omega.powi(2) * (q + y) / 2. + slope) / 64.;
            work += drive * midpoint;
            if drive.abs() > 1e-14 {
                kick = k
            }
            if stop(y) > 0. && contact == 0 {
                contact = k
            }
            if branch.is_empty() {
                if k < 600 {
                    assert_eq!((y, z), (x(r, "q_bare"), x(r, "p_bare")))
                }
                if k == 563 {
                    close(drive, 1.3063431371873667e-5, 1e-17)
                }
                if k > 563 {
                    assert!(drive.abs() <= 1.1e-17)
                }
                if k == 600 {
                    close(stop(y), x(d, "local_pad"), 1e-22);
                    close(work, x(d, "h2"), 5e-17);
                }
                if k >= 563 {
                    close(
                        0.5 * (z * z + (omega * y).powi(2)) + stop(y),
                        x(d, "h_touch"),
                        5e-17,
                    )
                }
            }
            (q, p) = (y, z);
        }
        assert_eq!(kick, if branch == "_disconnect" { 0 } else { 563 });
        assert_eq!(
            contact,
            match branch {
                "" => 600,
                "_no_p" => 597,
                _ => 0,
            }
        );
    }
}

pub(super) fn check(dir: &Path) {
    let [data, controls, planes, trace] = ["", "_controls", "_light", "_site"]
        .map(|suffix| fs::read_to_string(dir.join(format!("duet{suffix}.csv"))).unwrap());
    let data = rows(&data, 113);
    let controls = rows(&controls, 904);
    classifications(&data, &controls);
    light(&rows(&planes, 508), &controls);
    site(&data, &rows(&trace, 256));
}
