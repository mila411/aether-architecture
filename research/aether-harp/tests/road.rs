#![forbid(unsafe_code)]
//! Run the previous road and its replacement side by side. A face tap in
//! Coil and a launch-port tap in Harp are at different places, so the
//! comparisons between models use zero taps.
use aether_coil::{self as old, Coil};
use aether_harp::{Harp, Instrument, Setup, Spring, Sum, Vector, C};
use std::f64::consts::TAU;

fn coil(s: Setup, drag: f64) -> Coil {
    assert_eq!(s.tap, 0.);
    Coil::new(old::Setup {
        n: s.n,
        arms: s.arms,
        geometry: old::Geometry::Free,
        masses: [s.mass; 2],
        dose: s.dose,
        footprint: s
            .bias
            .map_or(old::Footprint::Sampled, |bias| old::Footprint::Paired {
                bias,
            }),
        opening: s
            .gap
            .map(|(clearance, edge)| old::Opening { clearance, edge }),
        threshold: s.load.yield_speed,
        drag,
        taps: [0.; 2],
    })
    .unwrap()
}

fn same_optics(a: &old::Reading, b: &aether_harp::Reading) {
    assert_eq!(a.incoming, b.incident);
    assert_eq!(a.transverse, b.across);
    assert!(b.received.is_empty());
    for i in 0..2 {
        assert_eq!(
            a.missed[i].iter().copied().collect::<Sum>().get(),
            b.missed[i]
        );
    }
}

fn same_section(a: &Coil, b: &Harp) {
    let (x, y) = (a.inventory(), b.inventory());
    assert_eq!(x.in_faces, y.in_faces);
    assert_eq!(x.in_bends, y.in_bends);
    assert_eq!(x.in_arms, y.in_arms);
    assert_eq!(x.crossing, y.crossing);
    assert_eq!(x.width, y.width);
    assert_eq!(x.slip, y.slip);
    assert_eq!(x.kinetic, y.kinetic);
    assert_eq!(x.axial, y.axial);
    assert_eq!(x.optical_p.x, y.optical_p.x);
    assert_eq!(x.optical_p.z, y.optical_p.z);
    for i in 0..2 {
        assert_eq!(x.steering[i].x, y.steering[i].x);
        assert_eq!(x.steering[i].z, y.steering[i].z);
        assert_eq!(x.bend_p[i].x, y.bend_p[i].x);
        assert_eq!(x.bend_p[i].z, y.bend_p[i].z);
        let (r, l) = a.skins()[i].waves();
        let (p, q) = b.skins()[i].waves();
        assert!(r
            .iter()
            .chain(l)
            .map(|v| v.to_bits())
            .eq(p.iter().chain(q).map(|v| v.to_bits())));
    }
    assert_eq!(y.receiver, 0.);
    assert!((y.energy() - b.setup().price()).abs() < 1e-13);
    assert!(y.momentum().peak() < 1e-13);
}

#[test]
fn disconnected_receiver_preserves_the_unloaded_road_at_every_section() {
    for mut s in [
        Setup::default(),
        Setup {
            n: 16,
            arms: [8., 12.],
            gap: None,
            bias: Some(-0.03125),
            ..Setup::default()
        },
    ] {
        s.load.gear = 0.;
        let mut a = coil(s, 0.);
        let mut b = Harp::new(s).unwrap();
        same_section(&a, &b);
        for _ in 0..24 * s.n {
            let old = a.step().unwrap();
            let new = b.step().unwrap();
            same_optics(&old, &new);
            assert!(old.band.iter().all(|&(j, w)| j == 0. && w == 0.));
            assert!(new.cells.iter().all(|x| x.j == 0. && x.drive == 0.));
            same_section(&a, &b);
        }
        assert!(a.inventory().skin() > 0.);
        assert_eq!(b.inventory().light() == 0., s.gap.is_some());
    }
}

fn harmonic(period: f64) -> Setup {
    Setup {
        load: Instrument {
            spring: Spring::Harmonic {
                omega: TAU / period,
            },
            ..Instrument::default()
        },
        ..Setup::default()
    }
}

#[test]
fn after_extinction_the_second_push_can_pay_or_recover_energy() {
    let s = harmonic(8.);
    let mut sink = coil(s, 96.);
    let mut receivers = [s, harmonic(16.)].map(|s| Harp::new(s).unwrap());
    let mut extracted = [Sum::default(); 2];
    let mut net = [[Sum::default(); 2]; 2];
    let mut after = [[0.; 2]; 2];
    let mut last_escape = None;
    let mut active = [false; 3];
    let mut starts: [Vec<usize>; 3] = Default::default();
    // Use fixed laboratory cuts for the two encounters and check that
    // there are no other drives hidden inside the comparison windows.
    for tick in 0..24 * s.n {
        let window = usize::from(tick >= 16 * s.n);
        let start = (12 + 8 * window) * s.n;
        let contact = (start..start + s.n).contains(&tick);
        let old = sink.step().unwrap();
        if old.missed.iter().any(|v| !v.is_empty()) {
            last_escape = Some(tick);
        }
        let mut pressed = [false; 3];
        for (_, w) in &old.band {
            pressed[0] |= *w > 0.;
            assert!(*w >= 0. && (*w == 0. || contact));
            extracted[window].add(*w);
        }
        for (i, b) in receivers.iter_mut().enumerate() {
            let r = b.step().unwrap();
            same_optics(&old, &r);
            for x in &r.cells {
                pressed[i + 1] |= x.gain != 0.;
                assert!(x.gain == 0. || contact);
                assert!(!x.unresolved);
                // Coil's old band already includes its width.
                net[i][window].add(x.work / s.n as f64);
            }
            if [11, 16, 24].map(|t| t * s.n).contains(&(tick + 1)) {
                let v = b.inventory();
                assert_eq!(v.light(), 0.);
                assert!(v.skin() > 0. && v.guides() > 0.);
                assert!((v.energy() - s.price()).abs() < 1e-13);
                assert!(v.momentum().peak() < 1e-13);
                if tick + 1 == 11 * s.n {
                    assert_eq!(v.receiver, 0.);
                } else {
                    after[i][window] = v.receiver;
                }
            }
        }
        for i in 0..3 {
            if pressed[i] && !active[i] {
                starts[i].push(tick);
            }
        }
        active = pressed;
    }
    let last = last_escape.unwrap();
    for ticks in &starts {
        assert_eq!(ticks.len(), 2);
        assert!(last < ticks[0] && ticks[0] < 16 * s.n && ticks[1] > 16 * s.n);
    }
    println!("Last escaped plane on tick {last}, first ticks {starts:?}");
    let old = extracted.map(Sum::get);
    // The independently sampled spot can vary by a few ulps across libm implementations.
    assert!((7.6e-4..7.7e-4).contains(&old[0]));
    assert!((old[0] - old[1]).abs() < 1e-15);
    let work = net.map(|x| x.map(Sum::get));
    for i in 0..2 {
        let [first, second] = work[i];
        assert!((2e-6..3e-6).contains(&first));
        assert!((after[i][0] - first).abs() < 1e-15);
        assert!((after[i][1] - first - second).abs() < 1e-15);
        assert!(after[i][1] > 0.);
    }
    println!("Coil extracted {old:?}, Harp net {work:?}, held {after:?}");
    assert!(work[0][1] > 0. && work[1][1] < 0.);
    assert!(after[0][1] > 3. * after[0][0]);
    assert!(after[1][1] < 0.01 * after[1][0]);
}

#[test]
fn only_free_flight_can_be_collected_and_the_collector_takes_its_momentum() {
    let s = Setup {
        n: 32,
        ..Setup::default()
    };
    let mut b = Harp::new(s).unwrap();
    assert!(b.collect().is_err());
    // Cuts in quarters of model time, covering both arms and both
    // directions of travel across the moving span.
    let mut tick = 0;
    for (quarter, direction) in [
        (4, -Vector::Z),
        (7, Vector::default()),
        (9, Vector::X),
        (20, Vector::Z),
        (25, -Vector::X),
        (36, -Vector::Z),
    ] {
        while tick < quarter * s.n / 4 {
            b.step().unwrap();
            tick += 1;
        }
        let mut branch = b.clone();
        let before = branch.inventory();
        if quarter == 7 {
            assert!(before.in_bends > 0. && before.in_arms > 0.);
            assert!(branch.collect().is_err());
            assert_eq!(before.energy(), branch.inventory().energy());
            continue;
        }
        let (e, p) = branch.collect().unwrap();
        assert!(e > 0.);
        assert_eq!(e, before.light());
        assert_eq!(p, direction * (e / C));
        assert!(branch.collect().is_err());
        for _ in 0..8 * s.n {
            let r = branch.step().unwrap();
            assert_eq!(r.incident, [0.; 2]);
            assert!(r.received.is_empty());
        }
        let v = branch.inventory();
        assert_eq!(v.light(), 0.);
        // At t=9 the third face has already acted. Taking the last
        // remaining light then cannot prevent its later dark response.
        assert_eq!(v.receiver > 0., quarter == 36);
        assert!(v.skin() > 0.);
        assert!((v.energy() + e - s.price()).abs() < 1e-13);
        assert!((v.momentum() + p).peak() < 1e-13);
    }
}

#[test]
fn reversing_the_gear_reverses_the_pairs_but_preserves_the_reaction() {
    let mut s = harmonic(16.);
    s.n = 32;
    let mut a = Harp::new(s).unwrap();
    s.load.gear = -s.load.gear;
    let mut b = Harp::new(s).unwrap();
    let mut nonzero = false;
    for _ in 0..24 * s.n {
        let (left, right) = (a.step().unwrap(), b.step().unwrap());
        for (x, y) in left.cells.iter().zip(&right.cells) {
            nonzero |= x.drive != 0.;
            assert_eq!(x.drive, -y.drive);
            assert_eq!(x.j, y.j);
            assert_eq!(x.work, y.work);
        }
        for (x, y) in a.pairs().iter().zip(b.pairs()) {
            assert_eq!(x.q, -y.q);
            assert_eq!(x.p, -y.p);
        }
    }
    assert!(nonzero);
    assert_eq!(a.receiver_energy(), b.receiver_energy());
}
