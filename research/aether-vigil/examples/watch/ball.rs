//! Can the positive fragment outlive the test strings? Cover local motion
//! by balls about finite suffixes. No such suffix lives in the observer.
//! This is a floating-point enclosure experiment, not an interval proof.
use aether_vigil::*;
const LIMIT: usize = 96;
const PAD: f64 = 1e-13;
fn distance(a: Motion, b: Motion) -> f64 {
    ((a.near + -b.near).energy() + (a.far + -b.far).energy()).sqrt()
}
/// Norm of each power of the linear two-site map. The common turn is an
/// isometry commuting with the real part, so only a 2 x 2 matrix remains.
fn norms(m: Material) -> [f64; LIMIT + 1] {
    let a = (1. - m.inlet).sqrt();
    let b = (1. - m.aperture).sqrt();
    let s = m.exchange.sqrt();
    let c = (1. - m.exchange).sqrt();
    let (mut x, mut y, mut u, mut v) = (1., 0., 0., 1.);
    let mut bounds = [1.; LIMIT + 1];
    for n in bounds.iter_mut().skip(1) {
        (x, y, u, v) = (
            a * c * x + s * u,
            a * c * y + s * v,
            b * (c * u - a * s * x),
            b * (c * v - a * s * y),
        );
        let (p, q, r) = (x * x + u * u, y * y + v * v, x * y + u * v);
        *n = ((p + q + (p - q).hypot(2. * r)) * 0.5).sqrt() + PAD;
    }
    bounds
}
struct Audit {
    m: Material,
    lo: usize,
    hi: usize,
    k: usize,
    radius: f64,
    norms: [f64; LIMIT + 1],
    nodes: usize,
    edges: usize,
    escape: usize,
    uncertain: usize,
    bad: usize,
    max_ratio: f64,
    margin: f64,
    worst: f64,
}
fn advance(seed: Witness, ray: Ray, n: usize) -> Witness {
    let mut w = seed;
    w.contact(ray);
    for _ in 1..n {
        w.contact(DARK);
    }
    w
}
impl Audit {
    /// Arrival i does not reach the next letter before contact lo+1.
    /// Require a dark separator by lo and no further light in *any* darkness.
    fn check(&mut self, mut w: Witness, tail: Option<Witness>, axis: Ray, previous: Ray) {
        self.nodes += 1;
        let m = self.m;
        let want = if previous == axis || previous == DARK {
            0.
        } else if axis == V {
            1.
        } else {
            -1.
        };
        let mut direct = 0;
        let mut last = 0;
        let mut lit = 0;
        let mut need = 0;
        let mut certain = (0, 0, 0);
        let mut possible = (0, 0);
        let mut safe = true;
        let mut d = if tail.is_some() { self.radius } else { 0. };
        let mut error = [0.; LIMIT + 1];
        for i in 1..=LIMIT {
            let input = if i == 1 { axis } else { DARK };
            let x = w.motion.near.mix(input, m.inlet).0;
            let amp = x.energy().max(w.motion.far.energy()).sqrt() + d;
            let o = w.contact(input);
            // The correction to the common turn has derivative norm <= 6 |g| R^2.
            // Propagate individual perturbations through powers of the linear map.
            let g = m.twist.abs() * amp * amp;
            error[i] = 6. * g * d + PAD;
            let linear = self.norms[i] * if tail.is_some() { self.radius } else { 0. };
            let duhamel = linear
                + self.norms[..i]
                    .iter()
                    .zip(error[1..=i].iter().rev())
                    .map(|(a, b)| a * b)
                    .sum::<f64>();
            // Use the direct derivative bound 1 + 4 |g| R^2 as well.
            d = duhamel.min(self.norms[1] * (1. + 4. * g) * d + PAD) + PAD;
            if let Some(short) = tail {
                if (self.lo..=self.hi).contains(&i) {
                    self.edges += 1;
                    let delta = distance(w.motion, advance(short, axis, i).motion);
                    let ratio = (delta + d + PAD) / self.radius;
                    self.max_ratio = self.max_ratio.max(ratio);
                    if ratio >= 1. {
                        self.escape += 1;
                    }
                }
            }
            let tap_error = d * (m.aperture / (1. - m.aperture)).sqrt() + PAD;
            let spread = tap_error * (2. * o.tap.energy().sqrt() + tap_error) + PAD;
            self.worst = self.worst.max(spread);
            let p = o.tap.circular().pressure();
            if o.arm() != 0 {
                if o.arm() != last {
                    lit += 1;
                }
                if f64::from(o.arm()) != want || i >= self.lo {
                    direct += 1;
                }
            }
            last = o.arm();
            let forbidden = if want == 0. || i >= self.lo {
                p.abs()
            } else {
                -p * want
            };
            self.margin = self.margin.min(m.floor - forbidden - spread);
            if forbidden + spread >= m.floor {
                safe = false;
            }
            if want != 0. {
                if p * want + spread >= m.floor {
                    if possible.0 == 0 {
                        possible.0 = i;
                    }
                    possible.1 = i;
                }
                if p * want - spread > m.floor {
                    if certain.0 == 0 {
                        certain.0 = i;
                    }
                    certain.1 = i;
                    certain.2 += 1;
                }
            }
            // A passive dark continuation can never increase the energy available.
            if i >= self.hi && (w.motion.energy().sqrt() + d).powi(2) * m.aperture + PAD < m.floor {
                break;
            }
            if i == LIMIT {
                safe = false;
            }
        }
        if want != 0. {
            need = 1;
            // Even a free choice at each uncertain edge leaves exactly one run.
            safe &= certain.0 != 0
                && certain.0 + certain.2 == certain.1 + 1
                && possible.0 + 1 >= certain.0
                && possible.1 <= certain.1 + 1;
        }
        self.bad += usize::from(direct > 0 || lit != need);
        self.uncertain += usize::from(!safe);
    }
}
fn examine(lo: usize, hi: usize, k: u32, radius: f64) {
    let m = Material::default();
    let mut a = Audit {
        m,
        lo,
        hi,
        k: k as usize,
        radius,
        norms: norms(m),
        nodes: 0,
        edges: 0,
        escape: 0,
        uncertain: 0,
        bad: 0,
        max_ratio: 0.,
        margin: m.floor,
        worst: 0.,
    };
    let mut failure = String::from("none");
    let arity = 2 * (hi - lo + 1);
    let mut nodes = vec![(Witness::default(), DARK)];
    for depth in 0..=k {
        let mut next = vec![];
        for (idx, &(w, prev)) in nodes.iter().enumerate() {
            let drop_first = if depth == k {
                // Keep the last k-1 symbols. A node is in lexicographic order.
                Some(previous_center(idx % arity.pow(k - 1), lo, hi, a.k - 1))
            } else {
                None
            };
            for x in [H, V] {
                let before = a.bad;
                a.check(w, drop_first, x, prev);
                if a.bad != before && failure == "none" {
                    failure.clear();
                    let span = hi - lo + 1;
                    for j in (0..depth).rev() {
                        let d = idx / arity.pow(j) % arity;
                        failure.push(if d < span { 'H' } else { 'V' });
                        failure.push_str(&(lo + d % span).to_string());
                    }
                    failure.push(if x == H { 'H' } else { 'V' });
                }
                if depth < k {
                    for delay in lo..=hi {
                        next.push((advance(w, x, delay), x));
                    }
                }
            }
        }
        nodes = next;
    }
    let closed = a.escape == 0 && a.uncertain == 0 && a.bad == 0;
    println!(
        "{lo},{hi},{k},{radius:.6e},{},{},{},{},{},{:.10e},{:.10e},{:.10e},{closed},{failure}",
        a.nodes, a.edges, a.escape, a.uncertain, a.bad, a.max_ratio, a.margin, a.worst
    );
}
fn previous_center(idx: usize, lo: usize, hi: usize, len: usize) -> Witness {
    let mut body = Witness::default();
    let span = hi - lo + 1;
    for p in (0..len).rev() {
        let digit = idx / (2 * span).pow(p as u32) % (2 * span);
        body = advance(body, if digit < span { H } else { V }, lo + digit % span);
    }
    body
}
pub fn cover() {
    println!("shortest,longest,depth,radius,tests,edges,open_edges,uncertain,bad_centers,max_ratio,margin,spread,closed,first_bad");
    for (lo, hi, k, r) in [
        (36, 36, 4, 0.0006),
        (36, 36, 6, 0.00005),
        (35, 37, 4, 0.0006),
        (35, 37, 4, 0.00085),
        (35, 37, 5, 0.00025),
        (35, 38, 4, 0.00085),
        (34, 37, 4, 0.001),
        (35, 39, 4, 0.00085),
        (36, 37, 5, 0.00016),
        (34, 38, 4, 0.0006),
        (33, 39, 3, 0.002),
        (24, 24, 4, 0.0006),
    ] {
        examine(lo, hi, k, r);
    }
}
pub fn edges() {
    println!("case,t,axis,pressure,margin,arm,energy,left");
    for (case, input) in [
        (
            "inside",
            &[(1, H), (36, H), (71, H), (109, H), (144, V)][..],
        ),
        ("short", &[(1, H), (35, H), (69, H), (107, H), (141, V)][..]),
        ("long", &[(1, H), (36, H), (75, V)][..]),
        ("inverse", &[(1, H), (25, V)][..]),
        ("pair", &[(1, H), (35, V)][..]),
    ] {
        let mut w = Witness::default();
        for t in 1..=320 {
            let ray = input.iter().find(|(j, _)| *j == t).map_or(DARK, |v| v.1);
            let axis = if ray == H {
                "h"
            } else if ray == V {
                "v"
            } else {
                "dark"
            };
            let o = w.contact(ray);
            let p = o.tap.circular().pressure();
            println!(
                "{case},{t},{axis},{p:.12e},{:.12e},{},{:.12e},{:.12e}",
                p.abs() - FLOOR,
                o.arm(),
                o.report.energy(),
                w.motion.energy()
            );
        }
        assert!(w.motion.energy() < FLOOR);
    }
}
