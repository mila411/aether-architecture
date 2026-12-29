#![forbid(unsafe_code)]
use aether_witness::{Catch, Load, Motion, Pointer, Shape, Travel};

#[test]
fn a_turn_can_touch_the_roof_without_paying_for_a_word() {
    // 399²+40²=401². All three lengths are exact binary fractions.
    let roof: f64 = 401. / 16384.;
    for bits in [roof.to_bits() - 1, roof.to_bits(), roof.to_bits() + 1] {
        let mut needle = Pointer::new(Shape {
            mass: 1.,
            stiffness: 1.,
            roof: f64::from_bits(bits),
            ..Shape::open()
        })
        .unwrap();
        needle.phase = Travel::Free;
        needle.motion = Motion {
            x: 399. / 16384.,
            v: 40. / 16384.,
        };
        let e = needle.energy();
        let mut shafts = [0., 0.];
        let t = needle.advance(&mut shafts, 0.125).unwrap();
        if bits > roof.to_bits() {
            assert!(t.impact.is_none());
            assert!(needle.motion.v < 0.)
        } else {
            let impact = t.impact.unwrap();
            assert_eq!(impact.at, Catch::Roof);
            if bits == roof.to_bits() {
                assert_eq!(impact.heat, 0.);
                assert_eq!(impact.offset, 40_f64.atan2(399.));
            } else {
                assert!(impact.heat > 0.)
            }
        }
        assert!((needle.energy() + t.heat - e).abs() < 1e-18)
    }
}
