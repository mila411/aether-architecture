#![forbid(unsafe_code)]
use aether_yoke::blind::*;

#[test]
fn two_physical_preparations_give_the_same_local_file() {
    let mut blind = None;
    for (s, z, g) in [
        (Seed::Plus, 0.214770, 0.876486),
        (Seed::Minus, 0.246318, 0.985484),
        (Seed::Fresh, 0.246297, 0.985405),
        (Seed::Lock, 0.25, 1.),
    ] {
        let t = prepare(s, 256).unwrap();
        assert!((t.loads().iter().map(|v| v.width).sum::<f64>() - 0.5).abs() < 1e-12);
        assert!(t.loads().iter().all(|v| v.pump >= 0.));
        let a = t.replay(s, 1).unwrap();
        assert!(a.residual.abs() < 1e-12 && a.field_error < 1e-12 && a.after_error > 0.05);
        let b = encode(&a.teeth, false);
        let guess = read(&decode(&b).unwrap()).unwrap();
        assert_eq!(guess.separated, None);
        assert!((guess.product - 0.5).abs() < 2e-9);
        assert_eq!(blind.get_or_insert_with(|| b.clone()), &b);
        let visible = read(&decode(&encode(&a.teeth, true)).unwrap()).unwrap();
        let (flight, gain) = visible.separated.unwrap();
        assert!((flight - z).abs() < 3e-6 && (gain - g).abs() < 3e-6);
        assert!((flight - a.flight).abs() < 1e-8 && (gain - a.outgoing).abs() < 1e-8);
        let absent = t.unlit(s, 1).unwrap();
        assert_eq!(absent.reference, 0.);
        assert!(absent.field_error > 1e-3);
    }
}

#[test]
fn the_pumps_are_physical_inputs_not_receiver_overrides() {
    let tape = prepare(Seed::Minus, 128).unwrap();
    let cross = tape.replay(Seed::Plus, 1).unwrap();
    assert!(cross.field_error > 0.08);
    let eyes = read(&cross.teeth).unwrap();
    assert!(eyes.duration < cross.duration - 1e-5);
    let moved = tape.replay(Seed::Minus, 4).unwrap();
    assert!(moved.field_error > 1e-5);
}

#[test]
fn independent_smooth_preparations_approach_the_same_plateau() {
    for seed in [Seed::Plus, Seed::Minus] {
        let coarse = smooth(seed, 64).unwrap();
        let fine = smooth(seed, 512).unwrap();
        for sub in [1, 4] {
            let a = coarse.replay(seed, sub).unwrap();
            let b = fine.replay(seed, sub).unwrap();
            assert!(a.field_error > 6. * b.field_error && b.field_error < 0.0004);
            assert!((a.flight - b.flight).abs() < 1e-5);
        }
    }
}

#[test]
fn the_reader_rejects_a_foreign_column_instead_of_using_it() {
    let r = prepare(Seed::Lock, 64)
        .unwrap()
        .replay(Seed::Lock, 1)
        .unwrap();
    let b = encode(&r.teeth, false);
    for bad in [
        "".to_owned(),
        format!("minus\n{b}"),
        b.replacen("0 0", "0 0 0 0", 1),
        b.replace(' ', " 0 "),
        b.repeat(2),
    ] {
        assert!(decode(&bad).is_err());
    }
    let mut rack = r.teeth;
    rack[3].dose = f64::NAN;
    assert!(read(&rack).is_err());
}
