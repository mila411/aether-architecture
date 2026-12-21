#![forbid(unsafe_code)]
use aether_vane::*;

fn pair(v: &mut Vane, first: usize, wave: Ray) {
    for n in 0..1033 {
        let mut x = QUIET;
        if n == 0 {
            x[first] = wave * 8.;
        }
        if n == 8 {
            x[3 - first] = wave * 8.;
        }
        v.contact(x);
    }
}

fn ask(b: &mut Vane) -> (f64, f64) {
    let mut out = [0.; 2];
    for n in 0..512 {
        let [a, u, v] = b
            .contact(if n == 0 { [H, DARK, DARK] } else { QUIET })
            .light;
        out[0] += a.energy();
        out[1] += u.energy() + v.energy();
    }
    (out[0], out[1])
}

#[test]
fn a_common_question_can_depend_on_the_entire_earlier_answer() {
    let mut a = Vane::new(-1.);
    let mut b = a;
    pair(&mut a, 1, V);
    pair(&mut b, 2, V);
    assert!((a.mouths[1].q - a.mouths[2].q).abs() > 0.5);
    let mut x = H;
    for _ in 0..1024 {
        let l = a.contact([x, DARK, DARK]);
        let r = b.contact([x, DARK, DARK]);
        assert_eq!(l.light[0], r.light[0]);
        assert_eq!(a.mouths[0], b.mouths[0]);
        assert_eq!(a.mouths[1], b.mouths[2]);
        x = phase(V + H * 0.25, l.light[0].energy() + a.mouths[0].q);
    }
}

#[test]
fn isolated_sequential_supplies_do_not_need_a_carrier_reference() {
    let mut a = Vane::new(-1.);
    let mut b = a;
    for n in 0..256 {
        let i = n % 3;
        let mut x = QUIET;
        x[i] = H;
        a.contact(x);
        x[i] = phase(if n % 2 == 0 { V } else { H }, (13 * n) as f64);
        b.contact(x);
        for (u, v) in a.mouths.iter().zip(b.mouths) {
            assert!((u.q - v.q).abs() < 1e-13 && (u.p - v.p).abs() < 1e-13);
        }
    }
    assert_ne!(a.mouths[0].held, b.mouths[0].held);
}

#[test]
fn equal_first_scattering_does_not_fix_the_next_response() {
    let mut a = Vane::new(-1.);
    pair(&mut a, 1, H);
    pair(&mut a, 1, H);
    assert!(a.energy() < 1e-80);
    let mut b = a;
    let [_, p, q] = b.mouths.map(|s| (-2. * s.q).exp());
    for m in &mut b.mouths[1..] {
        m.q = -0.5 * ((p + q) / 2.).ln();
    }
    let (x, y) = (ask(&mut a), ask(&mut b));
    assert!((x.0 - y.0).abs() < 1e-14);
    assert!((a.mouths[0].q - b.mouths[0].q).abs() < 1e-14);
    for _ in 1..64 {
        ask(&mut a);
        ask(&mut b);
    }
    assert!(ask(&mut a).0 < 0.1);
    assert!(ask(&mut b).0 > 0.5);
}

#[test]
fn the_order_operation_can_fail_when_the_weights_saturate() {
    for i in [1, 2] {
        let read = |mut b: Vane, j| {
            pair(&mut b, i, H);
            pair(&mut b, j, V);
            ask(&mut b)
        };
        let a = read(Vane::new(-1.), i);
        let b = read(Vane::new(-1.), 3 - i);
        assert!(a.0 < a.1 && b.0 > b.1);
        let c = read(Vane::saturating(-1., 2.), 3 - i);
        assert!(c.0 < c.1);
        // At fixed weights only the common outlet has identical inputs.
        // The other mouths can hold different phases and round separately.
        let fixed = read(Vane::new(0.), i);
        let exchanged = read(Vane::new(0.), 3 - i);
        assert_eq!(fixed.0, exchanged.0);
        assert!((fixed.1 - exchanged.1).abs() < 1e-13);
    }
}
