//! Recover the wave inside every section from four boundary histories.
//! No line class, spring solver or cached field sum is imported here.
use super::*;
const Q: usize = 4;
const RATE: usize = 256;
const H: f64 = 1. / RATE as f64;

fn check(trial: &Row, samples: &[Row], wave: &[[f64; 4]]) {
    let (n, m, z, g, mass, spring) = match &trial["device"] {
        "echo" => (336, 128, 24., 0.5, 1., 512.),
        "short" => (208, 128, 8., 0.75, 1., 512.),
        "pure" => (208, 128, 8., 0.5, 1., 512.),
        "phantom" => (352, 160, 8., 0.5, 16., 24.),
        "duet" => (336, 352, 6.75, 0.5, 48., 24.),
        _ => unreachable!(),
    };
    let mut y = 0.;
    let mut displacement = 0.;
    let mut work = 0.;
    let mut first = 0;
    let mut supported = false;
    for j in 1630 * Q..wave.len() {
        let [launch, left, right, returned] = wave[j];
        let [a, near, _, _] = wave[j - n];
        let [_, _, far, b] = wave[j - m];
        let r = (8. - z) / (8. + z);
        close(left, r * a + (1. - r) * b, 1e-16);
        close(right, (1. + r) * a - r * b, 1e-16);
        close(
            8. * (a * a - left * left),
            z * (right * right - b * b),
            1e-16,
        );
        y += H * (returned - (1. - 2. * g) * far) / g;
        if trial.u("both") > 0 && j > trial.u("seat") && j <= trial.u("clear") {
            assert_eq!((far, returned), (0., 0.));
        }
        if j >= trial.u("near") {
            displacement += H * (launch + near);
            work += H * 8. * (near * near - launch * launch);
            if first == 0 && displacement.abs() >= CLEAR {
                first = j;
                close(displacement, trial.f("x"), 1e-16);
                close(work, trial.f("work"), 1e-16)
            }
        } else {
            assert_eq!(near, 0.)
        }
        if j % Q != 0 {
            continue;
        }
        let row = &samples[j / Q - 1630];
        assert_eq!(row.u("k") * Q, j);
        assert_eq!(&row["device"], &trial["device"]);
        assert_eq!(&row["past"], &trial["past"]);
        close(row.f("y"), y, 1e-15);
        close(
            row.f("far"),
            0.5 * (mass * row.f("u").powi(2) + spring * row.f("y").powi(2)),
            1e-16,
        );
        let span = |size: usize, i: usize| {
            wave[j + 1 - size..=j]
                .iter()
                .map(|s| s[i] * s[i] + s[i + 1] * s[i + 1])
                .sum::<f64>()
        };
        let line = H * (8. * span(n, 0) + z * span(m, 2));
        close(row.f("line"), line, 1e-16);
        if j >= trial.u("near") {
            assert_eq!(&row["guide"], "return");
            close(row.f("x"), displacement, 1e-15);
            close(
                0.2 * row.f("x").powi(2) + 0.5 * row.f("v").powi(2),
                work,
                1e-15,
            )
        }
        if trial.u("both") != 0 && j >= trial.u("both") && j < trial.u("near") {
            for k in [
                "R", "T", "x", "v", "x_R", "v_R", "x_T", "v_T", "drum", "y", "u",
            ] {
                assert_eq!(row.f(k), 0.)
            }
            assert_eq!(&row["guide"], "drive");
            close(trial.f("stored"), line, 1e-16);
            supported = true
        }
    }
    assert_eq!(supported, trial.u("both") != 0);
    assert_eq!(first, trial.u("clear"));
}

pub fn verify() {
    let runs = table("runs");
    let base = runs
        .iter()
        .filter(|r| r.base() && r.main())
        .map(|r| ((&r["device"], &r["past"]), r))
        .collect::<BTreeMap<_, _>>();
    let mut fields = BTreeMap::new();
    let trace = table("trace");
    for seq in trace.chunks_exact(681) {
        let name = (seq[0]["device"].to_owned(), seq[0]["past"].to_owned());
        assert!(fields.insert(name, vec![[0.; 4]; 2310 * Q + 1]).is_none());
    }
    for r in table("waves") {
        let k = (r["device"].to_owned(), r["past"].to_owned());
        let cell = &mut fields.get_mut(&k).unwrap()[r.u("tick")];
        assert_eq!(*cell, [0.; 4]);
        *cell = ["launch", "left", "right", "return"].map(|k| r.f(k));
        assert_ne!(*cell, [0.; 4])
    }
    for seq in trace.chunks_exact(681) {
        let r = &seq[0];
        check(
            base[&(&r["device"], &r["past"])],
            seq,
            &fields[&(r["device"].to_owned(), r["past"].to_owned())],
        )
    }
    for v in table("rest").chunks_exact(4) {
        let r = base[&(&v[0]["device"], &v[0]["past"])];
        assert!(r.u("both") > 0);
        for (x, k) in v.iter().zip(["dark", "removed", "terminated", "inverted"]) {
            assert_eq!(&x["copy"], k);
            assert_eq!(x.u("cut"), r.u("both"));
            assert_eq!(x.key(2), v[0].key(2));
            assert!(x.f("error").abs() < 1e-13 && x.f("heat") >= 0.);
            match k {
                "removed" => {
                    assert_eq!(r.f("stored"), x.f("removed"));
                    assert_eq!(x.u("clear") + x.u("wake"), 0);
                    assert_eq!(x.f("work"), 0.);
                }
                "inverted" => {
                    assert_eq!(x.f("removed"), 0.);
                    assert_eq!(x.f("impulse"), 2. * v[1].f("impulse"));
                    assert_eq!(x.f("x"), -r.f("x"));
                    assert_eq!(x.u("clear"), r.u("clear"));
                }
                "dark" => {
                    assert_eq!(x.f("max_delta"), 0.);
                    assert_eq!(x.f("x"), r.f("x"));
                    assert_eq!(x.u("wake"), r.u("wake"))
                }
                "terminated" => {
                    assert_eq!(x.u("wake"), 0);
                    if r.u("stayed") == 1 {
                        assert_eq!(x.f("x"), r.f("x"));
                        assert_eq!(x.u("clear"), r.u("clear"))
                    }
                }
                _ => unreachable!(),
            }
        }
    }
    let r = base[&("echo", "once")];
    assert_eq!([r.u("both"), r.u("clear"), r.u("wake")], [7824, 7863, 7909]);
    assert!(r.f("x") >= CLEAR && base[&("pure", "once")].f("x") <= -CLEAR);
    println!("Rebuilt eight travelling fields and checked 104 continuations from rest")
}
