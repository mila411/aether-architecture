//! Start at a measured first impact. No trajectory and no date of
//! return enters either the time integral or the static force balance.
use super::*;
use std::f64::consts::FRAC_PI_2;

fn half(energy: f64, b: f64, n: usize) -> f64 {
    // q=A sin(theta) removes the turning-point singularity.
    let k = 0.45;
    let d = ((k * k + 4. * b * energy).sqrt() - k) / 2.;
    let h = FRAC_PI_2 / n as f64;
    (0..n)
        .map(|i| {
            let s = ((i as f64 + 0.5) * h).sin();
            2. * h / (k + d * (1. + s * s)).sqrt()
        })
        .sum()
}
fn boundary(mut hi: f64, above: impl Fn(f64) -> bool) -> f64 {
    if above(0.) {
        return 0.;
    }
    assert!(above(hi));
    let mut lo = 0.;
    for _ in 0..90 {
        let m = (lo + hi) / 2.;
        if above(m) {
            hi = m
        } else {
            lo = m
        }
    }
    hi
}
fn u(x: f64) -> f64 {
    0.225 * x * x + 800. * x.powi(4)
}
fn slope(x: f64) -> f64 {
    0.45 * x + 3200. * x.powi(3)
}
fn travel(e: f64, f: f64) -> f64 {
    boundary(0.1, |a| u(a) + f * a >= e)
}

fn flights() {
    // Predict from Witness's original fixed-stop readings, before the
    // new recipient, using the velocity-equivalent energy at each stop.
    let old = read_table(
        &fs::read_to_string("docs/witness/throws.csv").unwrap(),
        true,
    );
    let runs = table("runs");
    let w = 0.4_f64.sqrt();
    let (mut lo, mut hi) = (0_f64, 100_000_f64);
    for past in PAST {
        let recorded = old
            .iter()
            .find(|r| r.base() && &r["past"] == past && &r["device"] == "solo")
            .unwrap();
        let impact = recorded.f("hit") - 1. + 64. * recorded.f("offset");
        let e = recorded.f("impact_heat");
        let arrival = |b| impact + 64. * half(e, b, 128);
        let dt = 64. * (CLEAR * w / (2. * e).sqrt()).asin() / w;
        let earliest = boundary(100_000., |b| arrival(b) + dt <= 1973.);
        // Quiet through 1956 requires the earliest first pass *after*
        // that section. A bound outside the tested span is inactive.
        let latest = if arrival(100_000.) > 1956. {
            100_000.
        } else {
            boundary(100_000., |b| arrival(b) <= 1956.)
        };
        lo = lo.max(earliest);
        hi = hi.min(latest);
        let root = arrival(3200.);
        close(root, impact + 64. * half(e, 3200., 512), 2e-10);
        let c = boundary(0.1, |a| 2. * u(a) >= e);
        let a = boundary(0.1, |a| u(a) + a * slope(a) >= e);
        let hold = travel(e, 0.02);
        assert!(slope(hold) < 0.02);
        for r in runs.iter().filter(|v| v.base() && &v["past"] == past) {
            close(r.f("at"), impact, 1e-6);
            match &r["device"] {
                "recall" => {
                    let sub = r.f("steps");
                    close(r.f("first_pass"), root, 0.009 / sub.powi(2));
                    relative(r.f("received"), e, 1e-8);
                }
                "hold" => {
                    relative(r.f("y").abs(), hold, 1e-8);
                    assert!(r.u("held") != 0);
                }
                "linear" => close(r.f("first_pass"), arrival(0.), 0.003),
                "stiff" => close(
                    r.f("first_pass"),
                    arrival(4000.),
                    0.012 / r.f("steps").powi(2),
                ),
                _ => (),
            }
        }
        println!(
            "{past:4} first return {root:.8} | centre limit {:.9} | first-turn lock {:.9}",
            e / (2. * c),
            slope(a)
        )
    }
    close(lo, 2460.85249, 0.0001);
    close(hi, 3961.00911, 0.0001);
    println!("Continuous four-history interval on the 64 mesh [{lo:.5}, {hi:.5})");
}

fn residue() {
    let rows = table("residue");
    let mut counts = [0; 4];
    let mut checks = 0;
    for group in rows.chunks_exact(4) {
        let first = &group[0];
        let m = first.f("mass");
        let f = first.f("drag");
        let mut retained = first.u("recall") == 1;
        let mut clear = true;
        for (j, r) in group.iter().enumerate() {
            assert_eq!(r.key(5), first.key(5));
            assert_eq!(&r["past"], PAST[j]);
            assert!(r.f("error") < 1e-12);
            let y = r.f("y");
            relative(r.f("strain"), u(y), 1e-13);
            close(r.f("margin"), f - slope(y).abs(), 1e-17);
            if r.u("held") > 0 {
                assert!(y != 0. && r.f("margin") >= 0.)
            }
            retained &= r.u("held") > 0
                && r.f("held") > r.f("back")
                && r.f("work") > 0.
                && r.u("misses") == 0
                && r["signs"].len() == 1;
            clear &= y.abs() >= CLEAR;
            if r.u("n") == 64 && (m == 0.999 || m == 1.001) && f == 5e-6 {
                // Local calculation of the weak mark. Never subtract two
                // totals of order one to resolve this amount of strain.
                let incoming = 2. * m * r.f("speed").powi(2) / (1. + m).powi(2);
                let at_zero = incoming - 2. * f * travel(incoming, f);
                let fraction = ((m - 1.) / (m + 1.)).powi(2);
                let left = at_zero * fraction;
                relative(r.f("work"), at_zero * (1. - fraction), 1e-11);
                let a = travel(left, f);
                assert!(slope(a) < f);
                relative(y.abs(), a, 1e-10);
                relative(r.f("strain"), u(a), 1e-10);
                checks += 1;
            }
        }
        for r in group {
            assert_eq!(r.u("retained"), retained as usize);
            assert_eq!(r.u("resolved"), (retained && clear) as usize);
            if retained && first.u("n") == 64 {
                assert_eq!(r.f("speed") * r.f("y") > 0., m < 1.);
                if &r["past"] == "late" {
                    let weak = 0.5 * r.f("speed").powi(2);
                    let strong = 0.5 * group[1].f("speed").powi(2);
                    assert!(r.f("y").abs() < mark_limit(weak, strong, 0.45));
                }
            }
        }
        if first.u("n") == 64 && first.main() {
            counts[0] += 1;
            counts[1] += first.u("recall");
            counts[2] += retained as usize;
            counts[3] += (retained && clear) as usize;
        }
    }
    assert_eq!(counts, [84, 84, 50, 0]);
    assert_eq!(checks, 48);
    println!("50 of 84 retained four static marks after recall. None cleared the original scale. Checked {checks} local energy reconstructions.");
}

// Conditional upper bound, derived after the runs in RESIDUE.md.
// Same passive recipient on both roads. One successful first crossing
// apiece, then rest with no further crossing, including an empty pass.
fn mark_limit(weak: f64, strong: f64, k: f64) -> f64 {
    assert!(weak > 0. && weak < strong && k > 0.);
    2. * (weak / strong) * (weak / k).sqrt()
}

fn clean_returns() {
    let rows = table("runs");
    let mut inputs = BTreeMap::new();
    for batch in rows.chunks_exact(4).filter(|r| r[0].main()) {
        let key = batch[0].key(2);
        let speeds = std::array::from_fn::<_, 4, _>(|i| {
            assert_eq!(batch[i].key(2), key);
            assert_eq!(&batch[i]["past"], PAST[i]);
            batch[i].f("speed")
        });
        // The material is idle up to contact, even on the control roads.
        let (v, count) = inputs.entry(key).or_insert((speeds, 0));
        assert_eq!(*v, speeds);
        *count += 1;
    }
    assert_eq!(inputs.len(), 83);
    let mut eligible = 0;
    let mut largest = 0_f64;
    for (key, (v, count)) in inputs {
        assert_eq!(count, 10);
        if !(v[0] < 0. && v[1] < 0. && v[2] > 0. && v[3] > 0.) {
            continue;
        }
        let strong = 0.5 * v[1].powi(2);
        let weak = 0.5 * v[2].powi(2);
        assert!(strong > 2.46e-4 && weak < 8.51e-8);
        let bound = mark_limit(weak, strong, 0.1);
        if key == "base,64" {
            assert!(weak < 5.34e-8);
            close(bound, 3.15773e-7, 1e-12);
            close(mark_limit(weak, strong, 0.45), 1.48857e-7, 1e-12);
        }
        largest = largest.max(bound);
        eligible += 1;
    }
    assert_eq!(eligible, 9);
    close(largest, 6.3595e-7, 1e-11);
    // Conservative rounding of both inputs in the less favourable direction.
    let upper = mark_limit(8.51e-8, 2.46e-4, 0.1);
    assert!(largest < upper && upper < 6.4e-7 && upper < CLEAR);
    println!("One clean return and rest, k >= 0.1. All {eligible} eligible roads require a weak offset below {upper:.4e}.");
}

pub fn verify() {
    flights();
    clean_returns();
    residue()
}
