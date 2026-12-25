use aether_swell::{
    crossing::power,
    fork::{at, peaks, Origin::*, AMPLITUDE},
    rack::{Beam, Rack, Track},
};
#[test]
fn two_actual_emissions_and_two_paths_give_the_same_entire_input() {
    for d in [0., 0.5, 1.31, 1.32, 1.5, 4., 6.] {
        let track = Track::new(Beam::Sum, Rack::Teeth, 0.3, 0.54, d).unwrap();
        let mut integral = [0.; 4];
        for j in -1600..3200 {
            let t = f64::from(j) / 80.;
            let a = at(Split, d, t).unwrap();
            let b = at(Independent, d, t).unwrap();
            let f = at(Reversed, d, t).unwrap();
            assert_eq!(a.arms, b.arms);
            assert_eq!(a.ports, b.ports);
            assert_eq!(a.ports, [f.ports[1], f.ports[0]]);
            assert!(a.ports[0] > 0.);
            assert!((a.ports[0] - track.profile(t)).abs() < 1e-15);
            for (sum, p) in integral
                .iter_mut()
                .zip([a.sources, b.sources, a.arms, a.ports])
            {
                *sum += power(p) / 80.;
            }
        }
        for s in integral {
            assert!((s - 4. * AMPLITUDE.powi(2) / 3.).abs() < 1e-12)
        }
        let tops = peaks(d).unwrap();
        assert_eq!(tops.len(), if d <= 1.31 { 1 } else { 2 });
        for x in tops {
            let read = |x| at(Split, d, x).unwrap().ports[0];
            assert!(read(x) > read(x + 0.001) && read(x) > read(x - 0.001));
        }
    }
}
