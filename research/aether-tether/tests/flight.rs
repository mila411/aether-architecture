#![forbid(unsafe_code)]
use aether_tether::{junction, setups::setup, End, Material, Spring, Tether};
use aether_witness::{
    bench::{nominal, History, Road},
    Motion,
};

// Fresh propagation, so neither a saved strike nor a saved chronology
// can make a test pass. All dates below are external assertions.
fn road<const N: usize>(
    h: History,
    devices: [Material; N],
    q: usize,
    finish: usize,
    mut check: impl FnMut(usize, &[Tether; N], &[aether_tether::Step; N]),
) {
    let mut r = Road::new(nominal(64), h).unwrap();
    let mut bodies = devices.map(|d| Tether::new(r.lab.world().lamp(), d, 64 * q, false).unwrap());
    for k in 1..=finish {
        let light = r.step().unwrap();
        for a in &mut bodies {
            a.absorb(&light, 64).unwrap()
        }
        for j in 1..=q {
            let s = std::array::from_fn(|i| bodies[i].step().unwrap());
            check((k - 1) * q + j, &bodies, &s);
        }
    }
    assert_eq!(
        r.first,
        match h {
            History::Late => Some(1049),
            History::Bare => None,
            _ => Some(600),
        }
    );
    r.lab.audit();
}

#[test]
fn a_junction_is_reciprocal_even_under_two_incident_waves() {
    for z in [[8., 24.], [24., 8.], [8., 8.], [2.5, 6.75]] {
        for v in [[1., 0.], [0., 1.], [1., -0.25], [-0.2, 0.7]] {
            let w = junction(z, v);
            assert!((v[0] + w[0] - v[1] - w[1]).abs() < 1e-14);
            let energy = |p: [f64; 2]| z[0] * p[0] * p[0] + z[1] * p[1] * p[1];
            assert!((energy(v) - energy(w)).abs() < 1e-13);
            let again = junction(z, w);
            for i in 0..2 {
                assert!((again[i] - v[i]).abs() < 1e-14)
            }
        }
    }
    assert_eq!(junction([8., 24.], [1., 0.]), [-0.5, 0.5]);
}

#[test]
fn prompt_reflection_cannot_name_a_recipient() {
    let ds = ["echo", "fixed", "sink", "free", "short-pin"].map(|s| setup(s).unwrap());
    let mut different = 0;
    road(History::Once, ds, 4, 2050, |j, b, s| {
        if j < 7861 {
            assert!(s.iter().all(|f| f.near == 0.))
        }
        // Motion on a shorter pinned termination duplicates *every*
        // incoming sample until a second wave reaches the join.
        if j < 8117 {
            for a in b.iter().skip(1) {
                assert_eq!(b[0].local(), a.local())
            }
        } else if different == 0 && b[0].pointer() != b[2].pointer() {
            different = j
        }
        if j == 7863 {
            assert!(b[0].pointer().x > 1e-5);
            assert_eq!(b[0].recipient(), Motion::default());
            assert!(s[0].pointer_work > 0.);
        }
    });
    assert_eq!(different, 8117);
}

#[test]
fn silence_is_exact_and_the_two_controls_have_distinct_origins() {
    let mut pin = setup("pure").unwrap();
    pin.end = End::Pinned;
    let mut removed = None;
    let mut flip = None;
    let mut away = None;
    let mut seen = false;
    road(
        History::Once,
        [setup("pure").unwrap(), pin],
        4,
        1974,
        |j, b, s| {
            if b[0].recipient_energy() > 0. {
                seen = true
            }
            assert_eq!(b[1].recipient_energy(), 0.);
            assert!(!b[1].reading());
            assert_eq!(s[1].remote.outgoing, 0.);
            if j == 7824 {
                assert!(seen && b[0].quiet() && b[0].line_totals()[0] > 0.);
                assert_eq!(b[0].local(), [0.; 8]);
                assert_eq!(b[0].striker(), 0.);
                removed = Some(b[0].separate(0., 1.).unwrap());
                flip = Some(b[0].separate(-1., 1.).unwrap());
                away = Some(b[0].terminate().unwrap())
            } else if j > 7824 {
                assert_eq!(b[0].recipient(), Motion::default());
                for c in [&mut removed, &mut flip, &mut away] {
                    c.as_mut().unwrap().step().unwrap();
                }
                assert!(removed.as_ref().unwrap().quiet());
                assert_eq!(flip.as_ref().unwrap().pointer().x, -b[0].pointer().x);
                assert_eq!(away.as_ref().unwrap().pointer(), b[0].pointer());
            }
            if j == 7870 {
                assert!(b[0].pointer().x <= -1e-5 && s[0].pointer_work > 0.);
            }
        },
    )
}

#[test]
fn two_distinct_cuts_of_a_bare_road() {
    let mut copies: [Vec<Tether>; 2] = [vec![], vec![]];
    let mut peak = [0f64; 2];
    let mut clear = [0; 2];
    let mut ordinary = [0; 2];
    road(
        History::Bare,
        ["phantom", "duet"].map(|s| setup(s).unwrap()),
        4,
        3072,
        |j, b, _| {
            for i in 0..2 {
                if b[i].reading() && b[i].pointer().x.abs() >= 1e-5 && ordinary[i] == 0 {
                    ordinary[i] = j
                }
                let a = &b[i];
                if j == [7290, 7387][i] {
                    assert!(a.recipient_energy() > 0. && a.line_totals()[0] > 0.);
                    for (l, r) in [(1., 1.), (1., 0.), (0., 1.), (0., 0.)] {
                        let copy = if i == 0 {
                            a.separate(l, r)
                        } else {
                            a.ends_only(l, r)
                        }
                        .unwrap();
                        if i == 1 {
                            assert_eq!(copy.line_totals(), a.line_totals())
                        }
                        copies[i].push(copy)
                    }
                } else if !copies[i].is_empty() {
                    let c = &mut copies[i];
                    for x in c.iter_mut() {
                        x.step().unwrap();
                    }
                    assert_eq!(a.pointer(), c[0].pointer());
                    for y in &c[1..] {
                        assert!(y.pointer().x.abs() < 1e-5)
                    }
                    if a.pointer().x >= 1e-5 && clear[i] == 0 {
                        clear[i] = j
                    }
                    let x = |n: usize| c[n].pointer().x;
                    let defect = x(0) - x(1) - x(2) + x(3);
                    peak[i] = peak[i].max(defect.abs());
                }
            }
        },
    );
    assert_eq!(clear, [7882, 8272]);
    assert_eq!(ordinary, clear);
    assert!(peak.iter().all(|&v| v < 1e-17))
}

#[test]
fn material_limits_and_singular_cuts_fail_closed() {
    let start = aether_harp::Lamp {
        axial: -1. / 32.,
        spin: 0.,
    };
    let mut d = Material::default();
    assert!(Tether::new(start, d, 0, false).is_err());
    d.spans[0].length += 0.001;
    assert!(Tether::new(start, d, 256, false).is_err());
    let mut d = Material {
        receiver: Spring {
            mass: 1.,
            stiffness: 512.,
            grip: 1.,
        },
        ..Material::default()
    };
    let a = Tether::new(start, d, 256, false).unwrap();
    assert!(a.separate(0., 1.).is_err() && a.ends_only(0., 0.).is_err());
    d.receiver.mass = f64::NAN;
    assert!(Tether::new(start, d, 256, false).is_err());
}

#[test]
fn an_exchange_cannot_be_seen_before_one_transit() {
    let d = setup("cross").unwrap();
    let mut sources =
        [History::Bare, History::Late].map(|past| Road::new(nominal(64), past).unwrap());
    let mut original = sources
        .each_ref()
        .map(|r| Tether::new(r.lab.world().lamp(), d, 256, false).unwrap());
    let cut = 7550;
    for j in 1..=cut {
        for (r, a) in sources.iter_mut().zip(&mut original) {
            if j % 4 == 1 {
                a.absorb(&r.step().unwrap(), 64).unwrap()
            }
            a.step().unwrap();
            assert!(!a.reading() || a.pointer().x.abs() < 1e-5)
        }
    }
    assert_eq!([sources[0].first, sources[1].first], [None, Some(1049)]);
    let [mut bare, mut late] = original.clone();
    bare.swap_recipient(&mut late).unwrap();
    assert_eq!(bare.line_totals(), original[0].line_totals());
    assert_eq!(late.line_totals(), original[1].line_totals());
    assert_eq!(bare.recipient(), original[1].recipient());
    assert_eq!(late.recipient(), original[0].recipient());
    assert_eq!(bare.recipient_energy(), original[1].recipient_energy());
    let mut controls = [
        bare.ends_only(1., 0.).unwrap(),
        bare.ends_only(0., 1.).unwrap(),
        bare.ends_only(0., 0.).unwrap(),
    ];
    let mut clear = 0;
    for j in cut + 1..=48 * 256 {
        bare.step().unwrap();
        original[0].step().unwrap();
        if j <= cut + 336 {
            assert_eq!(bare.pointer(), original[0].pointer())
        }
        if j == cut + 337 {
            assert_ne!(bare.pointer(), original[0].pointer())
        }
        if clear == 0 && bare.pointer().x.abs() >= 1e-5 {
            assert!(bare.pointer().x > 0.);
            clear = j
        }
        for a in &mut controls {
            a.step().unwrap();
            assert!(a.pointer().x < 1e-5);
        }
    }
    assert_eq!(clear, 8005)
}
