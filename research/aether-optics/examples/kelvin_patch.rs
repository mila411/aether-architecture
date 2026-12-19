//! Historical control. An infinite vortex column in an unbounded ideal
//! liquid. No elastic lattice, oscillator, fitted period or optical law.
//! See docs/notes/MATTER.md for the sign convention and the small-amplitude limit.
#[path = "kelvin/pair.rs"]
mod pair;
use std::f64::consts::TAU;
type Point = [f64; 2];

fn ripple(n: usize, order: usize, amplitude: f64) -> Vec<Point> {
    (0..n)
        .map(|i| {
            let angle = TAU * i as f64 / n as f64;
            let r = 1. + amplitude * (order as f64 * angle).cos();
            [r * angle.cos(), r * angle.sin()]
        })
        .collect()
}

fn edges(p: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    p.iter().copied().zip(p.iter().cycle().skip(1).copied())
}

// Primitive of log(sqrt(s² + h²)). The singularity on the two edges
// meeting a vertex is integrable. No core softening length is needed.
fn primitive(s: f64, h: f64) -> f64 {
    if s == 0. {
        return 0.;
    }
    s * (0.5 * (s * s + h * h).ln() - 1.) + h * s.atan2(h)
}

// Equal sampling counts per polygon. All contours contribute to the
// velocity at every vertex. Never close an edge across two polygons.
fn flow(points: &[Point], curls: &[f64]) -> Vec<Point> {
    let mut velocity = vec![[0.; 2]; points.len()];
    let count = points.len() / curls.len();
    assert_eq!(points.len(), count * curls.len());
    for (boundary, &curl) in points.chunks_exact(count).zip(curls) {
        for ([a, b], [x, y]) in edges(boundary) {
            let length = (x - a).hypot(y - b);
            let (tx, ty) = ((x - a) / length, (y - b) / length);
            for (&[px, py], v) in points.iter().zip(&mut velocity) {
                let s = tx * (a - px) + ty * (b - py);
                let h = (tx * (b - py) - ty * (a - px)).abs();
                let integral = primitive(s + length, h) - primitive(s, h);
                v[0] -= curl / TAU * integral * tx;
                v[1] -= curl / TAU * integral * ty;
            }
        }
    }
    velocity
}

fn step(points: &mut [Point], curls: &[f64], dt: f64) {
    let stage = |v: &[Point], t: f64| {
        let displaced: Vec<_> = points
            .iter()
            .zip(v)
            .map(|(p, d)| [p[0] + t * d[0], p[1] + t * d[1]])
            .collect();
        flow(&displaced, curls)
    };
    let a = flow(points, curls);
    let b = stage(&a, dt / 2.);
    let c = stage(&b, dt / 2.);
    let d = stage(&c, dt);
    for (i, p) in points.iter_mut().enumerate() {
        for (j, coordinate) in p.iter_mut().enumerate() {
            *coordinate += dt / 6. * (a[i][j] + 2. * (b[i][j] + c[i][j]) + d[i][j]);
        }
    }
}

fn product([x, y]: Point, [u, v]: Point) -> Point {
    [x * u - y * v, x * v + y * u]
}

// Integral of (x + iy)^m over the patch, integrating the triangles from
// the origin exactly. This follows the shape, not the labels on the fluid.
fn moment(points: &[Point], m: usize) -> Point {
    let mut z = [0.; 2];
    for (a, b) in edges(points) {
        let weight = (a[0] * b[1] - a[1] * b[0]) / ((m + 1) * (m + 2)) as f64;
        for k in 0..=m {
            let mut term = [weight, 0.];
            for i in 0..m {
                term = product(term, if i < k { a } else { b });
            }
            z[0] += term[0];
            z[1] += term[1];
        }
    }
    z
}

fn observe(n: usize, m: usize, curl: f64, amplitude: f64, steps: usize) -> (f64, f64, f64) {
    let mut points = ripple(n, m, amplitude);
    let area = moment(&points, 0)[0];
    let mut old = moment(&points, m);
    let start = old[0].hypot(old[1]);
    let mut angle = 0.;
    let mut drift = 0_f64;
    for _ in 0..steps {
        step(&mut points, &[curl], TAU / steps as f64);
        let next = moment(&points, m);
        let [real, imag] = product([old[0], -old[1]], next);
        angle += imag.atan2(real);
        old = next;
        drift = drift.max((moment(&points, 0)[0] / area - 1.).abs());
    }
    (angle / TAU, old[0].hypot(old[1]) / start, drift)
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("pair") {
        return pair::experiment();
    }
    println!("vertices,steps,mode,curl,ripple,measured_rate,small_signal_rate,amplitude_ratio,max_relative_area_drift");
    for (m, curl, epsilon) in [
        (2, 0., 0.01),
        (1, 2., 0.01),
        (2, 2., 0.01),
        (3, 2., 0.01),
        (4, 2., 0.01),
        (3, -2., 0.01),
        (2, 2., 0.1),
    ] {
        for n in [48, 96] {
            let steps = 128;
            let (rate, ratio, drift) = observe(n, m, curl, epsilon, steps);
            let reference = (m - 1) as f64 * curl / 2.;
            println!(
                "{n},{steps},{m},{curl},{epsilon},{rate:.7},{reference},{ratio:.7},{drift:.3e}"
            );
        }
    }
}

#[test]
fn the_boundary_clock_is_driven_by_the_liquid() {
    assert_eq!(observe(24, 2, 0., 0.01, 8), (0., 1., 0.));
    for (order, curl, expected) in [(2, 2., 1.), (3, -2., -2.)] {
        let (rate, ratio, drift) = observe(32, order, curl, 0.01, 64);
        assert!((rate - expected).abs() < 0.08, "{rate}");
        assert!((ratio - 1.).abs() < 0.005);
        assert!(drift < 1e-5);
    }
}
