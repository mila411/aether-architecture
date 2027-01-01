#![forbid(unsafe_code)]
use aether_cradle::{lab::Source, F};
use aether_notch::{Design, Ends, Machine, Pair, Reader, World, TEMP};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-9, "{a:.15} != {b:.15}");
}
fn dist(x: &World, y: &World) -> f64 {
    let gap = |a: Pair, b: Pair| (a.q - b.q).abs().max((a.p - b.p).abs());
    x.line
        .values()
        .iter()
        .zip(y.line.values())
        .map(|(a, b)| (a - b).abs())
        .fold(gap(x.ink, y.ink).max(gap(x.output, y.output)), f64::max)
}

#[test]
fn unplugging_restores_both_sides_of_the_missing_mark() {
    for (seed, first) in [(159, 727), (402, 3102)] {
        let d = Design::default().detached();
        let w = Machine::new(d).unwrap();
        let line = d.line().unwrap();
        for written in [false, true] {
            let mut x = w.phase(seed, 0.375);
            if written {
                x = w.write(&x, Source::Opposite, 20.);
            }
            let mut y = x.line.clone();
            let mut mark = None;
            let e = x.record_energy(d);
            for i in 1..=4096 {
                line.step(&mut y);
                let r = w.measure(&mut x);
                if x.f().abs() >= 1. {
                    mark.get_or_insert(i);
                }
                close(y.spring(F), x.f());
                close(y.speed(F), x.line.speed(F));
                close(r.pen.net(), 0.);
                close(x.record_energy(d), e);
            }
            assert_eq!(mark, (!written).then_some(first));
        }
    }
}

#[test]
fn step_is_blind_to_the_external_account() {
    let w = Machine::new(Design {
        reader: Some(Reader {
            ratio: 0.5,
            omega: 1.5,
        }),
        ..Design::default()
    })
    .unwrap();
    let mut x = w.write(&w.warm(9, TEMP, true), Source::Like, 20.);
    let mut y = x.clone();
    for _ in 0..4096 {
        let r = w.measure(&mut x);
        w.step(&mut y);
        assert_eq!(x, y);
        assert!(r.peak + 1e-12 >= x.f().abs() && r.highest + 1e-12 >= x.follower());
    }
}
#[test]
fn reversing_loaded_chambers_and_booking_every_cut() {
    let mut changes = 0;
    for (i, (probe_first, inside, omega, lever)) in [
        (false, false, 1., 0.5),
        (true, false, 0.5, 2.),
        (true, true, 2., 1.),
        (false, true, 1.5, 0.9),
        (false, true, 8., 4.),
    ]
    .into_iter()
    .enumerate()
    {
        let d = Design {
            rate: 16,
            probe_first,
            inside,
            omega,
            lever,
            reader: Some(Reader {
                ratio: if i == 4 { 2. } else { 0.5 },
                omega: 2.,
            }),
            ..Design::default()
        };
        let w = Machine::new(d).unwrap();
        let mut x = w.write(&w.warm(47 + i as u64, TEMP, true), Source::Like, 20.);
        let a = x.clone();
        let senses = |z: &World| {
            let o = z.output.energy();
            let r = z.record_energy(d) + o;
            [w.receive(z), z.follower() + r, r, o]
        };
        for _ in 0..512 {
            let start = senses(&x);
            let r = w.measure(&mut x);
            changes += r.crossings;
            for ((old, new), flow) in start
                .into_iter()
                .zip(senses(&x))
                .zip([r.port, r.tip, r.pen, r.load])
            {
                close(new - old, flow.net());
            }
            close(x.energy(d), a.energy(d));
        }
        x.reverse();
        for _ in 0..512 {
            w.step(&mut x);
        }
        x.reverse();
        assert!(dist(&x, &a) < 2e-7, "case {i} gap {}", dist(&x, &a));
    }
    assert!(changes > 0);
}

#[test]
fn stationary_ink_stays_in_any_of_the_three_wells() {
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    for side in [-1, 0, 1] {
        let mut z = w.cold();
        z.ink.q = 2. * d.ridge * f64::from(side);
        let b = z.clone();
        for _ in 0..256 {
            w.step(&mut z);
        }
        assert_eq!(b, z);
        close(z.energy(d), 0.);
    }
}
#[test]
fn a_change_of_well_is_the_first_possible_difference() {
    let d = Design {
        lever: 1.,
        ridge: 0.52,
        ..Design::default()
    };
    let pair = Machine::new(d).unwrap();
    let ordinary = Machine::new(d.middle()).unwrap();
    let mut x = pair.write(&pair.cold(), Source::Like, 20.);
    let mut other = x.clone();
    for _ in 0..4096 {
        let r = pair.measure(&mut x);
        ordinary.step(&mut other);
        if r.crossings > 0 {
            assert_ne!(x, other);
            return;
        }
        assert_eq!(x, other);
    }
    panic!("no ridge reached");
}
#[test]
fn a_cold_opposite_stays_dark_for_the_turned_pair() {
    for ends in [Ends::Turned, Ends::Linear] {
        let d = Design {
            ends,
            ..Design::default()
        };
        let w = Machine::new(d).unwrap();
        let mut x = w.write(&w.cold(), Source::Opposite, 20.);
        for _ in 0..4096 {
            let r = w.measure(&mut x);
            close(r.peak, 0.);
            assert_eq!(r.crossings, 0);
            close(x.record_energy(d), 0.);
        }
    }
}
#[test]
fn reject_singular_apparatus() {
    for d in [
        Design {
            ridge: 0.,
            ..Design::default()
        },
        Design {
            omega: f64::NAN,
            ..Design::default()
        },
        Design {
            rate: 8,
            ..Design::default()
        },
        Design {
            lever: f64::INFINITY,
            ..Design::default()
        },
        Design {
            reader: Some(Reader {
                ratio: 0.25,
                omega: 0.,
            }),
            ..Design::default()
        },
    ] {
        assert!(Machine::new(d).is_err());
    }
}
