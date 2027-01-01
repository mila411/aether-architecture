#![forbid(unsafe_code)]
use aether_purl::{
    design::Setting,
    lab::{advance, observe, substeps, thermal, RATE, READ},
    part::Part,
    press::{compare, read, turn, Mode},
    recoil::{follow, Arm, Fork, WINDOW},
    twins::{past, replay, verdict, Swap},
    Control, Local, Medium,
};

#[test]
fn neighboring_speeds_do_work_without_a_historical_input() {
    let m = Medium::usual(RATE);
    let (s, [a, b]) = Setting::for_seed(80).unwrap().prepare(0, 0);
    let h = read(m, a, true);
    assert_eq!(h.result::<16>(), "repeat");
    assert_eq!(compare(h, read(m, b, false)), "in");
    assert_eq!(
        compare(h, read(m, turn(a, s.i, Mode::Axial, 5), false)),
        "same"
    );
    assert_eq!(a.local(s.j), b.local(s.j));
}
#[test]
fn equal_energy_changes_stay_at_the_three_prepared_points() {
    let w = thermal::<16>(917, 1.);
    for mode in [Mode::Axial, Mode::Light, Mode::Third] {
        for k in 1..32 {
            let q = turn(w, 0, mode, k);
            assert!((w.energy() - q.energy()).abs() < 1e-12);
            for (p, r) in w.sums().into_iter().zip(q.sums()) {
                assert!((p - r).abs() < 1e-12);
            }
            assert_eq!(w.local(3), q.local(3));
            assert_eq!(w.local(13), q.local(13));
            assert!(w.distance(&q) > 0.);
            assert!(turn(q, 0, mode, 32 - k).distance(&w) < 1e-13);
        }
    }
}
#[test]
fn one_triple_can_belong_to_a_first_and_a_repeat() {
    let m = Medium::usual(RATE);
    let mut w = thermal(80, 1.);
    let h = read(m, w, true);
    let b = h.second.unwrap().event;
    assert_eq!((b.i, b.side, b.t), (6, 1, 489));
    advance(m, &mut w, b.t * substeps(m));
    let other = Swap::Axial.change(w, b.i);
    let r = replay(m, other, w, b);
    assert_eq!(verdict(&r.lab, b), "first");
    assert_eq!(
        w.local(b.i).values().map(f64::to_bits),
        other.local(b.i).values().map(f64::to_bits)
    );
    assert!(r.end.distance(&other) < 1e-7);
    assert!(w.distance(&other) > 0.1);
    assert!((other.energy() - w.energy()).abs() < 1e-12);
    assert_eq!(past(m, other, b.t), r.start);
}
#[test]
fn restart_changes_the_count_without_touching_the_motion() {
    let m = Medium::usual(RATE);
    let w = thermal(18, 1.);
    let h = read(m, w, true);
    let gap = h.gap.unwrap();
    let mut cut = w;
    advance(m, &mut cut, gap * substeps(m));
    assert_eq!(cut.line.places(), 0);
    let expected = h.second.unwrap().event;
    let second = read(m, cut, false).first.unwrap().event;
    assert_eq!(
        (expected.t, expected.i, expected.side),
        (second.t + gap, second.i, second.side)
    );
    let mut a = w;
    advance(m, &mut a, expected.t * substeps(m));
    advance(m, &mut cut, second.t * substeps(m));
    assert_eq!(a, cut);
}

#[test]
fn a_contribution_to_a_wave_is_not_the_whole_wave() {
    let m = Medium::usual(RATE);
    let p = Fork::first(m, 69).unwrap().lost(m).unwrap();
    let mut s = p.w;
    let mut separate = Part::default();
    let mut free = Part {
        wave: s.wave,
        work: 0.,
    };
    let mut all = [Part::<16>::default(); 16];
    let mut work = 0.;
    for _ in 0..300 {
        let mut k = 0;
        let bill = m.account(&mut s, Control::Free, |l, r| {
            free.drift(m, k, l, r, None);
            separate.drift(m, k, l, r, Some(p.old.i));
            for (i, part) in all.iter_mut().enumerate() {
                part.drift(m, k, l, r, Some(i));
            }
            k += 1;
        });
        work += bill.into[p.old.i];
    }
    for i in 0..16 {
        let sum = all.iter().fold(free.wave[i], |mut q, part| {
            q.r += part.wave[i].r;
            q.p += part.wave[i].p;
            q
        });
        assert!((s.wave[i].p - sum.p).abs() + (s.wave[i].r - sum.r).abs() < 1e-11);
    }
    assert!((separate.energy() - separate.work).abs() < 1e-8);
    assert!((separate.energy() - work).abs() > 0.1);
    let mut changed = s;
    let spent = separate.add_to(&mut changed, -1.);
    assert!((changed.energy() - s.energy() - spent).abs() < 1e-11);
    let mut altered = s;
    separate.reflect(&mut altered);
    assert_eq!(s.line, altered.line);
    assert!((s.energy() - altered.energy()).abs() < 1e-12);
    separate.reflect(&mut altered);
    assert!(s.distance(&altered) < 1e-12);
}

#[test]
fn a_disappearance_can_either_cost_or_buy_the_next_hold() {
    let m = Medium::usual(RATE);
    for (seed, live) in [(69, false), (18, true)] {
        let p = Fork::first(m, seed).unwrap().lost(m).unwrap();
        assert_eq!(p.w.line.places(), 0);
        for arm in [Arm::Live, Arm::Off, Arm::Supply] {
            let (v, u) = follow(m, p, arm, WINDOW, |_, _| {});
            let expected = if arm == Arm::Live { live } else { !live };
            assert_eq!(u.all > 0, expected);
            assert_eq!(u.remote > 0, expected);
            assert_eq!(v.lab.history.result::<16>() == "repeat", expected);
            assert_eq!(u.labour != 0., arm == Arm::Supply);
            assert_eq!(u.into > 0.01, arm != Arm::Off);
            assert!(u.open.is_some());
        }
    }
}
#[test]
fn simultaneous_confirmations_have_no_chosen_site() {
    let m = Medium::usual(RATE);
    let one = thermal::<16>(18, 1.);
    let mut both = thermal::<32>(0, 0.);
    for i in 0..32 {
        both.line.0[i] = one.line.0[i % 16];
        both.wave[i] = one.wave[i % 16];
    }
    let (h, _) = observe(m, both, 12 * READ, |_, _, _| {});
    assert_eq!(h.first.unwrap().event.ties, 2);
    assert_eq!(h.result::<32>(), "tie1");
}
#[test]
fn the_reader_rejects_a_date_an_address_and_missing_data() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut good = Local::from_values([0.; 15])
        .values()
        .map(|n| n.to_string())
        .join(" ");
    good.push('\n');
    for (line, ok) in [
        ("0 1".into(), false),
        (format!("{good}9"), false),
        ("NaN ".repeat(15), false),
        (good, true),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_purl"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        assert_eq!(result.status.success(), ok);
        if ok {
            assert!(result.stdout.starts_with(b"side,force,power\n0,"));
        }
    }
}
