#![forbid(unsafe_code)]
use aether_toll::{
    contact::Motion,
    instrument::*,
    lab::{run, Pulse},
    loopback::End,
    orbit::Orbit,
    Result,
};

#[test]
fn force_at_the_seat_certifies_an_exact_idle_orbit() -> Result<()> {
    for (word, count) in WORDS.into_iter().zip([1, 0, 0]) {
        let (orbit, n) = Orbit::prepare(cavity(), 512, word, WRITE)?;
        assert_eq!(count, n);
        assert!(orbit.slack() > 0.06);
        let mut repeated = 0;
        let r = run(cavity(), 512, 40., &prepare(word, WRITE)?, |t, s| {
            if t >= 4. {
                assert_eq!(s.incident[1], orbit.trace()[(t * 512.) as usize % 2048]);
                assert_eq!(s.step.out[0], 0.);
                assert_eq!(s.step.after, Motion::default());
                repeated += 1;
            }
        })?;
        assert_eq!(repeated, 36 * 512);
        assert!((r.live() - orbit.energy()).abs() < 1e-13);
    }
    Ok(())
}

#[test]
fn phase_selects_a_history_and_reading_changes_it() -> Result<()> {
    for n in [128, 512, 2048] {
        for (p, expected) in [
            (0., [0, 0, 0]),
            (0.25, [1, 0, 0]),
            (13. / 32., [1, 1, 0]),
            (21. / 32., [0, 1, 0]),
        ] {
            let q = Probe::fixed(p);
            for (w, k) in WORDS.into_iter().zip(expected) {
                let (s, _) = Orbit::prepare(cavity(), n, w, WRITE)?;
                let (a, changed) = s.query(q)?;
                assert!(a.locked() && a.difference > 0.);
                assert_eq!(a.strikes.len(), k);
                let (b, _) = changed.unwrap().query(q)?;
                assert!(b.strikes.is_empty());
                let [l, r] = prepare(w, WRITE)?;
                let full = run(cavity(), n, 20., &[l, r, q.light(2), q.light(3)], |_, _| {})?;
                let late: Vec<_> = full.strikes.iter().filter(|e| e.time >= 8.).collect();
                assert_eq!(late.len(), k);
                for (x, y) in a.strikes.iter().zip(late) {
                    assert_eq!(8. + x.time, y.time);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn travelling_queries_are_paid_at_launch() -> Result<()> {
    for w in WORDS {
        let mut t = 0.;
        let mut dose = 0.;
        let mut first = None;
        feed(256, w, 12.25, |a| {
            if t > 1. && a != 0. {
                first.get_or_insert(t);
            }
            t += 1. / 256.;
            dose += a * a / 256.;
            Ok(())
        })?;
        assert_eq!(first, Some(12.25));
        assert_eq!(dose, WRITE * WRITE / 4. + 0.375 * (23. / 128_f64).powi(2));
    }
    Ok(())
}

#[test]
fn no_clamp_and_no_motion_leave_no_distinguishable_future() -> Result<()> {
    let mut tapes = vec![];
    for w in WORDS {
        let [a, b] = prepare(w, WRITE)?;
        let mut suffix = vec![];
        let mut spec = cavity();
        spec.end = End::DUMP;
        let r = run(
            spec,
            256,
            12.,
            &[a, b, Pulse::new(8.25, 0.375, 23. / 128.)],
            |t, s| {
                if t >= 4. {
                    suffix.push(s.step.out);
                }
            },
        )?;
        assert_eq!(r.before_return.unwrap(), (Motion::default(), 0.));
        assert_eq!(r.strikes.len(), usize::from(w == "++"));
        tapes.push(suffix);
        assert!(Orbit::prepare(spec, 256, w, WRITE).is_err());
    }
    assert_eq!(tapes[0], tapes[1]);
    assert_eq!(tapes[0], tapes[2]);
    Ok(())
}

#[test]
fn a_changed_write_amplitude_can_destroy_the_preparation() -> Result<()> {
    assert_eq!(Orbit::prepare(cavity(), 512, "-+", 0.5)?.1, 1);
    assert_eq!(Orbit::prepare(cavity(), 512, "-+", WRITE)?.1, 0);
    assert!(prepare("++-", 0.5).is_err());
    assert!(Road::new(256, 0.1).is_err());
    Ok(())
}
