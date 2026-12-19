//! Helmholtz's two straight filaments as a limiting check for finite
//! columns. Both contours deform in the same unbounded ideal liquid.
use super::{moment, product, ripple, step, Point, TAU};

struct Record {
    gap: f64,
    angle: f64,
    offset: Point,
    max_gap_change: f64,
    area_drift: f64,
}

fn follow(
    n: usize,
    d: f64,
    sign: f64,
    rate: usize,
    duration: usize,
    mut sample: impl FnMut(usize, f64, &Record),
) {
    let mut points = Vec::with_capacity(2 * n);
    for x in [-d / 2., d / 2.] {
        points.extend(ripple(n, 0, 0.).into_iter().map(|[u, v]| [u + x, v]));
    }
    let curls = [2., sign * 2.];
    let area = moment(&points[..n], 0)[0];
    let mut old = [d, 0.];
    let mut trace = Record {
        gap: d,
        angle: 0.,
        offset: [0., 0.],
        max_gap_change: 0.,
        area_drift: 0.,
    };
    for k in 1..=rate * duration {
        step(&mut points, &curls, 1. / rate as f64);
        let [a, b] = [&points[..n], &points[n..]].map(|p| {
            let size = moment(p, 0)[0];
            trace.area_drift = trace.area_drift.max((size / area - 1.).abs());
            moment(p, 1).map(|c| c / size)
        });
        trace.offset = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
        let line = [b[0] - a[0], b[1] - a[1]];
        trace.gap = line[0].hypot(line[1]);
        trace.max_gap_change = trace.max_gap_change.max((trace.gap - d).abs());
        let [real, imag] = product([old[0], -old[1]], line);
        trace.angle += imag.atan2(real);
        old = line;
        if k % rate == 0 {
            sample(k / rate, curls[0] * area, &trace);
        }
    }
}

pub(super) fn experiment() {
    println!("vertices,steps_per_unit,start_gap,right_sign,time,gap,max_gap_change,angle,mid_x,mid_y,mean_omega,mean_vy,filament_omega,filament_vy,max_area_drift");
    for n in [32, 64] {
        for d in [4., 6., 8., 12.] {
            for sign in [1., -1.] {
                let rate = 16;
                let duration = if n == 32 && d == 6. { 120 } else { 10 };
                follow(n, d, sign, rate, duration, |time, circulation, r| {
                    if time > 10 && time % 10 != 0 {
                        return;
                    }
                    // The zero-radius comparison uses the *polygon's* circulation.
                    let unit = circulation / (TAU * d);
                    let angular = (1. + sign) * unit / d;
                    let speed = (1. - sign) * unit / 2.;
                    let t = time as f64;
                    println!("{n},{rate},{d},{sign},{time},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{angular:.8},{speed:.8},{:.2e}",r.gap,r.max_gap_change,r.angle,r.offset[0],r.offset[1],r.angle/t,r.offset[1]/t,r.area_drift);
                });
            }
        }
    }
}

#[test]
fn equal_and_opposite_columns_translate_instead_of_orbiting() {
    for sign in [-1., 1.] {
        follow(24, 8., sign, 12, 3, |time, gamma, r| {
            let unit = gamma / (TAU * 8.);
            assert!((r.offset[1] / time as f64 - (1. - sign) * unit / 2.).abs() < 0.001);
            assert!((r.angle / time as f64 - (1. + sign) * unit / 8.).abs() < 0.001);
            assert!(r.max_gap_change < 0.01);
            assert!(r.area_drift < 0.001);
        });
    }
}
