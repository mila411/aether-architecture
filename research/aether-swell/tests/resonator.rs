use aether_swell::{
    crossing::power,
    resonator::{extrema, Contact, Port::*},
};
fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 3e-12, "{x} {y}")
}
#[test]
fn positive_light_can_buy_exactly_zero_additional_work_or_less() {
    let bare = Contact::new(1., 0., 0.).unwrap().budget(None).unwrap();
    let c = 31. / 12.;
    let added = Contact::new(0., c, c).unwrap().budget(None).unwrap();
    let both = Contact::new(1., c, c).unwrap().budget(None).unwrap();
    println!("alone {bare:?} additional {added:?} together {both:?}");
    close(bare.input, 61. / 182.);
    close(bare.through, 19. / 130.);
    close(added.through, 2. * c * c / 630.);
    close(bare.through, both.through);
    close(
        both.input - bare.input,
        2. * c * c / 30. + 2. * c * 43. / 2520.,
    );
    assert!(both.side > bare.side + added.side);
    for n in [1., 2., -1., 31. / 12., 3.] {
        let sum = Contact::new(1., n, n).unwrap().budget(None).unwrap();
        close(
            sum.through - bare.through,
            (2. * n * n - n * 31. / 6.) / 630.,
        );
    }
}
#[test]
fn certified_extrema_survive_the_absence_of_any_dark_interval() {
    for (n, peaks) in [(12, 1), (24, 2), (31, 2), (36, 2)] {
        for (port, count) in [(Input, peaks), (Through, 3)] {
            let points = extrema(n, port).unwrap();
            if n == 31 {
                println!("{port:?} {points:?}")
            }
            assert_eq!(points.iter().filter(|p| p.maximum).count(), count);
            assert!(points.iter().all(|p| p.power > 0.));
            assert!(points
                .windows(2)
                .all(|a| a[0].age < a[1].age && a[0].maximum != a[1].maximum));
        }
    }
    for n in 1..=48 {
        for p in [Input, Through] {
            let _ = extrema(n, p);
        }
    }
    assert!(extrema(0, Through).is_err());
}

#[test]
fn closed_and_loaded_ports_agree_with_independent_spatial_integration() {
    let c = 31. / 12.;
    let line = Contact::new(1., c, c).unwrap();
    let n = 16384;
    let mut sum = [0.; 4];
    for j in 0..=n {
        let t = f64::from(j) * 20. / f64::from(n);
        let f = line.at(t).unwrap();
        let closed = line.closed_through(t).unwrap();
        let w = if j == 0 || j == n {
            1.
        } else if j % 2 == 1 {
            4.
        } else {
            2.
        };
        for (s, x) in sum.iter_mut().zip([f.input, closed, f.through, f.side]) {
            *s += w * power(x) * 20. / (3. * f64::from(n));
        }
        if j % 64 == 0 {
            let b = line.budget(Some(t)).unwrap();
            close(b.input, b.held + b.through + b.side);
        }
    }
    let b = line.budget(None).unwrap();
    for (x, y) in sum.into_iter().zip([b.input, b.input, b.through, b.side]) {
        assert!((x - y).abs() < 2e-9, "{x} {y}")
    }
}
