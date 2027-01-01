#![forbid(unsafe_code)]
use aether_notch::{
    carry::{release, selected, treatment, Trace},
    study::Watch,
    twins::{distance, local, rewind, twin},
    Design, Machine, END, TEMP,
};

#[test]
fn a_common_rescaling_moves_every_well_but_keeps_the_bench_mark() {
    let d = Design::default();
    let base = Machine::new(d).unwrap();
    let low = Machine::new(Design {
        ridge: d.ridge / 8.,
        ..d
    })
    .unwrap();
    let mut x = base.warm(1206, TEMP, false);
    let mut y = low.warm(1206, TEMP / 64., false);
    assert!(y.energy(low.design()) < 0.5);
    let (mut high, mut small) = (0.0_f64, 0.0_f64);
    for _ in 0..END * d.rate {
        let a = base.measure(&mut x);
        let b = low.measure(&mut y);
        assert_eq!(a.crossings, b.crossings);
        assert_eq!(x.side(d), y.side(low.design()));
        assert_eq!(local(&x), local(&y).map(|v| 8. * v));
        high = high.max(a.peak);
        small = small.max(b.peak);
    }
    assert!(high > 1. && small < 1.);
    assert_eq!(high, 8. * small);
    assert!(y.confined(low.design()) && y.side(low.design()) == 1);
}

#[test]
fn a_coupled_but_underfunded_chamber_can_write_a_full_sized_record() {
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    let mut x = w.cold();
    let mut line = x.line.values().to_vec();
    // Give the two speeds 0.24 each.
    line[2 * aether_cradle::F + 1] = 0.48_f64.sqrt();
    x.line = d.line().unwrap().state(line).unwrap();
    x.ink.p = -0.48_f64.sqrt();
    assert!((x.energy(d) - 0.48).abs() < 1e-12 && x.confined(d));
    let mut y = x.clone();
    let r = Watch::finish(&w, &mut x);
    assert!(r.clean_gap() && r.stored());
    let free = Machine::new(d.detached()).unwrap();
    let s = Watch::finish(&free, &mut y);
    assert_eq!(s.crossings, 0);
    assert!(!s.stored());
}

#[test]
fn two_ridges_in_one_turn_do_not_count_as_a_single_shift() {
    let d = Design {
        rate: 16,
        omega: 8.,
        ridge: 0.05,
        lever: 0.,
        ..Design::default()
    };
    let w = Machine::new(d).unwrap();
    let mut z = w.cold();
    z.ink.q = -0.08;
    z.ink.p = 2.;
    let initial = z.clone();
    let e = z.energy(d);
    let r = w.measure(&mut z);
    assert_eq!(r.crossings, 2);
    assert_eq!((initial.side(d), z.side(d)), (-1, 1));
    assert!((z.energy(d) - e).abs() < 1e-12);
    z.reverse();
    w.step(&mut z);
    z.reverse();
    assert!(distance(&initial, &z) < 1e-12);
}

#[test]
fn a_terminal_shape_is_no_certificate_of_the_visit() {
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    let mut a = w.warm(1206, TEMP, false);
    let r = Watch::finish(&w, &mut a);
    let (b, n) = twin(&w, &a, 36, 16446);
    assert_eq!(n, 61);
    assert_eq!(local(&a), local(&b));
    assert_eq!(a.energy(d), b.energy(d));
    let mut other = rewind(&w, &b);
    assert!(other.side(d) == 0 && other.confined(d));
    let s = Watch::finish(&w, &mut other);
    assert!(distance(&b, &other) < 1e-8);
    assert!(r.swept > 1.17 && r.max_work() > 0.7 && s.clean_gap());
    assert!(r.stored() && s.stored());
}

#[test]
fn a_paid_output_can_preserve_a_sequence_or_destroy_its_first_event() {
    let d = selected();
    let w = Machine::new(d).unwrap();
    let t = Trace::finish(&w, &mut release(&w, 8230, "like", false));
    assert_eq!(t.strict, Some(3581));
    assert!(t.watch.last_swept < t.watch.first_ridge && t.bought > 0.84);
    assert!(!t.at_end);
    let free = Machine::new(treatment(d, "free")).unwrap();
    let a = Trace::finish(&free, &mut release(&free, 8635, "free", false));
    let b = Trace::finish(&w, &mut release(&w, 8635, "like", false));
    assert!(a.watch.first.is_some() && a.purchase.is_none());
    assert!(b.watch.clean_gap() && b.purchase.is_some() && b.strict.is_none());
    let blank = Trace::finish(&w, &mut release(&w, 8487, "blank", false));
    assert!(blank.watch.clean_gap() && blank.purchase.is_some() && blank.strict.is_none());
}
