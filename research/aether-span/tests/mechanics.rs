#![forbid(unsafe_code)]
use aether_span::{field::*, readout::*, stretch::*, witness::*};

fn energy(x: &Axial, w: &World) -> f64 {
    w.energy() + x.correction(&w.pair) + x.energy()
}

#[test]
fn gradients_of_one_energy_drive_all_three_motions() {
    let mut w = World::new(Pair::new(8, 5., 1e-6, 0.8), 0., 0.);
    let mut x = Axial::new(&w, 3., 0.7);
    for i in 1..16 {
        x.points[i].q = 0.2 * (i as f64).sin();
        w.pair.rule.sites[i].q = (3. * i as f64).cos();
        w.pair.eye.sites[i].q = (4. * i as f64).sin();
    }
    let (mut y, mut z) = (x.clone(), w.clone());
    assert!(y.advance(&mut z, &mut vec![]).unwrap().is_empty());
    for i in 1..16 {
        for axis in 0..3 {
            let displace = |h| {
                let mut a = x.clone();
                let mut b = w.clone();
                match axis {
                    0 => a.points[i].q += h,
                    1 => b.pair.rule.sites[i].q += h,
                    _ => b.pair.eye.sites[i].q += h,
                };
                energy(&a, &b)
            };
            let impulse = [y.points[i].p, z.pair.rule.sites[i].p, z.pair.eye.sites[i].p][axis];
            let force = (displace(-1e-5) - displace(1e-5)) / 2e-5;
            assert!((force - impulse / z.pair.dt).abs() < 1e-7);
        }
    }
}

#[test]
fn torsion_sets_a_resting_axis_in_motion_only_when_coupled() {
    for beta in [0., 0.25] {
        let mut w = World::new(Pair::new(16, 4., 0.01, 0.), 0., 0.);
        w.pair.rule.sites[16].q = 0.9;
        let mut x = Axial::new(&w, 4., beta);
        let start = energy(&x, &w);
        let mut cache = vec![];
        for _ in 0..100 {
            x.advance(&mut w, &mut cache).unwrap();
        }
        assert_eq!(x.energy() > 0., beta > 0.);
        assert!((energy(&x, &w) - start).abs() < 0.002);
    }
}
#[test]
fn abort_when_a_bond_folds() {
    let mut w = World::new(Pair::new(4, 1., 0.125, 0.), 0., 0.);
    let mut x = Axial::new(&w, 1., 0.);
    x.points[4].p = -10.;
    assert_eq!(x.advance(&mut w, &mut vec![]).unwrap_err(), 3);
}
#[test]
fn affine_distortion_and_frozen_material_length() {
    let w = World::new(Pair::new(4, 2., 0.1, 0.), 0., 0.);
    let mut x = Axial::new(&w, 1., 0.);
    for (j, m) in x.points.iter_mut().enumerate() {
        m.q = (j as f64 - 4.) * 0.5
    }
    assert_eq!(x.place(5.25) - x.place(1.75), 1.5 * 3.5);
    let scale = LocalScale(Mark::encode([1.5, 2., x.local_ratio(3)]).unwrap());
    assert_eq!(
        scale.shape(true),
        Some(Shape {
            distance: 2.25,
            width: 3.
        })
    );
    assert_eq!(scale.material(0.), scale.shape(true));
    assert!((scale.material(1.).unwrap().width - 3. * (-0.25_f64).exp()).abs() < 1e-12);
    assert!(LocalScale(Mark([0; 3])).material(1.).is_none());
}

#[test]
fn an_independent_axis_reduces_to_the_original_recording_law() {
    use aether_span::bench::holdout;
    let s = holdout()[71].resample(4., 1. / 16.);
    let mut a = s.paired(s, true, false, false);
    let mut b = a.clone();
    let mut u = Axial::from_line(a.ruler(), 16., 0.);
    let centre = s.half;
    u.points[centre].p = 0.3;
    let mut free = u.clone();
    for _ in 0..s.steps {
        let fixed = a.advance();
        let flexible = b.advance_on(&mut u).unwrap();
        free.free_step(s.dt).unwrap();
        assert_eq!(a.ruler(), b.ruler());
        assert_eq!(a.eyes(), b.eyes());
        assert_eq!(fixed.len(), flexible.len());
        for (x, y) in fixed.iter().zip(flexible) {
            assert_eq!(x.contact.input, y.contact.input);
        }
        assert!((u.points[centre].q - free.points[centre].q).abs() < 1e-11);
    }
    assert_eq!(a.bank().modes, b.bank().modes);
}

#[test]
fn third_polarization_tugs_on_the_line_and_obeys_the_same_energy_law() {
    use aether_span::shared::Instrument;
    let pair = Pair::new(10, 5., 0.001, 0.);
    let mut end = pair.eye.clone();
    end.sites[11].q = 1.;
    let bank = Record::new(&pair, 0.125, 0.);
    let mut z = Instrument::new(pair, end, bank, false);
    let mut axis = Axial::from_line(z.ruler(), 5., 0.6);
    let start = z.energy_on(&axis);
    for _ in 0..100 {
        assert!(z.clear_on(&axis));
        assert!(z.advance_on(&mut axis).unwrap().is_empty());
    }
    assert!(axis.energy() > 0.);
    assert!((z.energy_on(&axis) - start).abs() < 1e-5);
}
