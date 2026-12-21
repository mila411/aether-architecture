use aether_vigil::{lab::*, *};

fn series(label: &str, material: Material, lo: usize, hi: usize, slew: f64) {
    // One long body. Neither the random words nor the chosen gaps reach it
    // except in the field at the permanent inlet.
    let mut state = 0x41325c28u32;
    let mut roll = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let mut arrivals = vec![(1, H)];
    let mut at = 1;
    for _ in 1..1024 {
        at += lo + ((u64::from(roll()) * (hi - lo + 1) as u64) >> 32) as usize;
        let axis = if roll() >> 31 == 0 { H } else { V };
        let jitter = roll() as f64 / u32::MAX as f64 * 2. - 1.;
        arrivals.push((at, axis.turn(slew * jitter)));
    }
    let mut w = Witness {
        material,
        ..Witness::default()
    };
    let mut ledger = Account::default();
    let mut n = [0; 7];
    let mut first = 0;
    let mut repeated = 0;
    let mut step = 0;
    let mut expected = vec![];
    let mut got = vec![];
    let mut prev = 0;
    let mut effects = 0;
    let mut excursions = 0;
    let mut active = 0;
    for (i, &(t, u)) in arrivals.iter().enumerate() {
        let end = arrivals.get(i + 1).map_or(t + 240, |v| v.0);
        let mut log = Log::default();
        for local in t..end {
            let ray = if local == t { u } else { DARK };
            let o = w.contact(ray);
            ledger.charge(ray, o, w.motion);
            log.see(local, o);
            effects += usize::from(o.arm() != 0);
            if o.arm() != 0 && o.arm() != active {
                excursions += 1;
                got.push(o.arm());
            }
            active = o.arm();
        }
        step = end - 1;
        let now = if u.0.power() > 0. { 1 } else { -1 };
        if i > 0 {
            if prev != now {
                expected.push(prev);
            }
            let outcome = if prev == now {
                if log.runs == 0 {
                    4
                } else {
                    5
                }
            } else {
                match (log.positive > 0, log.negative > 0) {
                    (true, true) => 2,
                    (false, false) => 3,
                    (p, _) => usize::from(p != (prev == 1)),
                }
            };
            if !matches!(outcome, 0 | 4) && first == 0 {
                first = i + 1;
            }
            repeated += usize::from(log.runs > 1);
            n[outcome] += 1;
        } else {
            n[6] += log.positive + log.negative;
        }
        prev = now;
    }
    assert!(w.motion.energy() < material.floor);
    let [hit, wrong, both, silent, quiet, stale, prior] = n;
    println!("{label},{lo},{hi},{slew},{step},{hit},{wrong},{both},{silent},{quiet},{stale},{prior},{repeated},{first},{effects},{excursions},{},{:.10e},{:.5e}",expected==got,ledger.report,ledger.error);
}

pub fn jitter() {
    println!("law,shortest,longest,phase_band,contacts,hits,misses,both,silent,quiet_repeats,stale,prior,multiple,first_bad_letter,effects,excursions,exact,energy,error");
    let m = Material::default();
    for (label, mat) in [("live", m), ("linear", Material { twist: 0., ..m })] {
        for gap in 1..=64 {
            series(label, mat, gap, gap, 0.);
        }
        for (lo, hi) in [
            (35, 37),
            (34, 38),
            (33, 39),
            (32, 40),
            (35, 40),
            (36, 37),
            (36, 38),
            (36, 39),
            (37, 39),
            (1, 96),
            (21, 27),
        ] {
            for spread in [0., 0.005, 0.025, 0.1] {
                series(label, mat, lo, hi, spread);
            }
        }
    }
}

/// No slots or timing information go into the comparison. The expected
/// sequence has one oriented mark per change of axis. The measured
/// sequence is the complete string of bright excursions, even across inputs.
pub fn strings() {
    println!("spacing,mode,sequence,changes,excursions,matched_prefix,exact,inverse,power,power_difference,timing_difference,left");
    for gap in [1, 4, 8, 16, 24, 36, 60, 0] {
        let mut words = vec![];
        for bits in 0..256 {
            let mut t = 1;
            let mut beam = vec![];
            for i in 0..8 {
                if i > 0 {
                    t += if gap > 0 {
                        gap
                    } else {
                        [3, 19, 7, 55, 1, 11, 8][i - 1]
                    };
                }
                beam.push((t, if bits >> (7 - i) & 1 == 0 { 1 } else { -1 }));
            }
            words.push(beam);
        }
        for (i, beam) in words.iter().enumerate() {
            let expected: Vec<i8> = beam
                .windows(2)
                .filter_map(|w| (w[0].1 != w[1].1).then_some(w[0].1))
                .collect();
            let mut original = vec![];
            for (name, sign, theta) in [
                ("aligned", 1., 0.),
                ("flip_v", -1., 0.),
                ("axis", 1., 0.375),
            ] {
                let c = (1. - theta * theta) / (1. + theta * theta);
                let s = 2. * theta / (1. + theta * theta);
                let u = H * c + V * s;
                let v = (V * c + H * (-s)) * sign;
                let mut last = 0;
                let mut got = vec![];
                let mut timing = 0;
                let mut diff = 0f64;
                let mut next = 0;
                let mut w = Witness::default();
                let mut book = Account::default();
                for t in 1..=beam.last().unwrap().0 + 240 {
                    let ray = if next < beam.len() && beam[next].0 == t {
                        let axis = beam[next].1;
                        next += 1;
                        if axis == 1 {
                            u
                        } else {
                            v
                        }
                    } else {
                        DARK
                    };
                    let o = w.contact(ray);
                    book.charge(ray, o, w.motion);
                    let a = o.arm();
                    if a != 0 && a != last {
                        got.push(a);
                    }
                    last = a;
                    if name == "aligned" {
                        original.push((a, o.report.energy()));
                    } else {
                        let (z, p) = original[t - 1];
                        timing += usize::from((z == 0) != (a == 0));
                        diff = diff.max((p - o.report.energy()).abs());
                        if name == "flip_v" {
                            assert_eq!(z, -a);
                            assert_eq!(diff, 0.);
                        }
                    }
                }
                let same = expected
                    .iter()
                    .zip(&got)
                    .take_while(|(u, v)| u == v)
                    .count();
                let inverse = expected.len() == got.len()
                    && expected.iter().zip(&got).all(|(u, v)| *u == -*v);
                assert!(w.motion.energy() < FLOOR);
                println!(
                    "{gap},{name},{i},{},{},{same},{},{inverse},{:.10e},{diff:.5e},{timing},{:.8e}",
                    expected.len(),
                    got.len(),
                    expected == got,
                    book.report,
                    w.motion.energy()
                );
            }
        }
    }
}
