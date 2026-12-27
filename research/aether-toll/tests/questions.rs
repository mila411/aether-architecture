#![forbid(unsafe_code)]
use aether_toll::{
    contact::Motion,
    instrument::{cavity, prepare, touch, Probe, WORDS, WRITE},
    lab::{run, Pulse},
    loopback::{End, Mount},
    observer::Light,
    orbit::Orbit,
    Result,
};

#[test]
fn shifted_light_finds_a_response_only_after_repeated_reading() -> Result<()> {
    for n in [128, 512, 2048] {
        for word in WORDS {
            for prior in [0, 32] {
                for phase in [0.375, 0.625] {
                    let mut high = 0_f64;
                    let mut paid = 0.;
                    touch(n, word, prior, phase, |Light { sent, back }| {
                        paid += sent * sent / n as f64;
                        high = high.max((sent + back).abs());
                        Ok(())
                    })?;
                    assert_eq!(paid, 1. / 4096.);
                    assert_eq!(
                        high > 1. / 1024.,
                        word == "++" && (prior == 0) == (phase == 0.375)
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn weak_reading_changes_the_orbit_without_hitting_the_die() -> Result<()> {
    for w in WORDS {
        let (mut o, _) = Orbit::prepare(cavity(), 512, w, WRITE)?;
        for _ in 0..32 {
            let (s, next) = o.query(Probe::new(0.375, 0.25, 1. / 32.))?;
            assert_eq!(s.difference > 0., w == "++");
            assert!(s.locked() && s.strikes.is_empty());
            assert!((o.energy() + s.incident - s.escaping - s.next - s.loss).abs() < 1e-12);
            o = next.unwrap();
        }
    }
    Ok(())
}

#[test]
fn a_pair_of_questions_creates_its_own_answer() -> Result<()> {
    let a = Probe::fixed(0.25).light(2);
    let b = Probe::fixed(21. / 32.).light(3);
    for z in [End::Clamp, End::DUMP] {
        for drive in [vec![a], vec![b], vec![a, b]] {
            let mut start = Motion::default();
            let r = run(Mount { end: z, ..cavity() }, 512, 20., &drive, |t, s| {
                if t < 12. {
                    start = s.step.after;
                }
            })?;
            assert_eq!(start, Motion::default());
            assert_eq!(
                r.strikes.len(),
                usize::from(z == End::Clamp && drive.len() == 2)
            );
        }
    }
    Ok(())
}

#[test]
fn the_prepared_alphabet_is_an_assumption() -> Result<()> {
    let spec = cavity();
    let p = Probe::fixed(21. / 32.).light(2);
    let split = 25. / 256.;
    let other = [
        Pulse::new(0., split, -WRITE),
        Pulse::new(split, 0.25 - split, WRITE),
        p,
    ];
    let [a, b] = prepare("-+", WRITE)?;
    for (drive, k) in [([a, b, p], 0), (other, 1)] {
        let r = run(spec, 1024, 12., &drive, |_, _| {})?;
        assert_eq!(r.strikes.iter().filter(|s| s.time < 4.).count(), k);
        assert_eq!(r.strikes.iter().filter(|s| s.time >= 8.).count(), 1);
    }
    Ok(())
}
