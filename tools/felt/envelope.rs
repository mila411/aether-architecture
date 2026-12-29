use super::{close, material::params, table, Row, MARK};
const SCALE: i128 = 1 << 42;
fn certified(r: &Row) {
    let mut work = r.f("field");
    assert!(work >= 0.);
    let device = &r["device"];
    for site in ["A", "B", "C"] {
        let [k, l, h, f, g, m, n] = params(device, site);
        let [x, y, v, u, z, w] =
            ["x", "y", "v", "u", "ref_x", "ref_y"].map(|s| r.f(&format!("{site}_{s}")));
        // Static admissibility in rational arithmetic. Stiffnesses
        // are multiples of 1/80, the dry limits of 1/100000.
        let dyadic = |z: f64| {
            let value = z * SCALE as f64;
            assert!(value.fract() == 0. && value.abs() < 1e15);
            value as i128
        };
        let [i, j] = [dyadic(z), dyadic(w)];
        let [a, b, c] = [k, l, h].map(|t| (80. * t).round() as i128);
        for (load, limit) in [(a * i + c * (i - j), f), (b * j + c * (j - i), g)] {
            assert!(100000 * load.abs() < (limit * 1e5).round() as i128 * 80 * SCALE)
        }
        let (p, q) = (x - z, y - w);
        work += 0.5 * (m * v * v + n * u * u + k * p * p + l * q * q + h * (p - q) * (p - q));
        let radius = r.f(&format!("r{site}"));
        let keff = (k * l + h * (k + l)) / (l + h);
        let min = (2. * r.f("delta") / keff).sqrt();
        assert!(radius > min);
        close(radius, min * (1. + 1e-8) + 1e-14, 1e-18 + min * 1e-12);
        assert!((z - x).abs() <= radius);
        let expected = if z - radius >= MARK {
            "plus"
        } else if z + radius <= -MARK {
            "minus"
        } else if z - radius > -MARK && z + radius < MARK {
            "blank"
        } else {
            "open"
        };
        assert_eq!(&r[&format!("class_{site}")], expected);
    }
    close(work, r.f("delta"), 1e-32 + 1e-12 * work)
}
pub fn check() {
    let rows = table("future");
    let original = table("range");
    let mut count = [0; 4];
    for (r, p) in rows.iter().zip(&original) {
        assert_eq!(r.key(5), p.key(5));
        for (a, b) in [
            ("B_x", "B"),
            ("B_y", "pad"),
            ("C_x", "C"),
            ("field", "field"),
            ("fixed", "fixed"),
        ] {
            assert_eq!(r.f(a), p.f(b))
        }
        certified(r);
        if r.u("fixed") == 0 && &r["device"] == "hold" && &r["case_in"] == "main" {
            let j = match &r["class_B"] {
                "blank" => 0,
                "plus" => 1,
                "minus" => 2,
                "open" => 3,
                _ => unreachable!(),
            };
            count[j] += 1
        }
    }
    assert_eq!(count, [1, 0, 14, 179]);
    let mut early = 0;
    for x in table("approach") {
        certified(&x);
        let late = rows
            .iter()
            .find(|r| {
                r.base()
                    && &r["past"] == "bare"
                    && r["device"] == x["device"]
                    && r["case_in"] == x["case_in"]
            })
            .unwrap();
        for site in ["A", "B", "C"] {
            let end = late.f(&format!("{site}_x"));
            assert!((end - x.f(&format!("{site}_ref_x"))).abs() <= x.f(&format!("r{site}")));
        }
        if &x["device"] == "hold" && &x["case_in"] == "main" && x.u("tick") == 2880 {
            assert!(x.f("field") > 0. && &x["class_B"] == "blank");
            early += 1
        }
    }
    assert_eq!(early, 1);
    println!("Uniform controls still uncertified at the horizon · blank, positive, negative, open {count:?}");
}
