//! Signed crossings of polygonal curves in Euclidean space. The input is
//! geometry only, never a code for the intended knot or tube identity.
use super::math::{edges, sub, V};

const VIEWS: [[f64; 2]; 5] = [
    [0.17421, 0.43751],
    [-0.68123, 1.14913],
    [1.58671, -0.25347],
    [-1.81923, -1.32237],
    [0.05201, -0.07253],
];
const EPS: f64 = 1e-9;

fn project(p: &[V], [a, b]: [f64; 2]) -> Vec<V> {
    p.iter()
        .map(|[x, y, z]| [x - a * z, y - b * z, *z])
        .collect()
}

struct Crossing {
    sign: i32,
    first: f64,
    second: f64,
    first_over: bool,
}

// Sign is the orientation of the projected overpass followed by the
// underpass. Reject directions with a crossing on a vertex or at a tie.
fn crossing(x: V, y: V, u: V, v: V) -> Result<Option<Crossing>, ()> {
    for k in 0..2 {
        if x[k].max(y[k]) < u[k].min(v[k]) || u[k].max(v[k]) < x[k].min(y[k]) {
            return Ok(None);
        }
    }
    let area = |a: V, b: V| a[0] * b[1] - a[1] * b[0];
    let a = sub(y, x);
    let b = sub(v, u);
    let d = sub(u, x);
    let det = area(a, b);
    if det == 0. {
        return if area(d, a) == 0. { Err(()) } else { Ok(None) };
    }
    let (t, s) = (area(d, b) / det, area(d, a) / det);
    if t.min(s) < -EPS || t.max(s) > 1. + EPS {
        return Ok(None);
    }
    let height = x[2] - u[2] + t * a[2] - s * b[2];
    if t.min(s) <= EPS || t.max(s) >= 1. - EPS || height.abs() < EPS {
        return Err(());
    }
    Ok(Some(Crossing {
        sign: if det * height > 0. { 1 } else { -1 },
        first: t,
        second: s,
        first_over: height > 0.,
    }))
}

fn one_view(a: &[V], b: &[V], view: [f64; 2]) -> Option<i32> {
    let p = project(a, view);
    let q = project(b, view);
    let mut sum = 0_i32;
    for (x, y) in edges(&p) {
        for (u, v) in edges(&q) {
            if let Some(c) = crossing(x, y, u, v).ok()? {
                sum += c.sign;
            }
        }
    }
    (sum % 2 == 0).then_some(sum / 2)
}

pub fn link(a: &[V], b: &[V]) -> Option<i32> {
    let mut results = VIEWS.into_iter().filter_map(|v| one_view(a, b, v));
    let n = results.next()?;
    if results.next()? != n || results.any(|m| m != n) {
        None
    } else {
        Some(n)
    }
}

/// Non-constant Fox 3-colouring witnesses non-triviality. The converse
/// is false. The least crossing count seen is only an upper bound.
#[derive(Debug, PartialEq)]
pub struct Witness {
    pub colourable: bool,
    pub fewest: usize,
}

fn fox_in_view(path: &[V], view: [f64; 2]) -> Option<Witness> {
    let p = project(path, view);
    let mut visits = Vec::new();
    for (i, (a, b)) in edges(&p).enumerate() {
        for j in i + 2..p.len() {
            if i == 0 && j == p.len() - 1 {
                continue;
            }
            let Some(hit) = crossing(a, b, p[j], p[(j + 1) % p.len()]).ok()? else {
                continue;
            };
            let x = i as f64 + hit.first;
            let y = j as f64 + hit.second;
            visits.push(if hit.first_over { (y, x) } else { (x, y) });
            // Bound the dense rank calculation for tangled fields.
            if visits.len() > 192 {
                return None;
            }
        }
    }
    let n = visits.len();
    let mut all: Vec<_> = visits.iter().flat_map(|&(a, b)| [a, b]).collect();
    all.sort_by(f64::total_cmp);
    if all.windows(2).any(|w| w[1] - w[0] < EPS) {
        return None;
    }
    visits.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Arc i starts at underpass i. The colours just before and just
    // after the pass add up to twice the colour of the overpass.
    let mut system = vec![vec![0u8; n]; n];
    for (i, &(_, over)) in visits.iter().enumerate() {
        let past = visits.partition_point(|v| v.0 < over);
        for j in [(i + n - 1) % n, i, (past + n - 1) % n] {
            system[i][j] = (system[i][j] + 1) % 3;
        }
    }
    let mut rank = 0;
    for j in 0..n {
        let Some(pivot) = (rank..n).find(|&k| system[k][j] != 0) else {
            continue;
        };
        system.swap(rank, pivot);
        let (top, rest) = system.split_at_mut(rank + 1);
        let v = &top[rank][j..];
        for row in rest {
            // In F3 each nonzero element is its own inverse.
            let factor = (row[j] * v[0]) % 3;
            for (x, y) in row[j..].iter_mut().zip(v) {
                *x = (*x + factor * (3 - y)) % 3;
            }
        }
        rank += 1;
    }
    Some(Witness {
        colourable: n > rank + 1,
        fewest: n,
    })
}

pub fn witness(path: &[V]) -> Option<Witness> {
    let mut views = VIEWS.into_iter().filter_map(|v| fox_in_view(path, v));
    let mut result = views.next()?;
    let mut count = 1;
    for next in views {
        if result.colourable != next.colourable {
            return None;
        }
        result.fewest = result.fewest.min(next.fewest);
        count += 1;
    }
    (count >= 2).then_some(result)
}

#[test]
fn a_trefoil_admits_a_nonconstant_colouring_and_a_circle_does_not() {
    use std::f64::consts::TAU;
    let mut knot = Vec::new();
    let mut circle = Vec::new();
    for i in 0..161 {
        let t = (i as f64 + 0.31) * TAU / 161.;
        let r = 2. + (3. * t).cos();
        knot.push([r * (2. * t).cos(), r * (2. * t).sin(), (3. * t).sin()]);
        circle.push([t.cos(), t.sin(), 0.]);
    }
    assert!(witness(&knot).unwrap().colourable);
    knot.reverse();
    for p in &mut knot {
        p[2] *= -1.;
    }
    assert!(witness(&knot).unwrap().colourable);
    assert_eq!(
        witness(&circle),
        Some(Witness {
            colourable: false,
            fewest: 0
        })
    );
}

#[test]
fn sign_follows_the_orientation_not_the_order_of_the_curves() {
    use super::math::rings;
    use std::f64::consts::TAU;
    for (case, k) in [("linked", 1), ("reversed", -1), ("parallel", 0)] {
        let mut paths: Vec<Vec<V>> = rings(case, 1.)
            .iter()
            .map(|r| (0..48).map(|i| r.point(TAU * i as f64 / 48.)).collect())
            .collect();
        assert_eq!(link(&paths[0], &paths[1]), Some(k));
        paths[0].reverse();
        assert_eq!(link(&paths[1], &paths[0]), Some(-k));
        assert_eq!(link(&paths[0], &paths[0]), None);
    }
}
