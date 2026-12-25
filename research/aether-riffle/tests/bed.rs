#![forbid(unsafe_code)]
use aether_riffle::bed::{spent, Bed, Reaction, HOLES, SOURCE};
use aether_riffle::passage::{Absorption, UNIT};
use aether_riffle::{Cell, Field, Mixer, SIX};

#[test]
fn vacancies_survive_the_loss_of_polarity() {
    let mixer = Mixer::new(SIX);
    for s in [SOURCE, SOURCE.inverted()] {
        assert_eq!(mixer.scatter(s).rows, [(HOLES, 1)]);
    }
    let moves = mixer.scatter(HOLES);
    assert_eq!(moves.denominator, 20736);
    assert_eq!(moves.count(SOURCE), 1);
    assert_eq!(moves.count(SOURCE.inverted()), 1);
    assert!(moves.count(HOLES) > 0);
    let mut both = 0;
    let mut two = 0;
    let mut hits = [0; 6];
    for &(s, m) in &moves.rows {
        let (bed, mask) = Bed::new(s, Reaction::Three);
        assert_eq!(s.counts(), [4, 4]);
        assert_eq!(bed.total(), [4, 4]);
        let after = bed.active();
        assert_eq!(spent(after.light()), Ok(mask != 0));
        if mask != 0 {
            assert_eq!(mask.count_ones(), 1);
            hits[mask.trailing_zeros() as usize] += m;
            assert_eq!(after.counts(), [1, 4]);
            assert_eq!(after.energy()[2] + 12, 32);
        }
        for (rule, surplus) in [
            (Reaction::EitherThree, &mut both),
            (Reaction::Two, &mut two),
        ] {
            let (test, events) = Bed::new(s, rule);
            assert_eq!(test.total(), [4, 4]);
            if events.count_ones() == 2 {
                *surplus += m
            }
        }
    }
    assert_eq!(hits, [648, 0, 0, 648, 0, 0]);
    assert_eq!((both, two), (112, 708));
    assert_eq!(Bed::new(SOURCE, Reaction::Four).1, 1);
}

#[test]
fn a_payment_can_outlive_all_evidence_of_its_location() {
    let gas = Mixer::new(SIX);
    let pay = |i| {
        let (mut b, f) = Bed::new(SOURCE, Reaction::Three);
        assert_eq!(f, 0);
        assert_eq!(b.step(&gas, 0), Ok(0));
        let m = b.step(&gas, i).unwrap();
        (b, m)
    };
    let (mut a, oa) = pay(8929);
    let (mut b, ob) = pay(496);
    assert_eq!((oa, ob), (1, 8));
    assert_ne!(a.product(), b.product());
    let (plain, _) = Bed::new("000110000102".parse().unwrap(), Reaction::Three);
    assert_eq!(a.active(), plain.active());
    assert_ne!(plain.total(), [4, 4]);
    for _ in 0..24 {
        assert_eq!(a.active(), b.active());
        assert_eq!(a.total(), [4, 4]);
        assert_eq!(spent(a.active().light()), Ok(true));
        assert_eq!(a.step(&gas, 0), Ok(0));
        assert_eq!(b.step(&gas, 0), Ok(0));
    }
    let unchanged = a;
    assert!(a.step(&gas, u32::MAX).is_err());
    assert_eq!(a, unchanged);
    for bad in [[5, 0, 0, 0, 0, 0], [1, 0, 0, 0, 0, 0], [4, 4, -4, -4, 0, 0]] {
        assert!(spent(bad).is_err());
    }
}

#[test]
fn the_sign_sum_survives_an_arbitrary_wait() {
    let gas = Mixer::new(SIX);
    let (mut b, _) = Bed::new(SOURCE, Reaction::Three);
    for i in [0, 12470, 12470, 3770] {
        assert_eq!(b.step(&gas, i), Ok(0));
        assert_eq!(spent(b.active().light()), Ok(false));
    }
    assert_eq!(b.step(&gas, 16), Ok(2));
    assert_eq!(spent(b.active().light()), Ok(true));
    let dark = Field([Cell::DARK; 6]);
    assert!(gas
        .scatter(dark)
        .rows
        .iter()
        .all(|(s, _)| s.0.iter().all(|c| c.count() == 4) && Reaction::Three.mask(*s) == 0));
}

#[test]
fn first_binding_has_no_durable_address() {
    let law = Absorption::survey();
    let a = &law.audit;
    assert_eq!((a.states, a.orbits, a.edges), (14160, 1265, 245654));
    assert_eq!(
        (a.assignments, a.expanded, a.target_mass),
        (51482970, 4759173, 1860480)
    );
    let track = law.trace(512);
    let on = track[1];
    assert_eq!(on.elsewhere, 0);
    assert!(on.original <= UNIT / 16 && on.original + on.rounding() >= UNIT / 16);
    assert!(track[2].elsewhere > UNIT / 50);
    let p = track.last().unwrap();
    let lower = u128::from(p.original) * 100_000_000;
    let upper = u128::from(p.upper_original()) * 100_000_000;
    assert!(lower > 37_472_482 * u128::from(UNIT));
    assert!(upper < 37_472_484 * u128::from(UNIT));
    assert!(p.rounding() < UNIT / 10_000_000_000);
}

#[test]
fn visiting_every_site_can_give_the_wrong_balance_both_ways() {
    let gas = Mixer::new(SIX);
    for (first, cycle, truth, expect) in [
        (12470, [12470; 6], false, false),
        (154, [89, 89, 225, 225, 133, 327], true, false),
        (111, [149, 767, 149, 767, 149, 767], false, true),
        (561, [153, 305, 153, 305, 153, 305], true, true),
    ] {
        let (mut bed, _) = Bed::new(HOLES, Reaction::Three);
        assert_eq!(bed.step(&gas, first).unwrap() != 0, truth);
        let start = bed;
        let mut sampled = [0; 6];
        let mut inward = 0;
        for (i, j) in cycle.into_iter().enumerate() {
            let f = bed.active();
            sampled[i] = f.light()[i];
            let change = gas.flux(f, j, std::array::from_fn(|k| k <= i)).unwrap();
            assert_eq!(bed.step(&gas, j), Ok(0));
            let prefix = |v: Field<6>| v.light()[..=i].iter().map(|&u| i16::from(u)).sum::<i16>();
            assert_eq!(prefix(bed.active()) - prefix(f), change);
            inward += change;
        }
        assert_eq!(bed, start);
        assert_eq!(spent(sampled), Ok(expect));
        assert_eq!(
            sampled.map(i16::from).iter().sum::<i16>() + inward,
            -3 * i16::from(truth)
        );
    }
}
