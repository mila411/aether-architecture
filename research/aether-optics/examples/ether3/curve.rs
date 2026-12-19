//! Read oriented curves of x = y = 0 anew from a snapshot of the medium.
//! Adjacent tetrahedra share a face by its three global vertex indices.
//! No distance cutoff, reconnection rule or persistent identity.
use super::{diagram, math::*};
use aether_optics::matter::Volume;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Vertex {
    id: usize,
    at: V,
    q: [f64; 2],
}

type Face = [usize; 3];
type Graph = BTreeMap<Face, (V, Face)>;

pub struct Path {
    pub points: Vec<V>,
    pub winding: [i32; 3],
}

fn straddles<const N: usize>(t: &[Vertex; N]) -> bool {
    (0..2).all(|k| !t.iter().all(|p| p.q[k] > 0.) && !t.iter().all(|p| p.q[k] < 0.))
}

// At a face the barycentric weights of the origin in (x,y) space
// are the signed sub-areas divided by the signed total area.
fn pierce(f: [Vertex; 3]) -> Result<Option<(Face, V, bool)>, ()> {
    if !straddles(&f) {
        return Ok(None);
    }
    let area = |i: usize, j: usize| f[i].q[0] * f[j].q[1] - f[i].q[1] * f[j].q[0];
    let w = [area(1, 2), area(2, 0), area(0, 1)];
    let size = f.iter().flat_map(|v| v.q).map(f64::abs).fold(0., f64::max);
    let eps = 64. * f64::EPSILON * size * size;
    if w.iter().any(|&v| v < -eps) && w.iter().any(|&v| v > eps) {
        return Ok(None);
    }
    // Non-isolated zeros or zeros on edges/vertices require another mesh.
    if w.iter().any(|v| v.abs() <= eps) {
        return Err(());
    }
    let det = w.into_iter().sum::<f64>();
    let mut point = [0.; 3];
    for (v, weight) in f.iter().zip(w) {
        point = add(point, mul(v.at, weight / det));
    }
    let mut key = f.map(|v| v.id);
    key.sort_unstable();
    Ok(Some((key, point, det > 0.)))
}

fn trace(t: [Vertex; 4], positive: bool, arcs: &mut Graph) -> Result<(), ()> {
    if !straddles(&t) {
        return Ok(());
    }
    let mut enter = None;
    let mut exit = None;
    for i in 0..4 {
        let f = std::array::from_fn(|j| t[j + usize::from(j >= i)]);
        if let Some((key, p, orientation)) = pierce(f)? {
            // Tangent ∇x × ∇y. Outward face i carries (-1)^i.
            if orientation == (positive ^ (i % 2 != 0)) {
                if exit.replace(key).is_some() {
                    return Err(());
                }
            } else if enter.replace((key, p)).is_some() {
                return Err(());
            }
        }
    }
    match (enter, exit) {
        (None, None) => Ok(()),
        (Some((a, p)), Some(b)) if arcs.insert(a, (p, b)).is_none() => Ok(()),
        _ => Err(()),
    }
}

fn image(d: V, width: f64) -> V {
    d.map(|x| x - width * (x / width).round())
}

fn assemble(mut arcs: Graph, width: f64) -> Option<Vec<Path>> {
    let mut paths = Vec::new();
    while let Some((&start, &(p, _))) = arcs.first_key_value() {
        let mut key = start;
        let mut prev = p;
        let mut points = Vec::new();
        loop {
            let (here, next) = arcs.remove(&key)?;
            prev = add(prev, image(sub(here, prev), width));
            points.push(prev);
            key = next;
            if key == start {
                break;
            }
        }
        if points.len() < 3 {
            return None;
        }
        let end = add(prev, image(sub(p, prev), width));
        let winding = sub(end, p).map(|x| (x / width).round() as i32);
        paths.push(Path { points, winding });
    }
    Some(paths)
}

/// A globally reflected tetrahedral split gives a second reading of the
/// *same* samples. None denotes degeneracy, not a count of zero.
pub fn extract(m: &Volume, reflected: bool) -> Option<Vec<Path>> {
    let n = m.side();
    let h = m.spacing();
    let mut arcs = Graph::new();
    let shift = 0.5 * (n - 1) as f64;
    for i in 0..n * n * n {
        let base = [i % n, i / n % n, i / n / n];
        let cube: [Vertex; 8] = std::array::from_fn(|bits| {
            let at: [usize; 3] = std::array::from_fn(|k| base[k] + ((bits >> k) & 1));
            let id = (at[2] % n * n + at[1] % n) * n + at[0] % n;
            let [x, y, _] = m.sites()[id].q;
            Vertex {
                id,
                at: at.map(|v| (v as f64 - shift) * h),
                q: [x, y],
            }
        });
        if !straddles(&cube) {
            continue;
        }
        let start = usize::from(reflected);
        for (a, b, c) in [(1, 2, 4), (2, 4, 1), (4, 1, 2)] {
            for (second, positive) in [(b, true), (c, false)] {
                let tet = [start, start ^ a, start ^ a ^ second, start ^ 7].map(|j| cube[j]);
                trace(tet, positive ^ reflected, &mut arcs).ok()?;
            }
        }
    }
    assemble(arcs, n as f64 * h)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    pub count: usize,
    pub winding: usize,
    pub signed: i32,
    pub absolute: i32,
    pub coloured: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Reading {
    pub topology: Topology,
    pub length: f64,
    pub longest: f64,
    pub shortest: f64,
    pub fewest: usize,
    pub centre_gap: Option<f64>,
    pub vertex_gap: Option<f64>,
}

fn bounds(p: &[V]) -> [V; 2] {
    let mut lo = p[0];
    let mut hi = p[0];
    for v in p {
        for k in 0..3 {
            lo[k] = lo[k].min(v[k]);
            hi[k] = hi[k].max(v[k]);
        }
    }
    [lo, hi]
}

// For contractible components consider *every* lift of b with overlapping
// bounding boxes. Curves separated along one axis have zero linking.
fn links(a: &[V], b: &[V], width: f64) -> Option<(i32, i32)> {
    let [alo, ahi] = bounds(a);
    let [blo, bhi] = bounds(b);
    let shifts: [_; 3] = std::array::from_fn(|j| {
        let start = ((alo[j] - bhi[j]) / width).ceil() as i32;
        let end = ((ahi[j] - blo[j]) / width).floor() as i32;
        start..=end
    });
    let mut signed = 0;
    let mut absolute = 0;
    for i in shifts[0].clone() {
        for j in shifts[1].clone() {
            for k in shifts[2].clone() {
                let offset = [i, j, k].map(|v| v as f64 * width);
                let lifted: Vec<_> = b.iter().map(|&p| add(p, offset)).collect();
                let lk = diagram::link(a, &lifted)?;
                signed += lk;
                absolute += lk.abs();
            }
        }
    }
    Some((signed, absolute))
}

pub fn measure(m: &Volume, reflected: bool) -> Option<Reading> {
    let width = m.side() as f64 * m.spacing();
    let paths = extract(m, reflected)?;
    let mut out = Reading::default();
    out.topology.count = paths.len();
    for (i, path) in paths.iter().enumerate() {
        let p = &path.points;
        let length = edges(p)
            .map(|(a, b)| norm(image(sub(a, b), width)))
            .sum::<f64>();
        out.length += length;
        out.longest = out.longest.max(length);
        if i == 0 || length < out.shortest {
            out.shortest = length;
        }
        if path.winding != [0; 3] {
            out.topology.winding += 1;
            continue;
        }
        let [lo, hi] = bounds(p);
        if (0..3).any(|k| hi[k] - lo[k] >= width) {
            return None;
        }
        let w = diagram::witness(p)?;
        out.topology.coloured += usize::from(w.colourable);
        out.fewest += w.fewest;
        for other in &paths[..i] {
            if other.winding != [0; 3] {
                continue;
            }
            let q = &other.points;
            let (net, abs) = links(p, q, width)?;
            out.topology.signed += net;
            out.topology.absolute += abs;
            if paths.len() == 2 {
                out.centre_gap = Some(norm(image(sub(geometry(p).1, geometry(q).1), width)));
                // A conservative upper estimate of the separation.
                let mut d2 = f64::INFINITY;
                for &x in p {
                    for &y in q {
                        let d = image(sub(x, y), width);
                        d2 = d2.min(dot(d, d));
                    }
                }
                out.vertex_gap = Some(d2.sqrt());
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_optics::matter::{Law, Site};
    use std::f64::consts::TAU;

    #[test]
    fn no_background_phase_is_different_from_no_defects() {
        let field = |x| {
            Volume::from_fn(5, 1., Law::default(), |_| Site {
                q: [x, 0., 0.],
                ..Site::default()
            })
            .unwrap()
        };
        assert!(measure(&field(0.), false).is_none());
        assert_eq!(
            measure(&field(1.), false).unwrap().topology,
            Topology::default()
        );
    }

    #[test]
    fn periodic_straight_zeros_have_winding_and_no_fake_closure() {
        let v = Volume::from_fn(12, 1., Law::default(), |[x, y, _]| Site {
            q: [
                ((x + 0.31) * TAU / 12.).sin(),
                ((y - 0.15) * TAU / 12.).sin(),
                0.,
            ],
            ..Site::default()
        })
        .unwrap();
        for split in [true, false] {
            let p = extract(&v, split).unwrap();
            assert_eq!(p.len(), 4);
            assert_eq!(p.iter().filter(|s| s.winding == [0, 0, 1]).count(), 2);
            assert_eq!(p.iter().filter(|s| s.winding == [0, 0, -1]).count(), 2);
            let r = measure(&v, split).unwrap();
            assert_eq!(r.topology.winding, 4);
            assert!((r.length - 48.).abs() < 1e-10);
        }
    }
}
