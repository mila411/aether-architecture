#![forbid(unsafe_code)]
//! Independently regenerate the two histories and ask for a mark that
//! neither one can make without the other. No planes or CSV inputs.
use aether_tether::{setups::setup, Tether};
use aether_witness::bench::{nominal, History, Road};

const EARLY: usize = 7454;
const LATE: usize = 7875;
const DEADLINE: usize = 48 * 256;
const MARK: f64 = 1e-5;
fn prepare(history: History) -> [Tether; 2] {
    let mut road = Road::new(nominal(64), history).unwrap();
    let mut a = Tether::new(road.lab.world().lamp(), setup("phase").unwrap(), 256, false).unwrap();
    let mut copies = Vec::new();
    let mut first = None;
    let mut high = 0_f64;
    for j in 1..=DEADLINE {
        if (j - 1) % 4 == 0 {
            a.absorb(&road.step().unwrap(), 64).unwrap()
        }
        a.step().unwrap();
        if a.reading() {
            let x = a.pointer().x;
            high = high.max(x);
            if x.abs() >= MARK {
                first.get_or_insert(x > 0.);
            }
        }
        if [EARLY, LATE].contains(&j) {
            assert!(first.is_none() && a.reading() && a.recipient_energy() > 0.);
            copies.push(a.clone());
        }
    }
    road.lab.audit();
    match history {
        History::Bare => {
            assert_eq!(road.first, None);
            assert_eq!(first, Some(false));
        }
        History::Late => {
            assert_eq!(road.first, Some(1049));
            assert_eq!(first, None);
        }
        _ => unreachable!(),
    }
    assert!(high < 0.85 * MARK);
    copies.try_into().unwrap()
}
fn swap(mut a: Tether, mut b: Tether, cut: usize) -> (usize, f64) {
    let mut original = a.clone();
    let previous = a.energy() + b.energy();
    a.swap_recipient(&mut b).unwrap();
    assert!((previous - a.energy() - b.energy()).abs() < 1e-15);
    assert!(a.energy() < original.energy());
    assert_eq!(a.local(), original.local());
    for (span, n) in [256, 80].into_iter().enumerate() {
        for k in 0..n {
            assert_eq!(a.cell(span, k), original.cell(span, k));
        }
    }
    let mut controls = [(1., 0.), (0., 1.), (0., 0.)].map(|(p, r)| a.ends_only(p, r).unwrap());
    let mut first = 0;
    let mut high = 0_f64;
    // No optical input after the intervention, on any of these copies.
    for j in cut + 1..=DEADLINE {
        original.step().unwrap();
        a.step().unwrap();
        if j <= cut + 336 {
            assert_eq!(a.pointer(), original.pointer());
        }
        if j == cut + 337 {
            assert_ne!(a.pointer(), original.pointer());
        }
        for z in &mut controls {
            z.step().unwrap();
            assert!(z.pointer().x < MARK);
        }
        let x = a.pointer().x;
        let [p, r, line] = controls.each_ref().map(|z| z.pointer().x);
        assert!((x - p - r + line).abs() < 1e-17);
        high = high.max(x);
        if first == 0 && x.abs() >= MARK {
            assert!(x > 0.);
            first = j;
        }
    }
    (first, high / MARK)
}
#[test]
fn only_the_staggered_exchange_makes_the_early_mark() {
    let [a, b] = prepare(History::Bare);
    let [c, d] = prepare(History::Late);
    let (first, high) = swap(a.clone(), d.clone(), EARLY);
    assert_eq!(first, 8642);
    assert!((1.087..1.088).contains(&high));
    assert_eq!(swap(a, c, EARLY).0, 0);
    assert_eq!(swap(b, d, LATE).0, 0);
}
