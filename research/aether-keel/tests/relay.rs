#![forbid(unsafe_code)]
use aether_keel::{
    fixtures::{scale, PREPARATIONS, WEAK},
    relay::{Delay, Relay},
    Result,
};
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 3e-14, "{a} vs {b}");
}

fn read(offset: f64, a: f64, mass: f64) -> Result<Relay> {
    let mut q = Delay::centred(a, 0., WEAK);
    for e in &mut q.ends {
        e.mass = mass;
    }
    q.launch(scale("away", "away", offset)?)
}

#[test]
fn a_free_pair_reads_a_stopped_body() -> Result<()> {
    for name in PREPARATIONS {
        for d in [0.5, 0.75, 1., 1.25, 1.5] {
            let s = scale(name, name, d)?;
            let base = s.compare()?;
            let result = Delay::centred(2., 0., WEAK).launch(s);
            if d == 1. {
                assert_eq!(result.unwrap_err(), "coincident reflections");
                continue;
            }
            let r = result?;
            let [a, b] = r.deposits;
            let [l, h] = r.arrivals;
            close(r.price, 1. / 1024.);
            close(r.residual, 0.);
            close(r.momentum_error, 0.);
            close(base.received_at[0], a);
            close(base.received_at[1], b);
            assert_eq!(r.after_write.v, 0.);
            close(r.after_write.x, base.reader.x);
            assert!(a.max(b) < l.min(h));
            assert_eq!(l < h, a > b);
            assert_eq!(r.output[0].energy > r.output[1].energy, a < b);
            assert_eq!(r.ends[0].v, -r.ends[1].v);
            assert!(r.ends[1].v > 0.);
            let u = r.after_first.v.abs();
            close((l - h).abs(), 2. * r.after_write.x.abs() / (s.c + u));
            let speed = 2. * u * u / (s.c + (s.c * s.c + 2. * u * u).sqrt());
            close(r.reader.v.abs(), speed);
            close(
                r.output[0].energy - r.output[1].energy,
                s.c * r.reader.momentum(),
            );
            close(
                r.incident[0] + r.incident[1],
                r.output[0].energy + r.output[1].energy + r.reader.kinetic(),
            );
        }
    }
    Ok(())
}

#[test]
fn the_mirror_pair_can_write_an_order_of_its_own() -> Result<()> {
    let mut counts = [0; 3];
    for name in PREPARATIONS {
        for d in [0.5, 0.75, 1., 1.25, 1.5] {
            for z in [-1. / 2048., -1. / 8192., 1. / 8192., 1. / 2048.] {
                let r = Delay::centred(2., z, WEAK).launch(scale(name, name, d)?)?;
                let x = r.after_write.x;
                let left = r.output[0].energy > r.output[1].energy;
                assert_eq!(left, x > 2. * z);
                close(
                    (r.arrivals[0] - r.arrivals[1]).abs(),
                    2. * (x - 2. * z).abs() / (8. + r.after_first.v.abs()),
                );
                counts[if x == 0. {
                    0
                } else if left == (x > 0.) {
                    1
                } else {
                    2
                }] += 1;
            }
        }
    }
    assert_eq!(counts, [16, 46, 18]);
    Ok(())
}

#[test]
fn the_order_signal_survives_a_shorter_interval_but_costs_light() -> Result<()> {
    let mut last = f64::INFINITY;
    let start = read(0.5, 2., 0.5)?;
    for k in 1..=32 {
        let r = read(1. - 2f64.powi(-k), 2., 0.5);
        if k >= 28 {
            assert_eq!(r.unwrap_err(), "coincident reflections");
        } else {
            let r = r?;
            assert_eq!(r.output, start.output);
            assert!(r.arrivals[0] - r.arrivals[1] < last);
            last = r.arrivals[0] - r.arrivals[1];
        }
    }
    for a in [1.5, 2., 4., 8., 32.] {
        assert_eq!(read(0.5, a, 0.5)?.output, start.output)
    }
    let mut strength = f64::INFINITY;
    for k in (6..=18).step_by(2) {
        let e = 2f64.powi(-k);
        let r = Delay::centred(2., 0., e).launch(scale("away", "away", 0.5)?)?;
        let difference = r.output[0].energy - r.output[1].energy;
        assert!(difference > 0. && difference < strength);
        assert!((7.5..8.001).contains(&(difference / (e * e))));
        strength = difference;
    }
    Ok(())
}

#[test]
fn two_reversals_between_absorptions_can_hide_the_motion() -> Result<()> {
    for (d, early) in [(0.5, 1.), (1.5, 1.5)] {
        let base = scale("away", "away", d)?.compare()?;
        let matched = read(d, early, 1. / 48.)?;
        let [a, b] = matched.deposits;
        let [l, r] = matched.arrivals;
        assert!(a.min(b) < l.min(r) && l.max(r) < a.max(b));
        assert!(a.max(b) > base.received_at[0].max(base.received_at[1]));
        close(matched.after_first.v, -base.first_velocity);
        close(matched.reader.v, 0.);
        assert!(matched.reader.x.abs() < base.reader.x.abs());
        for i in 0..2 {
            close(matched.incident[i], base.returned[i]);
            close(matched.output[i].energy, base.returned[i]);
        }
        for m in [1. / 128., 0.5] {
            let early_run = read(d, early, m)?;
            let left = early_run.output[0].energy > early_run.output[1].energy;
            assert_eq!(left, (d < 1.) == (m > 1. / 48.));
        }
        let split = read(d, early + 5. / 4096., 1. / 48.)?;
        let last = split.deposits[0].max(split.deposits[1]);
        let [l, r] = split.arrivals;
        assert!(l.min(r) < last && last < l.max(r));
        assert_eq!(split.output[0].energy > split.output[1].energy, d < 1.);
        assert!(split.after_write.v.abs() > 0.007);
    }
    Ok(())
}

#[test]
fn ties_and_unrealizable_controls_are_not_a_dark_output() -> Result<()> {
    let s = scale("away", "away", 0.5)?;
    assert_eq!(read(0.5, 0.5, 0.5).unwrap_err(), "coincident reflections");
    for q in [
        Delay::centred(0., 0., WEAK),
        Delay::centred(2., 3., WEAK),
        Delay::centred(2., 0., 0.),
        Delay::centred(2., 0., f64::NAN),
    ] {
        assert!(q.launch(s).is_err());
    }
    let mut bad = s;
    bad.light[0] *= 2.;
    assert!(Delay::centred(2., 0., WEAK).launch(bad).is_err());
    Ok(())
}
