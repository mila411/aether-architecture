#![forbid(unsafe_code)]
use aether_ember::{
    transport::{Guide, Network, Pace},
    Emitter, Source,
};
fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 1e-12 * (1. + a.abs() + b.abs()),
        "{a} vs {b}"
    );
}

#[test]
fn stored_work_cannot_choose_a_phase_from_absolute_rest() {
    let mut m = Emitter::new(Source {
        kick: 0.,
        ..Source::default()
    })
    .unwrap();
    for _ in 0..1000 {
        assert_eq!(m.step(0.).unwrap(), Default::default());
    }
    assert_eq!(m.fuel(), Source::default().fuel);
    let mut a = Emitter::new(Source::default()).unwrap();
    let mut b = Emitter::new(Source {
        kick: -Source::default().kick,
        ..Source::default()
    })
    .unwrap();
    for _ in 0..3000 {
        let (l, r) = (a.step(0.).unwrap(), b.step(0.).unwrap());
        assert_eq!(l.free, -r.free);
        assert_eq!(l.exchange, -r.exchange);
        assert_eq!(l.work, r.work);
        assert_eq!(a.stored(), b.stored());
    }
}

#[test]
fn a_finite_source_reaches_zero_without_borrowing_the_last_step() {
    let mut s = Emitter::new(Source {
        fuel: 0.1,
        ..Source::default()
    })
    .unwrap();
    let start = s.stored();
    let mut balance = 0.;
    let mut used = 0.;
    for k in 0..3000 {
        let x = if k == 35 { 0.17 } else { 0. };
        let y = s.step(x).unwrap();
        balance += y.free * y.free + y.exchange * y.exchange + y.cooled - x * x;
        used += y.work;
        close(s.stored() + balance, start);
        assert!(s.fuel() >= 0.);
    }
    close(used, 0.1);
    assert_eq!(s.fuel(), 0.);
}

#[test]
fn projecting_a_pulse_neither_repeats_nor_truncates_its_energy() {
    let mut g = Guide::default();
    g.launch(2, 6, 1.).unwrap();
    g.launch(6, 10, -1.).unwrap();
    assert!(g.launch(9, 12, 0.).is_err());
    let a = g.take(0, 4).unwrap();
    close(a.light, 0.5);
    close(a.escaped, 0.25);
    close(g.stored(), 1.5);
    let b = g.take(4, 8).unwrap();
    close(b.light, 0.);
    close(b.escaped, 1.);
    close(g.stored(), 0.5);
    assert!(g.take(7, 9).is_err());
    let c = g.take(10, 12).unwrap();
    close(c.escaped, 0.5);
    close(g.stored(), 0.);
    assert!(g.launch(11, 12, 0.).is_err());
}

#[test]
fn tie_order_and_clock_units_do_not_supply_an_optical_reference() {
    fn trace(scale: u64, rev: bool) -> [Vec<f64>; 2] {
        let mut net = Network::new(
            [
                Pace::fixed(8 * scale, 0),
                Pace::fixed(10 * scale, 2 * scale),
            ],
            7 * scale,
            rev,
        )
        .unwrap();
        let mut out = [vec![], vec![]];
        while net.next_end() <= 8000 * scale {
            net.contact::<&'static str>(|c| {
                out[c.site].push(c.receipt.light);
                Ok(if c.end == 8 * scale {
                    1.
                } else {
                    c.receipt.light
                })
            })
            .unwrap();
        }
        out
    }
    let base = trace(1, false);
    assert_eq!(base, trace(1, true));
    assert_eq!(base, trace(4, true));
    assert!(base[1][0] == 0. && base[1][1] > 0.);
}

#[test]
fn malformed_inputs_are_rejected_before_emission() {
    for s in [
        Source {
            gain: -0.1,
            ..Default::default()
        },
        Source {
            kick: f64::NAN,
            ..Default::default()
        },
        Source {
            fuel: f64::INFINITY,
            ..Default::default()
        },
    ] {
        assert!(Emitter::new(s).is_err());
    }
    let mut m = Emitter::new(Source::default()).unwrap();
    let before = m.stored();
    assert!(m.step(f64::NAN).is_err());
    assert_eq!(m.stored(), before);
    assert!(Pace::fixed(0, 0).clock().is_err());
    assert!(Network::new([Pace::fixed(10, 0); 2], 0, false).is_err());
}
