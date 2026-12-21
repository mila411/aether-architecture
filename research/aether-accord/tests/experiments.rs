#![forbid(unsafe_code)]
use aether_accord::{
    bench::{repeat, Peer, Trial, COUNT},
    circuit::{Circuit, Wiring},
    service::Mode,
    *,
};
use aether_vigil::returning::Local;

fn history(w: Wiring) -> Circuit {
    let mut c = Circuit::new(w, 2);
    for j in 1..=144 {
        c.contact([
            if j <= 48 { H } else { DARK },
            if j <= 16 { H } else { DARK },
        ]);
    }
    c
}

#[test]
fn a_moving_match_survives_a_change_of_polarization() {
    let mut c = history(Wiring::Cross);
    assert!((c.paths[0].q - c.paths[1].q).abs() > 0.9);
    for _ in 0..256 {
        c.contact([H; 2]);
    }
    let before = c.paths;
    let mut difference = 0.;
    let mut sum = 0.;
    for _ in 0..128 {
        let r = c.contact([V.turn(1.); 2]);
        difference += r.minus.energy();
        sum += r.plus.energy();
    }
    assert!(difference < 1e-10 && sum > 60.);
    for (a, b) in c.paths.iter().zip(before) {
        assert!(a.q - b.q > 1.);
    }
}

#[test]
fn returning_equal_pressure_from_the_same_history_preserves_the_offset() {
    let mut c = history(Wiring::Cross);
    c.wiring = Wiring::Equal;
    for _ in 0..512 {
        c.contact([H; 2]);
    }
    assert!((c.paths[0].q - c.paths[1].q).abs() > 0.9);
}

#[test]
fn a_step_and_its_return_can_each_pay_the_writer() {
    let mut a = Accord::default();
    for j in 1..=144 {
        a.contact([
            if j <= 48 { H } else { DARK },
            if j <= 16 { H } else { DARK },
        ]);
    }
    let near = phase(-H, -1e-8 * std::f64::consts::TAU);
    for (k, y) in [H, near, H].into_iter().enumerate() {
        let mut spent = 0.;
        let old = a.mark.q;
        for i in 0..512 {
            let r = a.contact([H, y]);
            if i < 32 {
                spent += r.admitted.energy();
            }
            if k <= 1 && i >= 384 {
                assert_eq!(r.admitted, DARK);
            }
        }
        if k > 0 {
            assert!(spent > 1. && a.mark.q > old);
        }
    }
}

#[test]
fn long_use_requires_no_extra_source_to_trigger_the_receiver() {
    for mode in Mode::ALL {
        let mut t = Trial::new(mode, Peer::Dead, 8.);
        t.gap = 1;
        let r = repeat(t, &mut Local, 8, 1024 + COUNT);
        assert!(r.events.iter().all(|e| e.foreign == DARK));
        let extras = r
            .events
            .iter()
            .filter(|e| e.prompt == DARK && e.effect())
            .count();
        if mode == Mode::Early {
            assert!(extras > 0);
        } else {
            assert_eq!(extras, 0);
        }
    }
}
