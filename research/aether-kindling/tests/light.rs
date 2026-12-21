use aether_kindling::{optics::*, *};

#[test]
fn router_conserves_power_and_does_not_replay_or_flush_old_light() {
    let pulse = std::array::from_fn(|k| std::array::from_fn(|j| ((j * 3 + k) as f64 - 7.) * 0.125));
    for r in [Route::Forward, Route::Back, Route::Comb, Route::Diffuse] {
        let mut g = Guides::new(r, 3, NIGHT);
        g.advance(&pulse);
        assert!((g.contents() - sum(&pulse) * (1. - TAP)).abs() < 1e-12);
        for _ in 0..2 {
            assert_eq!(g.incident(), NIGHT);
            g.advance(&NIGHT);
        }
        assert_eq!(g.incident(), r.split(&pulse));
        g.advance(&NIGHT);
        assert_eq!(g.contents(), 0.);
    }
}

#[test]
fn timing_excludes_singletons_and_counts_returns() {
    let x = episodes(&[0., 1., 0., 1., 1., 1., 0., 1., 1., 0., 1.], 1, 1.);
    assert_eq!((x.first, x.last, x.runs, x.lit), (4, 9, 2, 5));
    assert!(x.censored());
    assert!(!episodes(&[0., 0., 1., 0.], 1, 1.).after(&x));
}

#[test]
fn each_position_can_be_first_and_a_clockwise_path_is_a_choice() {
    let mut f = World::new(relay(), Route::Forward, FLIGHT, flash());
    let mut pulse = flash();
    pulse.rotate_right(1);
    let mut shifted = World::new(relay(), Route::Forward, FLIGHT, pulse);
    let mut back = World::new(relay(), Route::Back, FLIGHT, flash());
    for _ in 0..1024 {
        let r = f.step();
        let s = shifted.step();
        let b = back.step();
        for j in 0..LINES {
            assert_eq!(r.output[j].field, s.output[(j + 1) % 3].field);
            assert_eq!(r.output[j].field, b.output[(LINES - j) % LINES].field);
        }
    }
}

#[test]
fn optical_end_can_precede_an_earned_successor() {
    let mut a = World::new(relay(), Route::Forward, FLIGHT, flash());
    let mut bound = a.available();
    let mut records = [[0.; 128]; 3];
    let mut fork = None;
    for t in 0..4096 {
        let r = a.step();
        for (i, p) in records.iter_mut().enumerate() {
            p[t / 32] += TAP * energy(&r.output[i].field);
        }
        if t == 415 {
            fork = Some(a.sheets[1].clone());
        }
        assert!(a.error() < 1e-11);
        let now = a.available() + a.exports;
        assert!(now <= bound + 1e-12);
        bound = now;
    }
    let e = records.map(|p| episodes(&p, 1, FLOOR));
    assert_eq!(e.map(|x| (x.first, x.last)), [(6, 13), (14, 18), (22, 23)]);
    let mut b = fork.unwrap();
    let motion = b.motion();
    let sent: f64 = (0..512).map(|_| energy(&b.step(&DARK).field)).sum();
    assert!(sent > 100. * motion);
}

#[test]
fn balanced_heat_cannot_give_the_third_line_work() {
    for (route, first, second, expect) in [
        (Route::Comb, true, true, false),
        (Route::Comb, false, true, true),
        (Route::Comb, false, false, false),
        (Route::Diffuse, false, true, false),
    ] {
        let mut w = World::new(relay(), route, FLIGHT, twins());
        let mut light = [0.; 64];
        for t in 0..2048 {
            let c = w.expose([t < 256 || first, t < 256 || second, true]);
            light[t / 32] += energy(&c.output[2].field) * TAP;
            if !expect {
                assert_eq!(c.output[2].charged, DARK);
            }
        }
        assert_eq!(episodes(&light, 1, FLOOR).runs > 0, expect);
        assert!(w.error() < 1e-11);
    }
}
