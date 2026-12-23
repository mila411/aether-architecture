use aether_knock::{
    medium::Light,
    record::Sample,
    search::{History, Kind},
};
use std::f64::consts::TAU;

fn histories() -> [History; 2] {
    [(7.15625, 11), (7.75, 15)].map(|(amplitude, age)| History {
        site: 1,
        exposure: 1. / 128.,
        amplitude,
        age,
    })
}
#[test]
fn admission_uses_the_unasked_counterfactual_but_the_wire_does_not() {
    for sub in [1, 2, 4, 8, 16, 32] {
        let [a, b] = histories().map(|h| {
            let mut f = h.fork_at(sub).unwrap();
            f.invert();
            f
        });
        assert_eq!(a.classify(16), Kind::Active);
        assert_eq!(b.classify(16), Kind::Remnant);
        assert_eq!(a.got.code(16), b.got.code(16));
        assert_ne!(a.got.code(16), a.dark.code(16));
        assert_eq!(b.got.code(16), b.dark.code(16));
        assert_ne!(a.got.code(4096), b.got.code(4096));
        assert!(a.flying > 0. && b.flying > 0.);
    }
}
fn record(h: History, sub: u32, dose: f64) -> (Vec<[i32; 4]>, Option<(usize, i32)>) {
    let (mut line, _) = h.stage_at(sub);
    let mut tape = Vec::new();
    let mut turn = None;
    let mut base = line.motion()[0].q;
    let mut cost = line.energy();
    for t in 0..65 {
        let sent = Light::new(
            match t {
                0 => -0.5,
                1 => dose,
                _ => 0.,
            },
            0.,
        );
        let got = line.step(sent);
        cost += sent.energy() - got.energy();
        assert!((cost - line.energy()).abs() < 1e-10);
        let motion = line.motion()[0];
        let delta = motion.q - base;
        if t == 0 || line.law().energy(motion) <= 1. {
            base = motion.q;
        } else if delta.abs() >= TAU {
            turn.get_or_insert((t, delta.signum() as i32));
        }
        tape.push(Sample { sent, got }.read(16).unwrap().0);
    }
    (tape, turn)
}
#[test]
fn an_extra_question_delays_separation_and_reverses_the_future_turn() {
    let [[(aw, ta), (bw, tb)], [(ax, ua), (bx, ub)]] =
        [0., -8.].map(|x| histories().map(|h| record(h, 4, x)));
    assert_eq!(aw[0], [-8, 0, -1, 0]);
    assert_eq!(aw[..2], bw[..2]);
    assert_ne!(aw[2], bw[2]);
    assert_eq!(ax[..4], bx[..4]);
    assert_eq!(
        ax[..4],
        [[-8, 0, -1, 0], [-128, 0, 0, 0], [0, 0, 1, 0], [0, 0, 1, 0]]
    );
    assert_ne!(ax[4], bx[4]);
    assert_eq!(
        [ta, tb, ua, ub],
        [Some((11, 1)), None, None, Some((14, -1))]
    );
}
#[test]
fn persistence_of_equal_codes_is_insufficient_to_predict_the_exchange() {
    for sub in [1, 2, 4, 8, 16, 32] {
        for x in [-7.2, -7.92, -8., -8.08, -8.8, 8.] {
            let [(a, t), (b, u)] = histories().map(|h| record(h, sub, x));
            let swap = t.is_none() && u.is_some();
            assert_eq!(swap, (-8.08..=-7.92).contains(&x));
            if swap || x == -7.2 {
                assert_eq!(a[..4], b[..4]);
            }
        }
    }
}
