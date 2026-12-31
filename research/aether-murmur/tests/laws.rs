#![forbid(unsafe_code)]
use aether_murmur::{
    lab::{dot, max_error, Blank, Flow},
    output::{Hardware, Machine},
    shell::{entries, tail},
    Chamber, Material, A, B, C, HAND, TIP,
};
fn apparatus() -> Chamber {
    Chamber::new(Material::default(), 32, false).unwrap()
}

#[test]
fn a_tree_has_one_spring_per_mass() {
    let w = apparatus();
    assert_eq!(w.size(), 464);
    assert_eq!(w.dimension(Blank::Bath), 444);
    assert_eq!(w.dimension(Blank::Seated), 460);
    assert_eq!(w.bank(A).len(), 144);
    assert_eq!(w.bank(B).len(), 144);
    assert_eq!(w.bank(C).len(), 144);
    assert!(w.state(vec![0.; 3]).is_err());
    assert!(w.state(vec![f64::NAN; 464]).is_err());
    assert!(Chamber::new(
        Material {
            right_mass: 0.,
            ..Material::default()
        },
        32,
        false
    )
    .is_err());
    assert!(Chamber::new(Material::default(), 0, false).is_err());
}
#[test]
fn blank_and_a_remote_spring() {
    let w = apparatus();
    let mut empty = w.blank();
    w.step(&mut empty);
    assert_eq!(empty, w.blank());
    let mut x = w.unit(w.bank(A).start);
    w.step(&mut x);
    assert_ne!(x.momentum(A), 0.);
    assert_eq!(x.extension(B), 0.);
    assert_eq!(x.momentum(B), 0.);
}
#[test]
fn the_bank_can_pay_and_be_repaid() {
    let w = apparatus();
    let mut x = w.sample(Blank::Bath, 0, 20.);
    let mut twin = x.clone();
    let before = w.ledger(&x);
    let mut f = Flow::default();
    for _ in 0..64 {
        w.metered_step(&mut x, &mut f);
        w.step(&mut twin);
    }
    assert_eq!(twin, x);
    let after = w.ledger(&x);
    assert!(after.hand > 0. && after.load > 0.);
    assert!(f.gross_in > 0. && f.gross_out > 0.);
    assert!((f.to_load - after.load).abs() < 1e-12);
    for ((a, b), p) in before.banks.into_iter().zip(after.banks).zip(f.out) {
        assert!((a - b - p).abs() < 1e-12);
    }
    assert!((after.visible() + f.gross_in - f.gross_out).abs() < 1e-12);
}
#[test]
fn reversible_and_adjoint() {
    for swapped in [false, true] {
        let w = Chamber::new(Material::default(), 16, swapped).unwrap();
        let a = w.sample(Blank::Whole, 15, 20.);
        let mut b = a.clone();
        let mut row = w.unit(TIP);
        for _ in 0..80 {
            w.step(&mut b);
            w.back(&mut row);
        }
        assert!((b.values()[TIP] - dot(a.values(), row.values())).abs() < 1e-12);
        b.reverse();
        w.run(&mut b, 80);
        b.reverse();
        assert!(max_error(&a, &b) < 2e-13);
        assert!((b.energy() - 20.).abs() < 2e-12);
    }
}
#[test]
fn opposed_ends_are_invisible_to_b() {
    let w = apparatus();
    let mut x = w.pair(1, -1);
    for _ in 0..256 {
        w.step(&mut x);
        assert_eq!(w.read(&x).samples(), [0.; 4]);
    }
    assert!(w.heat(&x) > 0.);
}
#[test]
fn clearing_costs_and_preserves_branch_products() {
    let w = apparatus();
    let mut x = w.sample(Blank::Whole, 777, 20.);
    let before = w.heat(&x);
    let out = w.rest(&mut x);
    assert!(out > 0. && (x.energy() + out - 20.).abs() < 1e-12);
    assert_eq!(x.energy(), before);
    let mut y = x.clone();
    w.flip(&mut y, 1 << A);
    assert_ne!(x, y);
    assert_eq!(x.energy(), y.energy());
    assert_eq!(w.current(&x, A), w.current(&y, A));
    assert_ne!(w.current(&x, A), 0.);
    w.flip(&mut y, 1 << A);
    assert_eq!(x, y);
}
#[test]
fn subspace_lengths_and_tail_normalization() {
    let w = apparatus();
    let row = w.unit(HAND);
    assert_eq!(w.gain(&row, Blank::Whole), 1.);
    assert_eq!(w.gain(&row, Blank::Seated), 0.);
    assert_eq!(w.gain(&row, Blank::Bath), 0.);
    // Uniform in a four-ball's spherical boundary, the first pair is
    // uniform on a disk. Integrate the disk's two caps in closed form.
    let d = 4;
    let y = 0.5;
    let p = tail(d, 0.5, 1., y);
    let want = 2. * (y.acos() - y * (1. - y * y).sqrt()) / std::f64::consts::PI;
    assert!((p - want).abs() < 5e-9);
    assert_eq!(entries(d, 0.5, y, 0.), 0.);
    assert_eq!(entries(d, 0.5, y, std::f64::consts::PI), p);
    assert_eq!(tail(444, 20., 0., 1.), 0.);
    assert_eq!(tail(444, 20., 1., 8.), 0.);
}
#[test]
fn compression_is_paid_and_no_body_can_be_pulled() {
    let w = apparatus();
    let mut m = Machine::new(
        &w,
        w.pair(1, 1),
        Hardware {
            gap: 0.25,
            ..Hardware::default()
        },
    )
    .unwrap();
    let mut old = [0.; 2];
    for _ in 0..400 {
        m.step();
        for (v, b) in old.iter_mut().zip(m.bodies()) {
            assert!(b.speed >= *v);
            *v = b.speed;
        }
        assert!((m.energy() - 20.).abs() < 5e-12);
    }
    assert!(m.travel().iter().sum::<f64>() > 0.);
}
#[test]
fn no_contact_means_no_backaction() {
    let w = apparatus();
    let mut x = w.pair(1, 1);
    let mut m = Machine::new(
        &w,
        x.clone(),
        Hardware {
            gap: 7.,
            ..Hardware::default()
        },
    )
    .unwrap();
    for _ in 0..128 {
        w.step(&mut x);
        assert_eq!(m.step(), [0.; 2]);
        assert_eq!(m.state(), &x);
    }
    assert!(Machine::new(
        &w,
        w.unit(TIP),
        Hardware {
            gap: 0.75,
            ..Hardware::default()
        }
    )
    .is_err());
    let bare = Chamber::new(
        Material {
            load: None,
            ..Material::default()
        },
        32,
        false,
    )
    .unwrap();
    assert!(Machine::new(&bare, bare.blank(), Hardware::default()).is_err());
}

#[test]
fn the_hand_and_load_restart_with_only_the_interior_moving() {
    let w = apparatus();
    let mut old = w.pair(1, 1);
    w.run(&mut old, 32 * w.rate());
    let cost = w.rest(&mut old);
    assert!((cost - 0.311670533434).abs() < 1e-10);
    assert_eq!(w.ledger(&old).visible(), 0.);
    let mut changed = old.clone();
    w.flip(&mut changed, 1 << A);
    assert_eq!(w.ledger(&old).banks, w.ledger(&changed).banks);
    let [hand, load] = w.watch(&mut old, 10 * w.rate());
    assert_eq!(hand.first, Some((256, 1)));
    assert_eq!(load.first, Some((320, 1)));
    assert!((w.ledger(&old).visible() - 3.266948).abs() < 1e-6);
    let after_flip = w.watch(&mut changed, 10 * w.rate());
    assert!(after_flip.iter().all(|m| m.first.is_none()));
}

#[test]
fn an_unwritten_branch_can_send_a_receiver_beyond_reach() {
    let w = apparatus();
    let start = w.sample(Blank::Bath, 12748, 19.688329466566);
    let e = start.energy();
    assert_eq!(w.ledger(&start).visible(), 0.);
    let mut copy = Machine::new(&w, start, Hardware::default()).unwrap();
    for tick in 1..=128 * w.rate() {
        let [minus, plus] = copy.step();
        assert_eq!(plus, 0.);
        if tick < 906 {
            assert_eq!(minus, 0.);
        } else if tick == 906 {
            assert!(minus > 0.);
        }
    }
    assert_eq!(copy.clear(), [true, false]);
    assert!((copy.travel()[0] - 0.004580069435).abs() < 1e-11);
    assert!((copy.energy() - e).abs() < 1e-10);
}
