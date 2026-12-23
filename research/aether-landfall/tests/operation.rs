#![forbid(unsafe_code)]
use aether_landfall::{
    energy,
    optics::{self, cloud, START},
    peak_bound, Draw, Pool, NORMAL,
};

#[test]
fn isolated_pasts_can_join_the_same_future() {
    let old = NORMAL.meet(START);
    let dispersed = optics::spread(NORMAL, old.light()[0]);
    assert_eq!(old.bodies(), 1);
    assert_eq!(dispersed, optics::unconnected());
    for x in [-1., 1., 1., 1.] {
        assert_eq!(NORMAL.meet(optics::split(x)).acts(), 0);
    }
}

#[test]
fn exchanging_all_signs_exchanges_work() {
    for n in 4..=7 {
        for sign in [-1., 1.] {
            let (paid, mut old) = cloud(sign, 0.4, 0.001);
            for _ in 4..n {
                old.admit(0.4 * sign);
            }
            assert_eq!(paid.strokes(), [sign as i8, 0, 0, 0]);
            assert!(old.energy() + 1. < 2. * NORMAL.price());
            let mut draw = Draw::new(23);
            for _ in 0..17 {
                let mut aligned = old.clone();
                aligned.admit(sign);
                assert!(peak_bound(aligned.light()) < NORMAL.threshold());
                let v = old.light();
                for i in 0..n {
                    for j in i + 1..n {
                        for k in j + 1..n {
                            let x = [-sign, v[i], v[j], v[k]];
                            let act = NORMAL.meet(x);
                            assert_eq!(act.strokes(), [sign as i8, 0, 0, 0]);
                            assert!(old.energy() + 1. - act.work() < NORMAL.price());
                        }
                    }
                }
                assert_eq!(old.stir(NORMAL, &mut draw).acts(), 0);
            }
        }
    }
}

#[test]
fn a_single_empty_channel_has_no_energy_and_changes_the_answer() {
    let (_, mut a) = cloud(1., 0.4, 0.);
    a.admit(1.);
    let mut b = a.clone();
    b.admit(0.);
    assert_eq!(energy(a.light()), energy(b.light()));
    assert_eq!(
        a.collide(NORMAL, [1, 2, 3, 4]),
        b.collide(NORMAL, [2, 3, 4, 5])
    );
    assert_eq!(a.collide(NORMAL, [0, 2, 3, 4]).acts(), 0);
    assert_eq!(b.collide(NORMAL, [0, 3, 4, 5]).acts(), 1);
}

#[test]
fn a_second_old_preparation_can_pay_twice() {
    let (event, _) = cloud(1., 0.4, 0.);
    let mut pool = Pool::new(event.light().repeat(2));
    pool.admit(-1.);
    let acts = [
        [0, 1, 2, 3],
        [0, 1, 2, 3],
        [0, 1, 2, 4],
        [1, 4, 5, 6],
        [0, 6, 7, 8],
    ]
    .map(|pick| pool.collide(NORMAL, pick).acts());
    assert_eq!(acts, [1, 0, 0, 0, 1]);
    assert!(pool.energy() < NORMAL.price());
}

#[test]
fn no_hidden_drain_in_either_preparation() {
    use aether_landfall::{
        collector::{collect, Feed},
        Radiance,
    };
    for s in [1., -1.] {
        let mut gas = Radiance::new(optics::launch(s).to_vec());
        let mut draw = Draw::new(3);
        let mut history = Vec::new();
        for _ in 0..8 {
            let (_, e) = gas.stir(NORMAL, &mut draw).unwrap().unwrap();
            history.push((e.acts(), e.bodies()));
        }
        assert_eq!(
            history,
            [
                (1, 1),
                (3, 0),
                (1, 0),
                (1, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0)
            ]
        );
        assert!(gas.light().iter().all(|u| (u - 0.4 * s).abs() < 1e-12));
        for price in [0., 0.25, 0.5, 1.] {
            for feed in Feed::CASES {
                let r = collect(s, price, feed);
                assert!(
                    (r.input
                        - r.first
                        - r.report
                        - r.captured
                        - energy(&r.admitted)
                        - energy(&r.outside))
                    .abs()
                        < 1e-12
                );
                if feed == Feed::All {
                    assert!(r.outside.is_empty());
                }
            }
        }
    }
}
