//! Infer recovered energy twice, from the incident planes and from
//! translation. The arc and rubbing solvers are absent here.
use super::*;
fn read_bits(raw: &str) -> f64 {
    assert_eq!(raw.len(), 16);
    let v = f64::from_bits(u64::from_str_radix(raw, 16).unwrap());
    assert!(v.is_finite() && v >= 0.);
    v
}
fn available(dose: f64, p: f64) -> f64 {
    dose + dose * dose / 1024. + 8. * p - p * p / 16.
}
type Beam = BTreeMap<Key, Vec<(usize, [f64; 4])>>;
fn optical() -> Beam {
    let mut out = Beam::new();
    for prefix in ["", "reserve/"] {
        for r in rows(&format!("{prefix}planes")) {
            let samples = out.entry(r.key()).or_default();
            let k = r.u("k");
            assert!(k > samples.last().map_or(0, |t| t.0) && k <= 48 * r.u("n"));
            let e = PAST.map(|h| read_bits(&r[h]));
            assert!(e.iter().any(|&v| v > 0.));
            samples.push((k, e))
        }
    }
    assert_eq!(out.len(), 83);
    // Independent replay of a free boundary on the three older grids.
    let archive = parse(&fs::read_to_string("docs/harp/duet_light.csv").unwrap());
    for old in &archive {
        let n = old.u("n");
        let e = out[&("base".to_string(), n)]
            .iter()
            .find(|(k, _)| *k == old.u("k"))
            .unwrap()
            .1;
        for (p, v) in PAST.into_iter().zip(e) {
            close(old.f(&format!("{p}_power")), v * n as f64, 1e-14)
        }
    }
    assert_eq!(archive.len(), 508);
    out
}
pub fn verify() {
    let beams = optical();
    let old = parse(&fs::read_to_string("docs/harp/wheels.csv").unwrap());
    let mut credit = BTreeMap::new();
    let mut doses = BTreeMap::new();
    for row in rows("roads").into_iter().chain(rows("reserve/roads")) {
        let past = &row["past"];
        let i = PAST.iter().position(|h| *h == past).unwrap();
        let samples = &beams[&row.key()];
        let e = samples.iter().map(|p| p.1[i]).sum::<f64>();
        let k = samples.iter().find(|p| p.1[i] != p.1[3]).map_or(0, |p| p.0);
        assert_eq!(row.u("difference"), k);
        assert_eq!(row.u("valid"), 1);
        assert!(row.f("disconnect") < 0.024 && row.f("replace") < 0.024 && row.f("light") == 0.);
        for name in ["road_error", "loaded_error", "momentum_error", "work_error"] {
            assert!(row.f(name) < 1e-11)
        }
        let dose = row.f("dose");
        doses.insert(row.key(), dose);
        close(e, row.f("absorbed"), 2e-14);
        close(row.f("axial"), (e - dose) / 8., 2e-14);
        let paid = available(dose, row.f("axial"));
        close(
            paid,
            row.f("R").powi(2) + row.f("T").powi(2) + row.f("strain") + row.f("heat"),
            2e-13,
        );
        assert!(credit.insert((row.key(), past.to_owned()), paid).is_none());
        if let Some(x) = old
            .iter()
            .find(|r| r.key() == row.key() && &r["branch"] == past)
        {
            for (a, b) in [
                ("press", "first"),
                ("difference", "changed"),
                ("free", "compare"),
            ] {
                assert_eq!(row.u(a), x.u(b))
            }
            close(row.f("axial"), x.f("axial"), 1e-15);
        } else {
            assert!(matches!(
                &row["case"],
                "fine" | "left1" | "right1" | "left10" | "right10"
            ))
        }
    }
    assert_eq!(credit.len(), 332);
    let power = |r: &Row| credit[&(r.key(), r["past"].to_owned())];
    for r in rows("throws") {
        let charged = r.f("stored") + r.f("total_heat");
        let debit = r.f("work_R") + r.f("work_T");
        let cost = r.f("R").powi(2) + r.f("T").powi(2) + charged;
        close(charged, debit, 1e-13);
        assert!(r.f("transfer_error") < 1e-13);
        if &r["device"] == "unpaid" {
            close(cost - power(&r), charged, 2e-13);
            assert!(r.f("balance") >= charged - 2e-13)
        } else {
            close(cost, power(&r), 2e-13);
            assert!(r.f("balance") < 1e-12)
        }
        if r.u("release") == 0 {
            assert!(r["margin"].is_empty() && r.u("hit") == 0 && &r["stop"] == "-");
            continue;
        }
        let copies = if matches!(&r["device"], "twin" | "halves") {
            2.
        } else {
            1.
        };
        let scale = if &r["device"] == "halves" { 0.5 } else { 1. };
        let roof = 0.03652916731650427_f64;
        let e = r.f("energy");
        close(copies * e, charged, 1e-13);
        close(copies * r.f("impact_heat"), r.f("total_heat"), 1e-13);
        let margin = e - 0.2 * scale * roof.powi(2);
        close(margin, r.f("margin"), 2e-18);
        assert_eq!(&r["stop"], if margin > 0. { "ROOF" } else { "LIP" });
        // Exact flight in a harmonic well, from s going up. Recover
        // fractional landing time without the stepper's root finder.
        let omega = (0.4_f64
            / match &r["device"] {
                "light" => 0.5,
                "heavy" => 2.,
                _ => 1.,
            })
        .sqrt();
        let xmax = (e / (0.2 * scale)).sqrt();
        let to_top = (0.01 / xmax).acos() / omega;
        let travel = if margin > 0. {
            to_top - (roof / xmax).acos() / omega
        } else {
            2. * to_top
        };
        let n = r.u("n") as f64;
        let elapsed = (r.u("hit") - r.u("release")) as f64 / n + r.f("offset");
        assert!(elapsed >= travel - 1e-9 && elapsed <= travel + 1. / n + 1e-9);
    }
    for r in rows("hands") {
        let held = 0.5 * (r.f("v_R").powi(2) + r.f("v_T").powi(2))
            + 2. * (r.f("x_R").powi(2) + r.f("x_T").powi(2));
        let used = held + r.f("heat");
        close(used, r.f("work_R") + r.f("work_T"), 1e-12);
        close(power(&r), used + r.f("R").powi(2) + r.f("T").powi(2), 1e-12);
    }
    for r in rows("carriage") {
        let expended = r.f("pointer_energy") + r.f("slide_energy") + r.f("heat");
        close(expended, r.f("work_R") + r.f("work_T"), 1e-12);
        close(
            expended + r.f("R").powi(2) + r.f("T").powi(2),
            power(&r),
            1e-12,
        );
        if r.u("release") == 0 {
            assert!(r["margin"].is_empty());
            continue;
        }
        let y = r.f("y");
        let height = if &r["device"] == "parked" {
            0.03660689904477761
        } else {
            0.027539158376496675 + 2.75 * (y - 0.32).max(0.)
        };
        close(height, r.f("roof"), 2e-16);
        close(0.001 * y * y, r.f("slide_energy"), 1e-17);
        close(r.f("energy") - 0.2 * height * height, r.f("margin"), 1e-17);
        close(
            r.f("landing_heat") + r.f("drag_and_clamp"),
            r.f("heat"),
            1e-16,
        );
        assert_eq!(&r["stop"], if r.f("margin") > 0. { "ROOF" } else { "LIP" })
    }
    for r in rows("words") {
        let d = doses[&r.key()];
        let i = PAST.iter().position(|&p| p == &r["past"]).unwrap();
        let e = beams[&r.key()].iter().map(|r| r.1[i]).sum::<f64>();
        close(
            r.f("energy_end") + r.f("heat_end"),
            e + d * d / 1024.,
            1e-12,
        );
    }
    for r in rows("trace").into_iter().chain(rows("guide")) {
        let p = r.f("axial");
        let arms = 0.5 * (r.f("v_R").powi(2) + r.f("v_T").powi(2))
            + 2. * (r.f("x_R").powi(2) + r.f("x_T").powi(2));
        let extra = if r.names.contains_key("guide") {
            0.5 * r.f("v").powi(2) + 0.2 * r.f("x").powi(2)
        } else {
            0.
        };
        close(
            available(0.25, p),
            r.f("R").powi(2) + r.f("T").powi(2) + arms + extra + r.f("heat"),
            1e-12,
        );
    }
    println!(
        "332 roads and 508 earlier light samples agree. Motion, contact heat and travel verified."
    );
}
