#![forbid(unsafe_code)]
//! Follow up two late failures of addition when both transits are equal.
//! A free seat requires zero incident velocity during the crossing.
use aether_tether::{setups::setup, End, Span, Tether};
use aether_witness::bench::{nominal, History, Road};

#[derive(Default)]
struct Record {
    cut: usize,
    mark: usize,
    stop: usize,
    defect: usize,
    max: f64,
}
fn repeat(l: usize, r: usize, q: usize, seat: bool) -> Record {
    let mut d = setup("duet").unwrap();
    d.spans = [
        Span::new(l as f64 / 16., 8., 1.),
        Span::new(r as f64 / 16., 6.75, 1.),
    ];
    if !seat {
        d.end = End::Ringing
    }
    let mut road = Road::new(nominal(64), History::Bare).unwrap();
    let mut a = Tether::new(road.lab.world().lamp(), d, 64 * q, false).unwrap();
    let mut report = Record::default();
    let mut hit = 0;
    let mut halt = 0;
    for j in 1..=48 * 64 * q {
        if (j - 1) % q == 0 {
            a.absorb(&road.step().unwrap(), 64).unwrap()
        }
        let s = a.step().unwrap();
        if s.strike.is_some() {
            hit = j
        }
        if hit == 0 {
            continue;
        }
        if halt == 0 && a.striker() == 0. {
            halt = j
        }
        if halt != 0 && j >= (hit + (8 * l + 12) * q).max(halt + 4 * (l + r) * q) && a.reading() {
            report.cut = j;
            break;
        }
    }
    assert!(a.reading() && a.pointer().x.abs() < 1e-5 && a.recipient_energy() > 0.);
    let mut group =
        [(1., 1.), (1., 0.), (0., 1.), (0., 0.)].map(|(p, b)| a.ends_only(p, b).unwrap());
    for j in report.cut + 1..=48 * 64 * q {
        for a in &mut group {
            if a.step().unwrap().remote.seat > 0. && report.stop == 0 {
                report.stop = j
            }
        }
        let [both, left, right, line] = group.each_ref().map(|v| v.pointer().x);
        let e = (both - left - right + line).abs();
        if both >= 1e-5 && report.mark == 0 {
            report.mark = j
        }
        if e > 1e-17 && report.defect == 0 {
            report.defect = j
        }
        report.max = report.max.max(e)
    }
    assert!(report.mark > report.cut);
    report
}
#[test]
fn first_reading_and_later_failure_to_add_are_separate() {
    for q in [2, 4, 8, 16, 32] {
        for (l, r) in [(21, 21), (21, 22), (22, 22)] {
            let yes = repeat(l, r, q, true);
            let no = repeat(l, r, q, false);
            println!("{q} {l} {r} cut {} first {} stopped {} lost addition {} peak {:.6e} unseated {:.6e}",yes.cut,yes.mark,yes.stop,yes.defect,yes.max,no.max);
            assert_eq!(yes.mark, no.mark);
            assert_eq!((no.stop, no.defect), (0, 0));
            if l == r {
                assert!(yes.max > 1e-7 && yes.mark < yes.defect);
                assert!(yes.stop != 0 && yes.stop < yes.mark);
                assert_eq!(yes.defect, yes.stop + 4 * (l + r) * q);
            } else {
                assert_eq!((yes.stop, yes.defect), (0, 0));
            }
        }
    }
}
