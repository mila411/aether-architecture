#![forbid(unsafe_code)]
//! Standalone cross-platform check. Run at the workspace root.
mod compare_tables;
const FILES: [(&str, usize); 11] = [
    ("source", 394),
    ("course", 14400),
    ("world", 97),
    ("timeline", 2410),
    ("spectra", 150),
    ("twins", 16),
    ("histories", 639),
    ("library", 90),
    ("scores", 120),
    ("chain", 198),
    ("leak", 225),
];

fn compare(table: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    let bin = matches!(key.as_bytes(), [b'b', b'1'..=b'8']);
    let positive = matches!(
        key,
        "emitted"
            | "return"
            | "incoming"
            | "received"
            | "withdrawn"
            | "stored"
            | "from_c"
            | "from_a"
            | "delivered"
            | "flying"
    ) || bin;
    let number = positive
        || matches!(
            key,
            "q" | "p"
                | "x"
                | "y"
                | "q1"
                | "q2"
                | "p1"
                | "p2"
                | "projection"
                | "peak_power"
                | "m1_tail"
                | "m2_tail"
                | "m2_max"
                | "rejected"
                | "dissipated"
                | "m1"
                | "m2"
                | "during"
                | "after"
                | "excess"
                | "error"
                | "bound"
                | "heat"
                | "pilot"
                | "clock"
                | "spent"
                | "initial"
                | "err_source"
                | "err_total"
                | "err_strain"
                | "component"
                | "free_max"
                | "before"
                | "c_bound"
                | "c_heat"
                | "escaped"
                | "travelling"
                | "a_bound"
                | "a_heat"
        )
        || (table == "spectra" && key == "later");
    if !number || (bin && a.is_empty()) {
        return if a == b {
            Ok(0.)
        } else {
            Err("label, parameter, event, count, decision or missing value changed")
        };
    }
    let parse = |v: &str| {
        v.parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or("missing or non-finite number")
    };
    let (x, y) = (parse(a)?, parse(b)?);
    let delta = (x - y).abs();
    if delta > 1e-10 {
        return Err("absolute difference above 1e-10");
    }
    if positive && (x < 0. || y < 0. || (x == 0.) != (y == 0.)) {
        return Err("negative reading or changed darkness");
    }
    if bin
        && [1e6, 1e8, 1e10, 1e12]
            .iter()
            .any(|s| (x * s).round() != (y * s).round())
    {
        return Err("changed quantized reading");
    }
    Ok(delta)
}
fn main() -> std::process::ExitCode {
    compare_tables::check("recall", &FILES, compare)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguish_dark_unfinished_shifted_and_misread() {
        for (key, x, y) in [
            ("wake", "", "1"),
            ("b1", "", "0"),
            ("b2", "0", ""),
            ("b5", "4.99e-9", "5.01e-9"),
            ("return", "0", "1e-25"),
            ("wrong", "1", "2"),
            ("old", "00", "0"),
            ("q", "NaN", "NaN"),
        ] {
            assert!(compare("world", key, x, y).is_err());
        }
        assert_eq!(compare("world", "b7", "", ""), Ok(0.));
        assert!(compare("twins", "p", "-1.", "-0.999999999999999").is_ok());
    }
}
