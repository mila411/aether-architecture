#![forbid(unsafe_code)]
use aether_span::{bench::*, field::*, readout::*, witness::*};
use std::f64::consts::PI;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} != {b}");
}

#[test]
fn gate_rejects_a_tie_and_a_neighbour_already_over_the_ridge() {
    let mut line = Line::new(4, 2., true);
    let old = [0.; 9];
    line.sites[3].q = -PI;
    assert_eq!(births(&old, &line.sites), [3]);
    line.sites[4].q = PI;
    assert!(births(&old, &line.sites).is_empty());
    line.sites[4].q = 0.;
    let mut recent = old;
    recent[2] = PI;
    assert!(births(&recent, &line.sites).is_empty());
    let a = islands(&line);
    assert_eq!(a.count, 1);
    close(a.left, 3.);
    close(a.right, 3.);
    line.sites[6].q = 4.;
    assert_eq!(births(&old, &line.sites), [3, 6]);
    assert!(islands(&line).shape(3, 1.).is_none());
}

#[test]
fn a_quiet_sample_before_a_crossing_is_not_a_blank() {
    let mut a = Pair::new(4, 1., 0.1, 0.);
    a.rule.sites[3].q = PI - 0.001;
    a.rule.sites[3].p = 1.;
    assert!(a.margin() < 0.);
    a.step();
    assert!(a.rule.sites[3].q > PI);
    assert_eq!(a.rule.sites[0], Motion::default());
}

#[test]
fn the_record_rotates_and_can_return_energy() {
    let a = Pair::new(8, 4., 0.02, 0.);
    let mut b = Record::new(&a, 0.125, 0.);
    let mark = Mark([1, 4000, 61000]);
    let mut m = Motion { q: 4., p: 1. };
    assert_eq!(b.read(8).mark, None);
    let paid = b.write(8, &mut m, mark);
    assert!(paid > 0.);
    close(paid, b.energy());
    assert_eq!(b.read(8).mark, Some(mark));
    b.angle *= -1.;
    close(b.write(8, &mut m, mark), -paid);
    close(b.energy(), 0.);
    close(m.p, 1.);
}

#[test]
fn a_coincidence_updates_the_sum_but_leaves_the_difference_alone() {
    let a = Pair::new(4, 4., 0.02, 0.);
    let m = Some(Mark([8487, 691, 4260]));
    for second in [2., -1., 0., -2.] {
        let mut x = Motion { p: 2., q: 0. };
        let mut y = Motion { p: second, q: 0. };
        let mut r = Record::new(&a, 0.3, 0.);
        let mut reverse = r.clone();
        let (mut u, mut v) = (x, y);
        let c = r.coincide(4, &mut x, &mut y, m);
        reverse.coincide(4, &mut v, &mut u, m);
        assert_eq!((x, y), (u, v));
        assert_eq!(r.modes, reverse.modes);
        close(x.p - y.p, 2. - second);
        close(r.energy(), c.paid);
        close(
            r.energy() + 0.5 * (x.p * x.p + y.p * y.p),
            2. + second * second / 2.,
        );
        if second == -2. {
            assert_eq!(c.paid, 0.);
            assert_eq!(r.read(4).mark, None);
        }
    }
}
#[test]
fn one_direction_survives_loss_at_a_different_site() {
    let a = Pair::new(12, 4., 0.002, 0.);
    let mut z = Record::new(&a, 0.125, 0.);
    z.drag = 1.5;
    let m = Mark([7801, 263, 3001]);
    let mut b = Motion { q: 4., p: -2. };
    let paid = z.write(8, &mut b, m);
    for _ in 0..700 {
        z.step(a.dt);
    }
    assert!(z.heat > 0.);
    assert!((z.energy() + z.heat - paid).abs() < 3e-7);
    assert_eq!(z.read(11).mark, Some(m));
    assert!(z.erase() > 0.);
    assert_eq!(z.read(8).mark, None);
}
#[test]
fn inconsistent_components_cannot_supply_a_mark() {
    let mut v = [Motion::default(); 4];
    v[0].q = 1.;
    v[1].p = 1.;
    let e = decode(v);
    assert!(e.scatter > 0.5 && e.mark.is_none());
}
