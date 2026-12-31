#![forbid(unsafe_code)]
use aether_kiln::{
    lab::{directions, pads, WORK},
    Kiln, Loss, Response, Transport, A, B, C, RESPONSES,
};

fn empty() -> Kiln {
    Kiln::new(2, [0, 0], Response::Mild.press(), Transport::default()).unwrap()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-11 * (1. + a.abs()), "{a:e} vs {b:e}");
}

#[test]
fn inherited_chamber_is_the_disconnected_export_limit() {
    let p = Response::Strong.press();
    let mut k = Kiln::new(2, [-1, 1], p, Transport::pinned()).unwrap();
    let (original, _) = p.write(2, "lag", [-1, 1], 8).unwrap();
    let r = k.wait(8).unwrap();
    assert_eq!(k.chamber().heads(), original.heads());
    assert_eq!(k.chamber().sections(), original.sections());
    assert_eq!(r.end.bias, 0.);
    assert!(r.ledger.exported() > 0.);
    assert_eq!(r.ledger.bath.to_skin, [[0.; 2]; 2]);
}
#[test]
fn temperature_boundaries_reject_bad_data_before_writing() {
    let mut k = empty();
    let mut f = directions(&k);
    let mut h = pads(k.chamber());
    f[1][2][0] = -0.0001;
    h[A][0] = 1.;
    assert!(k.prepare_heat(h, f).is_err());
    assert!(k.same_state(&empty()));
    let mut chamber = k.chamber().clone();
    let good = vec![0.2; chamber.sections()[0].len()];
    assert!(chamber.set_thermal_energy(h, [&good, &good[1..]]).is_err());
    let mut bad = good.clone();
    bad[5] = f64::NAN;
    assert!(chamber.set_thermal_energy(h, [&good, &bad]).is_err());
    h[C][1] = f64::INFINITY;
    assert!(chamber.set_thermal_energy(h, [&good, &good]).is_err());
    assert_eq!(chamber.heads(), k.chamber().heads());
    assert_eq!(chamber.sections(), k.chamber().sections());
    for t in [
        Transport {
            stream: 1.01,
            ..Default::default()
        },
        Transport {
            scatter: f64::NAN,
            ..Default::default()
        },
        Transport {
            vent: -1.,
            ..Default::default()
        },
    ] {
        assert!(Kiln::new(2, [0, 0], Response::Mild.press(), t).is_err());
    }
    assert!(k.push(-1., 1).is_err() && k.push(WORK, 0).is_err());
    assert!(k.level(f64::NAN, 0.).is_err());
    assert!(k.same_state(&empty()));
}

#[test]
fn no_heat_can_skip_a_section_or_use_the_centre_twice() {
    let mut k = empty();
    let mut h = pads(k.chamber());
    h[A][0] = 8.;
    k.prepare_heat(h, directions(&k)).unwrap();
    let n = k.currents()[0].len();
    for i in 1..=2 * n + 2 {
        k.step().unwrap();
        let x = k.chamber().heads();
        assert_eq!(x[B].skin > 0., i > n);
        assert_eq!(k.chamber().sections()[1][n - 1].heat > 0., i > n + 1);
        assert_eq!(x[C].skin > 0., i > 2 * n + 1);
        for (arm, j) in k.chamber().sections().into_iter().zip(k.currents()) {
            assert!(arm
                .iter()
                .zip(j)
                .all(|(x, j)| x.heat >= j.abs() && x.heat + j.abs() <= 1.));
        }
    }
    let s = k.snapshot();
    close(s.heat(), 8.);
    assert_eq!(s.motion, 0.);
}
#[test]
fn both_roads_see_the_same_skin_and_each_balance_closes() {
    let mut k = empty();
    let mut h = pads(k.chamber());
    h[B] = [8., 64.];
    k.prepare_heat(h, directions(&k)).unwrap();
    let r = k.step().unwrap();
    assert_eq!(r.heat.to_skin, [[0., -k.h() * 0.5]; 2]);
    close(k.chamber().heads()[B].skin, 8. - k.h());
    let s = k.wait(5).unwrap();
    assert_eq!(s.end.path[0], s.end.path[1]);
    close(s.end.total(), 72.);
    assert!(s.end.rms < s.start.rms);
    assert_eq!(s.end.motion, 0.);
}
#[test]
fn uniform_rest_is_a_fixed_point_and_equal_temperature_need_not_be() {
    let mut k = empty();
    k.level(20., 0.).unwrap();
    let same = k.clone();
    k.wait(2).unwrap();
    assert!(k.same_state(&same));
    let mut f = directions(&k);
    f[0][40] = [0.125, 0.];
    k.prepare_heat(pads(k.chamber()), f).unwrap();
    assert!(k.level(1., 1.).is_err());
    k.level(20., 1.).unwrap();
    assert_eq!(k.snapshot().span, 0.);
    assert_eq!(k.snapshot().bias, 0.0625);
    k.step().unwrap();
    let arm = k.chamber().sections()[0];
    let shift = 0.5 * 0.5 * 0.0625 / (1. + k.h());
    close(arm[41].heat, 20. / 222. + shift);
    close(arm[39].heat, 20. / 222. - shift);
    close(k.snapshot().total(), 20.);
}
#[test]
fn interior_packet_follows_the_two_direction_random_walk() {
    let mut k = empty();
    let mut f = directions(&k);
    let mid = f[0].len() / 2;
    f[0][mid] = [1., 1.];
    k.prepare_heat(pads(k.chamber()), f).unwrap();
    let (mut var, mut corr) = (0., 0.);
    let h = k.h();
    for _ in 1..mid {
        k.step().unwrap();
        corr /= 1. + h;
        var += 0.5 + 2. * 0.5 * corr;
        corr += 0.5;
        let a = k.chamber().sections()[0];
        let second = a
            .iter()
            .enumerate()
            .map(|(i, x)| x.heat * (i as f64 - mid as f64).powi(2))
            .sum::<f64>();
        close(second, var);
        close(a.iter().map(|x| x.heat).sum(), 1.);
    }
}

#[test]
fn closed_and_vented_receipts_pay_for_each_loss_only_once() {
    for loss in [Loss::Return, Loss::Export] {
        for vent in [0., 0.5] {
            let t = Transport {
                vent,
                loss,
                ..Default::default()
            };
            let mut k = Kiln::new(2, [-1, 1], Response::Strong.press(), t).unwrap();
            let r = k.wait(10).unwrap();
            assert!(r.ledger.generated() > 0. && r.ledger.path[0] > 0.);
            assert_eq!(r.ledger.bath.vented[B] > 0., vent > 0.);
            assert_eq!(r.ledger.bath.returned[B] > 0., loss == Loss::Return);
            close(r.end.total() + r.ledger.exported(), 20.);
            let p = k.rest().unwrap();
            close(p.exported, r.end.motion);
            close(k.snapshot().heat(), r.end.heat());
        }
    }
}
#[test]
fn exchanging_the_ends_and_reversing_the_probe_mirrors_the_heat() {
    let mut k = Kiln::new(2, [-1, 1], Response::Strong.press(), Transport::default()).unwrap();
    let mut twin = Kiln::new(2, [1, -1], Response::Strong.press(), Transport::default()).unwrap();
    k.wait(5).unwrap();
    twin.wait(5).unwrap();
    assert_ne!(k.chamber().heads()[B].v, 0.);
    close(k.push(WORK, 1).unwrap().impulse, WORK);
    close(twin.push(WORK, -1).unwrap().impulse, WORK);
    let r = k.wait(5).unwrap();
    let s = twin.wait(5).unwrap();
    // Compliance is signed. This is reflection about B. Simply
    // negating a wave in a fixed arm need not preserve its heating.
    assert_ne!(r.end.path[0], r.end.path[1]);
    assert_eq!(r.end.path, [s.end.path[1], s.end.path[0]]);
    assert_eq!(r.end.skin, [s.end.skin[C], s.end.skin[B], s.end.skin[A]]);
    assert_eq!(k.currents(), [twin.currents()[1], twin.currents()[0]]);
    assert_eq!(k.chamber().heads()[B].y, -twin.chamber().heads()[B].y);
}

#[test]
fn an_equalised_pair_cannot_be_revived_by_a_common_input() {
    for response in RESPONSES {
        let [mut a, mut b] = [[-1, -1], [-1, 1]].map(|p| {
            let mut k = Kiln::new(2, p, response.press(), Transport::default()).unwrap();
            k.wait(7).unwrap();
            k.rest().unwrap();
            k.level(20., 0.).unwrap();
            k
        });
        assert!(a.same_state(&b));
        for sign in [1, -1] {
            a.push(WORK, sign).unwrap();
            b.push(WORK, sign).unwrap();
            for _ in 0..256 {
                a.step().unwrap();
                b.step().unwrap();
                assert!(a.same_state(&b));
            }
            assert!(a.snapshot().span > 0.1);
        }
    }
}

#[test]
fn velocity_blind_inputs_do_not_sneak_in_matched_work() {
    let mut w = empty();
    let snapshot = w.clone();
    assert!(w.kick(f64::INFINITY).is_err());
    assert!(w.impact(f64::NAN).is_err());
    assert!(w.same_state(&snapshot));
    let start = w.kick(-2.).unwrap();
    close(start.impulse, 16.);
    let mut push = w.clone();
    let p = push.kick(1.).unwrap();
    close(p.impulse, -12.);
    close(p.after, 4.);
    let r = w.impact(1.).unwrap();
    close(r.impulse, 4.);
    close(r.exported, 16.);
    close(r.after, 4.);
    close(w.chamber().heads()[B].v, 1.);
    close(push.chamber().heads()[B].v, -1.);
    assert!(!push.same_state(&w));
}
#[test]
fn relation_requires_the_primer_but_does_not_require_velocity_feedback() {
    use aether_kiln::reader::{DOSE, READER};
    let u = (DOSE / 4.).sqrt();
    for c in [-1, 1] {
        let mut source = Kiln::new(2, [-1, c], READER, Transport::default()).unwrap();
        source.wait(64).unwrap();
        for mode in 0..3 {
            let prompt = |k: &mut Kiln| match mode {
                0 => k.push(DOSE, 1),
                1 => k.kick(u),
                _ => k.impact(u),
            };
            let mut fresh = source.clone();
            let mut twice = source.clone();
            fresh.wait(64).unwrap();
            prompt(&mut fresh).unwrap();
            assert!(!fresh.wait(8).unwrap().slid());
            prompt(&mut twice).unwrap();
            let first = twice.wait(64).unwrap();
            assert!(!first.slid() && first.end.radius < 1.);
            prompt(&mut twice).unwrap();
            let repeat = twice.wait(8).unwrap();
            assert_eq!(repeat.slid(), c == 1);
        }
    }
}
