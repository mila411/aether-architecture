//! Check the archived amplitudes and work using only the eight tables.
use std::{collections::BTreeMap, f64::consts::TAU, fs, path::Path};

type Row<'a> = BTreeMap<&'a str, &'a str>;

fn rows(data: &str, count: usize) -> Vec<Row<'_>> {
    assert!(data.is_ascii() && !data.contains('"'));
    let mut lines = data.lines();
    let keys: Vec<_> = lines.next().unwrap().split(',').collect();
    let result: Vec<_> = lines
        .map(|line| {
            let fields: Vec<_> = line.split(',').collect();
            assert_eq!(keys.len(), fields.len());
            let row: Row = keys.iter().copied().zip(fields).collect();
            assert_eq!(keys.len(), row.len());
            row
        })
        .collect();
    assert_eq!(result.len(), count);
    result
}

fn x(r: &Row<'_>, k: &str) -> f64 {
    let value = r[k].parse::<f64>().unwrap();
    assert!(value.is_finite());
    value
}

#[track_caller]
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a:e} vs {b:e}, tolerance {tol:e}");
}

fn frozen(cpu: &[Row<'_>], gpu: &[Row<'_>], dense: &[Row<'_>], minima: &[Row<'_>]) {
    for (m, (r, d)) in cpu.iter().zip(gpu).enumerate() {
        let f = |k| x(r, k);
        assert_eq!([f("m"), x(d, "m")], [m as f64; 2]);
        let theta = TAU * m as f64 / 131072.;
        close(f("theta"), theta, 1e-16);
        close(f("omega"), 128. * (theta * 0.5).tan(), 1e-14);
        close(f("phase"), 512. * theta, 1e-13);
        let pooled = 4. * (256. * theta).cos().powi(2);
        assert!(f("even_first") > f("odd_first") && f("odd_first") > 0.);
        close(f("even_first") + f("odd_first"), f("local_first"), 1e-18);
        close(f("even_second"), pooled * f("even_first"), 1e-17);
        close(f("odd_second"), (4. - pooled) * f("odd_first"), 1e-20);
        close(f("even_second") + f("odd_second"), f("local_second"), 1e-18);
        let local = f("local_ratio");
        assert!(local > 4e-4 && f("pooled_first") > 0.);
        close(local, f("local_second") / f("local_first"), 1e-14);
        close(
            f("pooled_ratio"),
            f("pooled_second") / f("pooled_first"),
            1e-14,
        );
        close(f("pooled_ratio"), pooled, 5e-14);
        close(local, x(d, "local"), 2.94e-14);
        close(f("pooled_ratio"), x(d, "pooled"), 2.89e-14);
        let err = (f("local_direct") - local)
            .abs()
            .max((f("pooled_direct") - f("pooled_ratio")).abs());
        close(f("direct_error"), err, 1e-18);
        assert!(err <= 4.16e-14);
        assert_eq!(f("pooled_ratio") == 0., m % 256 == 128);
    }
    // Each reported minimum also falls on a saved coarse sample.
    for (band, (a, b)) in dense.iter().zip(minima).enumerate() {
        let m = band * 256 + 128;
        for r in [a, b] {
            assert_eq!(x(r, "band"), band as f64);
            assert_eq!(x(r, "index"), (m * 256) as f64);
            assert_eq!(x(r, "half"), x(r, "minimum"));
            close(x(r, "pooled"), 0., 1e-14);
        }
        close(x(a, "half"), x(&cpu[m], "local_ratio"), 1e-14);
        close(x(b, "half"), x(&gpu[m], "local"), 1e-14);
        close(x(a, "minimum"), x(b, "minimum"), 2.72e-15);
        assert_eq!(x(a, "pooled"), 0.);
    }
    assert!(x(&minima[0], "pooled") < 0.);
}

fn projection(r: &Row<'_>, refund: bool) {
    let f = |k| x(r, k);
    let one = f("at16");
    let ratio = f("ratio");
    let phi = f("phi");
    assert!(one > 0. && ratio > 0.);
    close(f("theta"), 2. * (f("omega") / (2. * f("n"))).atan(), 1e-15);
    close(phi, 8. * f("n") * f("theta"), 1e-13);
    close(ratio, f("at24") / one, 1e-14);
    close(f("first_work") / one, 1., 1e-10);
    close(f("second_work") / one, ratio - 1., 1e-10);
    assert_ne!(f("second_work"), 0.);
    assert_eq!(f("second_work") < 0., refund);
    close(
        f("change").powi(2),
        f("prior2") + f("local2") + f("feedback_cross"),
        1e-14,
    );
    assert!(
        f("motion_error").abs() < 6e-15
            && f("work_error").abs() < 3.4e-17
            && f("split_error").abs() < 1e-12
    );
    assert_eq!(f("unresolved"), 0.);
    for prefix in ["bare", "drive"] {
        let p = |k: &str| x(r, &format!("{prefix}_{k}"));
        let v = p("ratio");
        let eta = p("eta");
        let c = p("corr");
        assert!(eta > 0. && c.abs() <= 1. && p("closure") < 1e-11);
        assert_eq!(c < -eta * 0.5, refund);
        assert_eq!(p("work") < 0., refund);
        close(p("work") / p("one"), v - 1., 1e-14);
        close(p("two") / p("one"), v, 1e-14);
        close(1. + eta * eta + 2. * eta * c, v, 1e-13);
        close(p("size"), (1. - eta).powi(2), 1e-15);
        close(p("size") + p("shape") + p("phase"), v, 1e-13);
        close(p("momentum") + p("spring"), v, 1e-13);
        assert!(p("shape") >= 0. && p("phase") >= 0. && p("defect") >= 0.);
        let even = 4. * (phi * 0.5).cos().powi(2) * (1. - p("odd"));
        let odd = 4. * (phi * 0.5).sin().powi(2) * p("odd");
        close(p("even_left"), even, 1e-14);
        close(p("odd_left"), odd, 1e-14);
        close(even + odd + p("defect") + p("cross"), v, 1e-13);
        assert!(p("cross").abs() <= 2. * ((even + odd) * p("defect")).sqrt() + 1e-14);
    }
    close(f("drive_one") / one, 1., 1e-10);
    close(f("drive_ratio"), ratio, 1e-10);
}

fn sweeps(scan: &[Row<'_>], weak: &[Row<'_>]) {
    let half = &scan[128];
    for (m, r) in scan.iter().enumerate() {
        assert_eq!(r["mode"], "scan");
        assert_eq!([x(r, "n"), x(r, "gear"), x(r, "m")], [64., 1., m as f64]);
        close(x(r, "phi"), TAU * m as f64 / 256., 1e-13);
        projection(r, matches!(m, 86..=170 | 342..=426));
        assert!(m == 128 || x(r, "ratio") > x(half, "ratio"));
    }
    assert_eq!(x(&scan[0], "drive_spring"), 0.);
    close(x(half, "drive_shape") / x(half, "ratio"), 0.8806, 0.00005);
    let grids = [16, 24, 32, 48, 64, 96, 128, 192, 256];
    for (i, group) in weak.chunks_exact(4).enumerate() {
        let n = grids[i / 4] as f64;
        let period = [8., 16.][(i / 2) % 2];
        for (r, gear) in group.iter().zip([4., 1., 0.125, 0.03125]) {
            assert_eq!([x(r, "n"), x(r, "period"), x(r, "gear")], [n, period, gear]);
            assert_eq!(r["mode"], ["physical", "tuned"][i % 2]);
            if i % 2 == 0 {
                close(x(r, "omega"), TAU / period, 1e-15);
            } else {
                close(x(r, "phi"), 8. * TAU / period, 1e-13);
            }
            projection(r, period == 16.);
            assert_eq!(r["bare_ratio"], group[0]["bare_ratio"]);
        }
        // Reducing gear fourfold divides the leading amplitude error by sixteen.
        close(x(&group[2], "change") / x(&group[3], "change"), 16., 0.02);
        let last = &group[3];
        close(
            x(last, "at16") / x(last, "gear").powi(2) / x(last, "bare_one"),
            1.,
            1e-4,
        );
        if n == 64. && i % 2 == 1 {
            let point = &scan[if period == 8. { 256 } else { 128 }];
            for k in ["ratio", "at16", "change", "drive_defect"] {
                assert_eq!(point[k], group[1][k]);
            }
        }
    }
    // Physical period 16, gear 1, at 48, 64, 128 and 256 cells per unit.
    let fixed = |index: usize| x(&weak[index * 16 + 9], "ratio");
    assert!(fixed(3) < fixed(4) && fixed(4) < fixed(6) && fixed(6) < fixed(8));
    assert!(fixed(4) < x(half, "ratio"));
}

fn cone(rows: &[Row<'_>]) {
    for (i, r) in rows.iter().enumerate() {
        let f = |k| x(r, k);
        let n = 16usize << (i / 28);
        let case = (i / 2) % 7;
        let fresh = i % 2 == 1;
        assert_eq!(
            r["case"],
            ["eight", "sixteen", "well22", "well40", "biased", "low", "linear"][case]
        );
        assert_eq!(r["branch"], ["keep", "replace"][i % 2]);
        assert_eq!([f("n"), f("gear")], [n as f64, [1., 4.][i / 14 % 2]]);
        assert_eq!(f("first_hits"), 0.);
        assert_eq!(
            f("y"),
            match case {
                5 => 0.03125,
                6 => 0.,
                _ => 0.125,
            }
        );
        assert_eq!(f("bias"), if case == 4 { 0.01 } else { 0. });
        assert!(
            f("first_peak") > 0.
                && f("last_near") < f("n") * 19.
                && f("first_return") >= f("n") * 23.
        );
        assert!(f("ray_error") < 1e-10 && f("speed_error") < 1e-10);
        let eligible = f("first_j") > 0.
            && ["pre", "gap", "initial_error", "free_mirror"]
                .iter()
                .all(|k| f(k) == 0.);
        assert_eq!(eligible, case < 4);
        assert_eq!(f("eligible"), u8::from(eligible) as f64);
        assert_eq!(f("unequal") == 0., eligible && fresh);
        assert_eq!(f("carried"), if fresh { f("at16") } else { 0. });
        assert_eq!(r["at16"], rows[i / 2 * 2]["at16"]);
        if fresh && eligible {
            for k in [
                "u_error",
                "j_error",
                "drive_error",
                "work_error",
                "q_error",
                "p_error",
            ] {
                assert_eq!(f(k), 0.);
            }
            assert_eq!(f("first_work"), f("second_work"));
        }
        if case < 5 {
            close(f("first_work"), f("at16"), 1e-14);
            close(
                f("at16") - f("carried") + f("second_work"),
                f("at24"),
                1e-14,
            );
        }
        if case == 6 {
            assert!(
                f("gap_hits") > 0.
                    && f("both_error").abs() < 1e-10
                    && f("split_error").abs() < 1e-10
            );
        }
    }
}

fn phase(rows: &[Row<'_>], weak: &[Row<'_>], cone: &[Row<'_>]) {
    // Cross-check the untouched state against the spectral decomposition.
    // The projection ends at 24 and the phase experiment ends its drive at 23.
    // The intervening free rotation preserves all norms and inner products.
    for (i, trial) in rows.chunks_exact(18).enumerate() {
        let n = 16 << (i / 4);
        let gear = [1, 4][i / 2 % 2];
        let period = [8, 16][i % 2];
        let w = weak
            .iter()
            .find(|r| {
                r["mode"] == "physical"
                    && x(r, "n") == n as f64
                    && x(r, "gear") == gear as f64
                    && x(r, "period") == period as f64
            })
            .unwrap();
        let s = x(w, "drive_one");
        let first = x(w, "first_work");
        let pair = &cone[(i / 2) * 14 + (i % 2) * 2..];
        for (b, chunk) in trial.chunks_exact(6).enumerate() {
            let plain = &chunk[0];
            close(x(plain, "state_defect") / s, x(w, "drive_defect"), 1e-11);
            close(
                x(plain, "correction") / s,
                x(w, "drive_defect") + x(w, "drive_cross"),
                1e-11,
            );
            close(
                x(plain, "prediction") / s,
                x(w, "drive_even_left") + x(w, "drive_odd_left") - 1.,
                1e-11,
            );
            close(x(plain, "at24"), x(w, "at24"), 1e-16);
            let signs = if period == 8 {
                [true, b == 1, b != 1, false, true]
            } else {
                [false, true, b != 1, true, true]
            };
            for (a, r) in chunk.iter().enumerate() {
                let f = |k| x(r, k);
                assert_eq!(
                    r["branch"],
                    [
                        "Untouched",
                        "ReverseQ",
                        "ReverseP",
                        "ReverseBoth",
                        "Replace",
                        "Disconnect"
                    ][a]
                );
                assert_eq!(
                    [f("n"), f("gear"), f("period"), f("cut")],
                    [n as f64, gear as f64, period as f64, (14 + 2 * b) as f64]
                );
                let payment = f("second_work");
                close(f("first_work"), first, 1e-16);
                close(
                    f("cut_potential") + f("cut_kinetic") + f("carried"),
                    first,
                    1e-15,
                );
                close(f("at19") + f("carried"), first, 1e-15);
                close(f("at23"), f("at24"), 1e-15);
                close(payment, f("deposit") - f("refund"), 1e-16);
                close(payment, f("at23") - f("at19"), 1e-15);
                close(payment, -f("skin_change"), 1e-15);
                close(
                    f("prediction"),
                    f("mirror_energy") + f("q_term") + f("p_term"),
                    1e-16,
                );
                close(payment, f("prediction") + f("correction"), 1e-15);
                close(
                    f("skin_signal"),
                    f("skin_projection").powi(2) * x(&chunk[4], "skin_signal") + f("skin_residue"),
                    1e-17,
                );
                close(f("carried"), if a == 4 { first } else { 0. }, 1e-15);
                assert!(f("free_error").abs() < 1e-11 && f("unresolved") == 0.);
                if a == 5 {
                    assert_eq!(f("deposit") + f("refund") + f("skin_signal"), 0.);
                    continue;
                }
                for k in ["second_work", "prediction", "skin_projection"] {
                    assert_ne!(f(k), 0.);
                    assert_eq!(f(k) > 0., signs[a]);
                }
                close(f("mirror_energy"), first, 1e-15);
                if a == 0 || a == 4 {
                    let counterpart = &pair[usize::from(a == 4)];
                    close(payment, x(counterpart, "second_work"), 1e-16);
                    close(f("at24"), x(counterpart, "at24"), 1e-16);
                }
                if a < 4 {
                    for (bit, key) in [(1, "q_term"), (2, "p_term")] {
                        let sign = if a & bit == 0 { 1. } else { -1. };
                        close(f(key), sign * x(plain, key), 1e-17);
                    }
                }
            }
            assert_eq!(chunk[3]["second_work"], trial[3]["second_work"]);
            let contrast =
                |k: &str| x(&chunk[3], k) - x(&chunk[1], k) - x(&chunk[2], k) + x(&chunk[0], k);
            close(contrast("prediction"), 0., 1e-17);
            assert!(contrast("second_work").abs() > 1e-12);
        }
        // Both differences turn at twice the free frequency between cuts.
        for (q, p) in [("q_term", "p_term"), ("cut_potential", "cut_kinetic")] {
            let delta = |i: usize| x(&trial[i], q) - x(&trial[i], p);
            close(
                delta(0) + delta(12),
                2. * (4. * n as f64 * x(w, "theta")).cos() * delta(6),
                1e-15,
            );
        }
    }
}

pub(super) fn check(dir: &Path) {
    let data = [
        "frozen", "device", "dense", "minima", "spectrum", "weak", "phase", "cone",
    ]
    .map(|name| fs::read_to_string(dir.join(format!("{name}.csv"))).unwrap());
    let [cpu, gpu, dense, minima, scan, weak, turns, rays] = data.each_ref().map(String::as_str);
    frozen(
        &rows(cpu, 4097),
        &rows(gpu, 4097),
        &rows(dense, 16),
        &rows(minima, 16),
    );
    let weak = rows(weak, 144);
    let rays = rows(rays, 112);
    sweeps(&rows(scan, 513), &weak);
    cone(&rays);
    phase(&rows(turns, 288), &weak, &rays);
}
