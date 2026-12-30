#![forbid(unsafe_code)]
use aether_lamella::{
    bench::Trial,
    world::{Setup, World},
    Joint, Launch, Pickup, State, Surface, MARK,
};
use aether_trestle::bench::preset;

fn joint(s: Surface) -> Joint {
    Joint::new(
        preset("level", 4, 0.).unwrap().layout.mounts[2],
        s,
        4,
        0.,
        0.,
    )
    .unwrap()
}
#[test]
fn splitting_an_unloaded_detector_preserves_translation() {
    let j = joint(Surface::default());
    let m = j.material();
    assert_eq!(m.mass[1] + m.mass[2], 6. / 256.);
    assert_eq!(m.mass.iter().sum::<f64>(), 3. / 32.);
    let mut state = State {
        v: [-0.0001; 4],
        ..State::default()
    };
    let a = state;
    let pay = j.advance(&mut state, 0., 0.).unwrap();
    assert_eq!(state, a);
    assert_eq!(pay.losses(), 0.);
}
#[test]
fn the_face_takes_force_without_permanent_travel() {
    let mut state = State::default();
    state.v[2] = MARK;
    let j = joint(Surface::default());
    let pay = j.advance(&mut state, 0., 0.).unwrap();
    assert_eq!(pay.slip[1], 0.);
    assert!(pay.force[1] > 0.);
    assert!(state.elastic[1] > 0. && state.set() == 0.);
    assert!((64. * state.elastic[1] - pay.force[1]).abs() < 1e-20);
}
#[test]
fn impact_and_plastic_work_reverse_together() {
    for pickup in [Pickup::Bond, Pickup::Face] {
        let j = joint(Surface {
            hand_compliance: 1. / 512.,
            pickup,
            ..Surface::default()
        });
        let mut x = State {
            v: [0., 0., 0.001, 0.],
            ..State::default()
        };
        let mut y = State {
            v: x.v.map(|v| -v),
            ..x
        };
        let m = j.material();
        let e = m.energy(x);
        let p = m.momentum(x);
        let mut total = 0.;
        let mut plastic = 0.;
        for _ in 0..512 {
            let a = j.advance(&mut x, 0., 0.).unwrap();
            let b = j.advance(&mut y, 0., 0.).unwrap();
            total += a.losses();
            plastic += a.heat[1];
            assert_eq!(x.v, y.v.map(|v| -v));
            assert_eq!(a.slip, b.slip.map(|s| -s));
            assert!(a.force[1] * a.slip[1] >= 0.);
            assert!(x.elastic[1].abs() * m.surface.shear <= m.limit[1] + 1e-18);
        }
        assert!(plastic > 0.);
        assert!((m.momentum(x) - p).abs() < 2e-17);
        assert!((m.energy(x) + total - e).abs() < 1e-20);
    }
}
#[test]
fn signals_have_to_go_both_ways() {
    let p = Trial::default()
        .compare(Launch::prepare().unwrap(), |_, _| {})
        .unwrap();
    let a = &p.free.observed;
    assert_eq!(
        (a.wave, a.out, a.front, p.reaction),
        (6817, 6817, 6833, 6849)
    );
    assert_eq!(p.changed, p.reaction);
    assert_eq!((a.receipt, a.first_yield), (6863, 6897));
    assert!(a.preslip() && !a.untouched());
    assert_eq!(p.locked.ledger.paid, 0.);
    assert!(p.free.ledger.paid > 0.);
    assert!(p.free.ledger.line_error.abs() < 1e-24);
    assert!(!p.prevented());
}
#[test]
fn reject_incompatible_layers_and_meshes() {
    let mut setup = Setup::default();
    let attempt = |s| World::new(s, 4, [0.; 3]);
    assert!(World::new(setup, 3, [0.; 3]).is_err());
    setup.surface.share = 1.;
    assert!(attempt(setup).is_err());
    setup.surface = Surface::default();
    setup.bridge.length[1] = 0;
    assert!(attempt(setup).is_err());
    assert!(attempt(Setup::default().compliant(f64::NAN)).is_err());
}
