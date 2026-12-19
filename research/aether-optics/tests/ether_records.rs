//! Lightweight checks on the published measurements. The simulation
//! that generates them lives in examples/ether_world.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    let mut lines = text.lines();
    let columns = lines.next().unwrap().split(',').count();
    lines.map(move |line| {
        let v = line.split(',').collect::<Vec<_>>();
        assert_eq!(v.len(), columns);
        v
    })
}

fn f(s: &str) -> f64 {
    let value = s.parse::<f64>().unwrap();
    assert!(value.is_finite());
    value
}

#[test]
fn references_are_the_actual_first_phase_measurements() {
    for (old, archive, offset, n) in [
        (
            include_str!("../../../docs/exchange/growth.csv"),
            include_str!("../../../docs/ether/growth.csv"),
            7,
            9,
        ),
        (
            include_str!("../../../docs/exchange/birth.csv"),
            include_str!("../../../docs/ether/birth.csv"),
            8,
            11,
        ),
    ] {
        assert_eq!(rows(archive).count(), n);
        for (i, row) in rows(archive).enumerate() {
            assert_eq!(i * 4, row[1].parse::<usize>().unwrap());
            let prev = rows(old)
                .find(|v| v[0] == row[0] && v[1] == "193" && v[2] == "12" && v[3] == row[1])
                .unwrap();
            let mut worst = 0f64;
            for j in 0..3 {
                assert_eq!(f(prev[offset + j]), f(row[2 + 2 * j]));
                worst = worst.max((f(row[2 + 2 * j]) - f(row[3 + 2 * j])).abs());
            }
            assert!(worst < 1e-10 && (worst - f(row[8])).abs() < 1e-17);
        }
    }
    let first = include_str!("../../../docs/records/phase_spinodals.csv");
    let second = include_str!("../../../docs/ether/cycle.csv");
    assert_eq!(rows(second).count(), 6);
    for v in rows(second) {
        let reference = rows(first).find(|u| v[0] == u[0]).unwrap();
        for (i, j) in [(1, 2), (2, 3), (3, 5), (4, 5), (5, 7), (6, 7)] {
            assert_eq!(f(v[i]), f(reference[j]));
        }
    }
}

#[test]
fn count_refusals_and_errors_separately() {
    let series = include_str!("../../../docs/ether/series.csv");
    let mut words = std::collections::BTreeSet::new();
    let mut unresolved = 0;
    for row in rows(series) {
        let expected = row[0];
        let answer = row[6];
        assert_eq!(expected.len(), answer.len());
        let held = answer.matches('?').count();
        let errors = expected
            .bytes()
            .zip(answer.bytes())
            .filter(|(x, y)| *y != b'?' && x != y)
            .count();
        assert_eq!(row[8].parse::<usize>().unwrap(), errors);
        assert_eq!(row[9].parse::<usize>().unwrap(), held);
        if expected.len() == 4 {
            assert!(words.insert((expected, row[5])));
            assert_eq!(answer, expected);
        }
        unresolved += held;
    }
    assert_eq!(words.len(), 32);
    assert!(unresolved > 0);
}

#[test]
fn a_written_sheet_can_outlive_the_response_of_its_relays() {
    let data = include_str!("../../../docs/ether/sheet.csv");
    let mut count = 0;
    for v in rows(data) {
        assert!(f(v[6]) < 1e-12);
        assert!(f(v[7]) > 0.99 && f(v[8]) > 0.99 && f(v[9]) < 1e-3);
        let mask: String = v[11..15]
            .iter()
            .map(|s| {
                if f(s) < aether_optics::ether::relay::SENSITIVITY {
                    '1'
                } else {
                    '0'
                }
            })
            .collect();
        assert_eq!(mask, v[15]);
        assert_eq!(mask, if v[1] == "1" { "1100" } else { "0000" });
        count += 1;
    }
    assert_eq!(count, 4);
}

#[test]
fn light_and_rotor_signals_are_independent_witnesses() {
    let data = include_str!("../../../docs/ether/glow.csv");
    assert_eq!(rows(data).count(), 24 * 11);
    let pick = |name: &str, time: &str| rows(data).find(|r| r[0] == name && r[3] == time).unwrap();
    let late = |name: &str| pick(name, "120");
    let x = late("x");
    let y = late("y");
    let saturated = pick("x", "84");
    assert_eq!(f(saturated[18]), 1.);
    assert!(f(x[13]) - f(saturated[13]) > 0.8 && f(x[14]) < 1e-20);
    assert!((f(y[14]) - f(x[13])).abs() < 1e-8 && f(y[13]) < 1e-20);
    assert!(f(late("fine")[16]).abs() < 0.3 * f(x[16]).abs());
    for name in ["mesh_1", "mesh_2", "mesh_3"] {
        let r = late(name);
        assert_eq!(f(r[17]), 0.5);
        assert!(f(r[5]) > 9. && f(r[13]) > 3. && f(r[14]) < 1e-20);
    }
    for name in ["phase_only", "neither", "blank"] {
        assert_eq!(f(late(name)[5]), 0.);
    }
    for name in [
        "no_light",
        "no_axial",
        "no_phase",
        "axial_only",
        "light_only",
    ] {
        assert!(f(late(name)[5]) > 5.);
    }
    let disconnected = late("uncoupled");
    assert!(f(disconnected[5]) < 0.001 && f(disconnected[13]) > 2.);
    assert!(f(late("accident")[14]) > 0.5);
    assert!(f(late("strong")[14]) > f(late("strong")[13]));
}
