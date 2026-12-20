#![forbid(unsafe_code)]
use aether_ember::{
    circuit::{Circuit, Inspection},
    device::{disturbed_ring, sleeper, Witness},
    duet::{Detection, Duet, Phase, Record},
    junction::{Pair, Plate},
    transport::{Contact, Receipt, UNIT},
    trio::Trio,
    Emitter, Source,
};
use aether_undertone::{
    apparatus::{specimen, Ring},
    Chain,
};

fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 2e-10 * (1. + a.abs() + b.abs()),
        "{a} and {b}"
    );
}

#[test]
fn an_equal_phase_is_not_evidence_in_darkness() {
    let dark = Record::default().phase(0, 123456);
    assert_eq!(dark.excursion(), 0.);
    assert!(!dark.visible());
    let mut limit = Phase {
        cycles: [100; 2],
        power: [0.1; 2],
        bracketed: 100,
        ..Default::default()
    };
    assert!(!limit.visible());
    limit.cycles = [101; 2];
    assert!(limit.visible());
}

#[test]
fn crossing_interpolation_does_not_wrap_whole_laps() {
    let pulses = |period: u64| {
        (0..=120)
            .map(|t| Detection {
                at: t * UNIT,
                field: if t % period == 0 { -1. } else { 1. },
            })
            .collect()
    };
    let r = Record {
        free: [pulses(10), pulses(5)],
        ..Default::default()
    };
    let p = r.phase(0, 120 * UNIT);
    assert_eq!(p.cycles, [12, 24]);
    near(p.change, 11.);
    near(p.excursion(), 11.);
    near(p.means[0], 0.1);
    near(p.means[1], 0.2);
}

#[test]
fn half_a_turn_is_paid_for_with_light() {
    let run = |t: f64| {
        let r = Duet::default().run(16384 * UNIT, |_, _| t).unwrap();
        assert!(r.error() < 1e-8);
        r.phase(8192 * UNIT, 16384 * UNIT)
    };
    let a = run(0.);
    let b = run(0.5);
    assert!(a.excursion() > 3. && b.visible() && b.excursion() < 0.001);
    assert!(b.min > 0.48 && b.max < 0.55);
    assert!(b.means[0] < a.means[0] && b.means[1] < a.means[1]);
}

#[test]
fn a_passive_plate_cannot_duplicate_its_incident_light() {
    let mut p = Plate::new([3, 5]).unwrap();
    for (i, x) in [1., -1.].into_iter().enumerate() {
        let end = 10 - 2 * i as u64;
        p.send(
            Contact {
                site: i,
                start: 0,
                end,
                next: end + 9,
                receipt: Receipt::default(),
            },
            x,
        )
        .unwrap();
    }
    near(p.stored(), 2.);
    let r = p.take(13, 22).unwrap();
    near(r.dark, 0.);
    near(r.bright.powi(2), 2.);
    near(r.escaped + p.stored(), 0.);
    let late = p.take(22, 100).unwrap();
    near(late.bright.powi(2) + late.dark.powi(2), 0.);
    assert!(Plate::new([0, 1]).is_err());
}

#[test]
fn uncollected_flights_and_shutters_are_in_the_ledger() {
    let mut pair = Pair::new(Duet::default(), [UNIT, UNIT + 37]).unwrap();
    let mut trio = Trio::new(1., false, 0.5).unwrap();
    let (a, b) = (pair.stored(), trio.stored());
    let (mut pa, mut pb) = (0., 0.);
    for k in 1..=4096 {
        let y = pair
            .exposure(47 + (k - 1) * 1019, 47 + k * 1019, |c| {
                if c.site == 0 && k > 1536 {
                    [0., 0.]
                } else {
                    [1.; 2]
                }
            })
            .unwrap();
        pa += y.dark.powi(2) + y.bright.powi(2);
        pb += trio.receive().unwrap().map(|x| x * x).iter().sum::<f64>();
        if k % 127 == 0 {
            near(a, pair.stored() + pair.exported + pa);
            near(b, trio.stored() + trio.exported + pb);
        }
    }
    assert!(trio.spent.into_iter().all(|x| x.is_some()));
}

#[test]
fn warm_still_lines_cannot_emit_and_returned_light_eventually_pays_loss() {
    let law = specimen();
    let hot = Chain::prepare(law, &[0.; 12], &[0.; 11], &[0.25; 12]).unwrap();
    let mut ring = Ring::close(vec![hot; 3], 12, 0.25).unwrap();
    for _ in 0..20 {
        let mut ports = [0.; 3];
        ring.step(&[0.; 3], &mut ports).unwrap();
        assert_eq!(ports, [0.; 3]);
        assert_eq!(ring.mobile(), 0.);
        assert!(ring.stored() > 1.);
    }
    let mut r = disturbed_ring(0.25).unwrap();
    for _ in 0..3 {
        r.step(&[0.11, -0.02, 0.07], &mut [0.; 3]).unwrap();
    }
    for _ in 0..64 {
        let energy = r.mobile();
        for _ in 0..13 {
            r.step(&[0.; 3], &mut [0.; 3]).unwrap();
        }
        assert!(r.mobile() <= energy * (1. - law.loss + 1e-12));
    }
}

#[test]
fn high_incident_energy_alone_cannot_start_the_sleeper() {
    for (fuel, scale, t, retained) in [
        (0., 1., 1., false),
        (0., 1.056, 0.5, false),
        (16., 1., 1., false),
        (16., 1.056, 0.5, true),
    ] {
        let mut w = Witness::new(Source { fuel, ..sleeper() }).unwrap();
        let mut source = Source::default();
        source.material.link *= scale;
        let mut donor = Emitter::new(source).unwrap();
        let mut balance = w.stored();
        let mut solo = 0.;
        for k in 0..8192 {
            let x = if k < 4096 {
                t * donor.step(0.).unwrap().free
            } else {
                0.
            };
            let g = w.step(x).unwrap();
            // The load absorbs the face, so do not count it a second time.
            balance += x * x - g.exported;
            if k >= 6144 {
                solo += g.field * g.field;
            }
        }
        near(w.stored(), balance);
        if !retained {
            assert!(solo < 1e-14);
        } else {
            assert!(solo > 0.05 && w.fuel() < fuel);
        }
    }
}

#[test]
fn energy_at_rest_and_inaccessible_motion_do_not_start_a_circuit() {
    for (speed, fraction) in [(0., 0.25), (0.25, 0.)] {
        let mut c = Circuit {
            speed,
            fraction,
            ..Default::default()
        }
        .build()
        .unwrap();
        for _ in 0..2048 {
            let s = c.advance().unwrap();
            assert_eq!(s.active, 128.);
            assert_eq!(s.reading.glow.work, 0.);
        }
        assert!(c.error() < 1e-9);
    }
    let mut bad = Circuit::default();
    bad.sources.sources[0].kick = 0.1;
    assert!(bad.build().is_err());
}

#[test]
fn later_arrival_can_be_detected_first() {
    let mut c = Circuit::default().build().unwrap();
    let mut origin = [0; 2];
    let mut scan = Inspection::default();
    for _ in 0..1100 {
        c.step(
            |_| 1.,
            |i, y, x| {
                if origin[i] == 0 && x != 0. {
                    origin[i] = y.at;
                }
                scan.observe(i, y);
            },
        )
        .unwrap();
    }
    assert!(origin[0] > 0 && origin[0] + 12 * UNIT <= origin[1]);
    assert!(scan.first[1] > origin[1] && scan.first[1] < scan.first[0]);
    assert!(c.error() < 1e-9);
}

#[test]
fn stored_work_cannot_be_spent_twice_or_create_a_link() {
    let mut m = Chain::cold(specimen()).unwrap();
    assert_eq!(m.strengthen(0, 1.).unwrap(), 0.);
    assert!(m.strengthen(11, 1.).is_err());
    assert!(m.strengthen(0, -0.01).is_err());
    assert!(m.strengthen(0, f64::NAN).is_err());
    assert_eq!(m.stock().total(), 0.);
    assert!(Emitter::new(Source {
        barrier: -0.1,
        ..Default::default()
    })
    .is_err());
}
