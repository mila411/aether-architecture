#![forbid(unsafe_code)]
use aether_crease::{
    drive::{local, prepared, Route, Setup},
    instruments::audited,
    proof::{prove, Region, SCALE},
};
use aether_swell::shaft::{Motor, Route as Old};
use Route::*;

fn close(x: f64, y: f64, tol: f64) {
    assert!((x - y).abs() < tol, "{x} vs {y}")
}
fn run(name: &str) -> aether_crease::drive::Run {
    Setup::named(name).unwrap().run(128).unwrap()
}

#[test]
fn first_shaft_and_light_are_the_swell_installation() {
    let r = run("shared");
    for i in [0, 2, 4, 8, 16, 32] {
        let t = i as f64;
        let old = Motor::standard(Old::Coupled);
        close(
            old.measure(t, 2048).unwrap().first,
            r.at(t).unwrap().turns[0],
            2e-9,
        );
        close(old.at(t).unwrap().b, local(t)[0], 1e-14);
    }
    let front = r.at(4.).unwrap();
    close(front.turns[1], 0.35254431, 1e-8);
    close(front.turns[2], 0.10515825, 1e-8);
    assert_eq!(front.launch, [Some(0.); 2]);
    assert!(front.delay[0] > 4.9);
    assert!(r.crossing(0).unwrap().unwrap() < 4.);
    assert!(r.crossing(1).unwrap().is_none());
    close(r.crossing(2).unwrap().unwrap(), 13.39484, 3e-5);
}
#[test]
fn only_the_shared_moving_return_preserves_the_third_turn_in_the_controls() {
    let shared = run("shared").end();
    let bare = run("diverted").end();
    let matched = run("matched").end();
    close(shared.turns[0], bare.turns[0], 1e-12);
    close(shared.heat, matched.heat, 1e-10);
    close(shared.turns[1], 0.94697127, 1e-8);
    close(shared.turns[2], 1.05161589, 1e-8);
    assert!(bare.turns[1] > 1. && bare.turns[2] > 1.);
    for name in ["twins", "pinned", "matched", "elastic", "direct", "meter"] {
        let y = run(name).end();
        close(y.turns[0], shared.turns[0], 1e-12);
        assert!(
            y.turns[1] + y.remaining() < 1. && y.turns[2] + y.remaining() < 1.,
            "{name}"
        )
    }
}
#[test]
fn switching_the_stores_exchanges_the_whole_trajectory() {
    let a = run("shared");
    let b = run("swap");
    for i in 0..=1024 {
        let t = i as f64 / 16.;
        let p = a.at(t).unwrap();
        let q = b.at(t).unwrap();
        assert_eq!(p.delay, q.delay);
        assert_eq!(p.turns, [q.turns[0], q.turns[2], q.turns[1]]);
    }
    for name in ["pinned", "direct", "diverted", "locked"] {
        let [_, x, y] = run(name).end().turns;
        close(x, y, 4e-10)
    }
}
#[test]
fn physical_accounts_close_at_simultaneous_lab_times() {
    for name in [
        "shared", "twins", "pinned", "matched", "diverted", "locked", "elastic", "massive", "soft",
        "stiff", "swap",
    ] {
        let r = run(name);
        let mut prev = [0.; 3];
        for i in 0..=1024 {
            let s = r.at(64. * i as f64 / 1024.).unwrap();
            assert!(
                [s.heat, s.stores, s.inbound, s.outbound, s.escaped, s.spring, s.kinetic]
                    .iter()
                    .all(|v| *v >= -1e-10)
            );
            for (a, b) in s.turns.into_iter().zip(prev) {
                assert!(a + 1e-9 >= b, "{name} {a} < {b}")
            }
            prev = s.turns;
            close(s.total(), prepared(), 3e-9);
        }
        let x = r.end();
        assert!(x.remaining() < 1e-7);
        if matches!(name, "shared" | "soft" | "stiff") {
            let g = Setup::named(name).unwrap().drag;
            close(
                g * (x.delay[0] - 4.) / 2.,
                2. * (1.5 - x.turns[0]) - x.heat,
                1e-9,
            );
        }
    }
}
#[test]
fn unannounced_front_inversion_and_meter_cost() {
    let r = run("shared");
    assert_eq!(r.at(3.99).unwrap().launch, [None, None]);
    for i in 0..=300 {
        let u = i as f64 / 16.;
        let s = r.wall_record(u, 0.5).unwrap();
        let both = r.wall_record(u, 1.).unwrap();
        assert!(s.arrival > s.contact && s.contact > u);
        assert_eq!(s.recovered * 2., both.recovered);
        assert_eq!(s.witness * 2., both.witness);
        close(r.at(s.arrival).unwrap().launch[0].unwrap(), u, 5e-12);
        close((s.arrival + u) / 2., s.contact, 5e-12);
        close(r.at(s.contact).unwrap().heat, both.recovered, 1e-10);
        assert!(s.input + 1e-14 >= s.power)
    }
}
#[test]
fn a_longer_final_path_does_not_guarantee_later_success() {
    let a = Setup {
        mass: 0.25,
        ..Setup::default()
    }
    .run(256)
    .unwrap()
    .end();
    let b = Setup {
        mass: 0.5,
        ..Setup::default()
    }
    .run(256)
    .unwrap()
    .end();
    assert!(a.delay[0] < b.delay[0] && a.turns[2] > 1. && b.turns[2] + b.remaining() < 1.);
    let r = run("elastic");
    assert!(r.at(8.).unwrap().delay[0] > 5. && r.end().delay[0] < 4.001);
    let v = r.wall_record(12., 0.).unwrap();
    assert!(v.speed < 0. && v.power > v.input);
}
#[test]
fn refinement_and_high_load_controls() {
    for name in ["shared", "matched", "twins", "massive", "elastic"] {
        let a = Setup::named(name).unwrap().run(32).unwrap().end();
        let b = Setup::named(name).unwrap().run(512).unwrap().end();
        for i in 0..3 {
            close(a.turns[i], b.turns[i], 2e-7)
        }
    }
    assert!(run("soft").end().turns.iter().all(|&x| x > 1.));
    let [_, b, c] = run("stiff").end().turns;
    assert!(b < 1. && c < 1.);
}
#[test]
fn invalid_routes_or_laboratory_requests_fail_closed() {
    let s = Setup::default();
    for z in [
        Setup { delay: 0., ..s },
        Setup { mass: -1., ..s },
        Setup {
            drag: f64::NAN,
            ..s
        },
        Setup {
            storage: [1., 1.1],
            ..s
        },
        Setup {
            mass: 0.25,
            spring: 0.1,
            ..s
        },
        Setup {
            route: Matched,
            spring: 0.1,
            ..s
        },
    ] {
        assert!(z.run(64).is_err())
    }
    let y = run("twins");
    assert!(y.wall_record(4., 0.5).is_err());
    assert!(y.at(65.).is_err());
    assert!(y.crossing(3).is_err());
}
#[test]
fn integer_bounds_support_the_work_stream_and_enclose_each_nominal_result() {
    for area in [Region::Box, Region::Meter, Region::Nominal] {
        for route in [Shared, Twins, Pinned, Matched] {
            let c = prove(area, route, 128).unwrap();
            let d = Setup {
                drag: if area == Region::Meter { 0.3 } else { 0.15 },
                ..Setup::on(route)
            }
            .run(64)
            .unwrap()
            .end();
            for (bound, y) in c.travel.into_iter().zip(d.turns) {
                let z = y * SCALE as f64;
                assert!(z > bound.low as f64 && z < bound.high as f64)
            }
            assert!(c.a_at_four.low > SCALE);
            assert!(c.travel[1].high < SCALE && c.no_return.low > SCALE);
            let winner = route == Shared && area != Region::Meter;
            assert!(if winner {
                c.travel[2].low > SCALE
            } else {
                c.travel[2].high < SCALE
            });
        }
    }
    assert_eq!(audited(Shared, Region::Box), Ok([1, 0, 1]));
    assert_eq!(audited(Diverted, Region::Box), Ok([1, 1, 1]));
    assert_eq!(audited(Locked, Region::Box), Ok([0, 1, 1]));
    assert!(prove(Region::Box, Locked, 128).is_err());
    assert!(prove(Region::Box, Shared, 8).is_err())
}

#[test]
fn a_common_delay_never_reproduces_the_two_downstream_marks_with_the_same_loss() {
    let stationary = aether_crease::proof::stationary();
    let (short_c, long_b) = stationary.exclusion();
    assert!(short_c.high < 987 * SCALE / 1000);
    assert!(long_b.low > 101 * SCALE / 100);
    let b4 = stationary.at_quarters(16).unwrap()[0];
    let c7 = stationary.at_quarters(28).unwrap()[1];
    assert!(b4.high < SCALE && c7.low > SCALE);
    assert!(stationary.at_quarters(97).is_err());
    let loss = run("shared").end().heat;
    for k in [1, 4, 16, 21, 22, 23, 28, 64, 96] {
        let delay = k as f64 / 4.;
        let [b, c] = stationary.at_quarters(k).unwrap();
        let y = Setup {
            delay,
            ..Setup::on(Matched)
        }
        .run(64)
        .unwrap()
        .end();
        close(y.heat, loss, 1e-8);
        for (a, bound) in [(y.turns[1], b), (y.turns[2], c)] {
            let scaled = a * SCALE as f64;
            assert!((bound.low as f64) < scaled && scaled < bound.high as f64);
        }
        if k <= 22 {
            assert!(c.high < SCALE)
        }
        if k >= 22 {
            assert!(b.low > SCALE)
        }
    }
}

#[test]
fn the_delay_enclosure_includes_all_material_corners() {
    let fixed = aether_crease::proof::stationary();
    for j in 0_u32..16 {
        let side = |bit: u32| if j & (1u32 << bit) == 0 { -1. } else { 1. };
        for k in [1, 16, 22, 28, 63] {
            let s = Setup {
                delay: k as f64 / 4.,
                share: 0.41 + 0.001 * side(0),
                storage: [0., 0.75 + 0.001 * side(1)],
                drag: 0.15 + 0.0005 * side(2),
                overlap: 0.9 + 0.001 * side(3),
                ..Setup::on(Matched)
            };
            let y = s.run(32).unwrap().end();
            let limits = fixed.at_quarters(k).unwrap();
            for (limit, u) in limits.iter().zip(&y.turns[1..]) {
                let v = u * SCALE as f64;
                assert!((limit.low as f64..=limit.high as f64).contains(&v));
            }
        }
    }
}

#[test]
fn identical_fractional_totals_can_hide_a_reversal_in_the_order_of_passage() {
    let r = aether_crease::proof::race().unwrap();
    assert_eq!(r.order(false), Ok(["B", "C"]));
    assert_eq!(r.order(true), Ok(["C", "B"]));
    let moving = run("shared");
    let b = Setup {
        delay: 3.266904386,
        ..Setup::on(Matched)
    }
    .run(128)
    .unwrap();
    let c = Setup {
        delay: 7.229725275,
        ..Setup::on(Matched)
    }
    .run(128)
    .unwrap();
    close(b.end().turns[1], moving.end().turns[1], 1e-9);
    close(c.end().turns[2], moving.end().turns[2], 1e-9);
    close(b.end().heat, moving.end().heat, 1e-10);
    close(c.end().heat, moving.end().heat, 1e-10);
    assert!(moving.passage(1, 0.9).unwrap().unwrap() < moving.passage(2, 0.9).unwrap().unwrap());
    assert!(b.passage(1, 0.9).unwrap().unwrap() > c.passage(2, 0.9).unwrap().unwrap());
    for i in 1..=2 {
        assert_eq!(moving.passage(i, 1.).unwrap(), moving.crossing(i).unwrap());
    }
    for mark in [f64::NAN, -1., 0., f64::INFINITY] {
        assert!(b.passage(1, mark).is_err())
    }
}
