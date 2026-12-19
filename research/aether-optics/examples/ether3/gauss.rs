//! Independent pairwise test of the two survey candidates. The Gauss
//! map uses no projected crossings. Floating-point check only, without
//! the interval enclosures of Arai (2013). See docs/notes/THREADS.md.
use super::{
    birth::{make_packet, Drive, CANDIDATES},
    curve::{extract, Path},
    diagram,
    math::*,
    medium::Mesh,
    Result,
};
use std::f64::consts::TAU;

fn solid(a: V, b: V, c: V) -> f64 {
    let (x, y, z) = (norm(a), norm(b), norm(c));
    2. * dot(a, cross(b, c)).atan2(x * y * z + dot(a, b) * z + dot(b, c) * x + dot(c, a) * y)
}

fn point_edge(a: V, b: V, c: V) -> f64 {
    let edge = sub(c, b);
    let t = if dot(edge, edge) == 0. {
        0.
    } else {
        (dot(sub(a, b), edge) / dot(edge, edge)).clamp(0., 1.)
    };
    norm(sub(sub(a, b), mul(edge, t)))
}

// Closest pair either includes an endpoint or is the common
// perpendicular of both segments in their interiors.
fn distance(a: V, b: V, c: V, d: V) -> f64 {
    let (u, v, w) = (sub(b, a), sub(d, c), sub(c, a));
    let n = cross(u, v);
    let n2 = dot(n, n);
    if n2 > 0. {
        let (s, t) = (dot(cross(w, v), n) / n2, dot(cross(w, u), n) / n2);
        if (0.0..=1.).contains(&s) && (0.0..=1.).contains(&t) {
            return dot(w, n).abs() / n2.sqrt();
        }
    }
    point_edge(a, c, d)
        .min(point_edge(b, c, d))
        .min(point_edge(c, a, b))
        .min(point_edge(d, a, b))
}

fn pair(p: &[V], q: &[V]) -> Option<(f64, f64)> {
    let mut angle = 0.;
    let mut gap = f64::INFINITY;
    for (a, b) in edges(p) {
        for (c, d) in edges(q) {
            let x = sub(c, a);
            let y = sub(d, b);
            angle += solid(x, sub(c, b), y) + solid(y, sub(d, a), x);
            gap = gap.min(distance(a, b, c, d));
        }
    }
    (angle.is_finite() && gap.is_finite() && gap > 1e-10).then_some((angle / (2. * TAU), gap))
}

// Only a single lift is appropriate here. Reject paths outside the
// fundamental cell instead of assuming that a periodic image is unlinked.
fn check(paths: &[Path], width: f64) -> Option<String> {
    let mut touched = vec![false; paths.len()];
    let (mut signed, mut absolute, mut pairs) = (0, 0, 0);
    let (mut gap, mut linked_gap, mut error) = (f64::INFINITY, f64::INFINITY, 0_f64);
    for (i, a) in paths.iter().enumerate() {
        if a.winding != [0; 3] || a.points.iter().flatten().any(|p| p.abs() >= width / 2.) {
            return None;
        }
        for (j, b) in paths[..i].iter().enumerate() {
            let (degree, d) = pair(&a.points, &b.points)?;
            let lk = diagram::link(&a.points, &b.points)?;
            error = error.max((degree - lk as f64).abs());
            gap = gap.min(d);
            let k = degree.round() as i32;
            signed += k;
            absolute += k.abs();
            if k != 0 {
                pairs += 1;
                touched[i] = true;
                touched[j] = true;
                linked_gap = linked_gap.min(d);
            }
        }
    }
    let length = |v: f64| {
        if v.is_finite() {
            format!("{v:.10}")
        } else {
            String::new()
        }
    };
    let participants = touched.iter().filter(|&&t| t).count();
    Some(format!(
        "{},{signed},{absolute},{pairs},{participants},{},{},{error:.8e}",
        paths.len(),
        length(gap),
        length(linked_gap)
    ))
}

pub fn experiment(name: Option<&str>) -> Result {
    let sizes: &[usize] = match name {
        None | Some("check") => &[24],
        Some("candidates") => &[48, 72, 96, 144, 192],
        _ => return Err("choose check or candidates"),
    };
    println!("seed,beta,side,time,reflected,loops,link,abs_link,pairs,participants,gap,linked_gap,max_error");
    for &n in sizes {
        let mesh = Mesh::new(n);
        for (seed, beta) in CANDIDATES {
            let mut volume = make_packet(mesh, beta, seed, 1., Drive::Compensated)?;
            for _ in 0..mesh.ticks {
                volume.step(mesh.dt())?;
            }
            for split in [false, true] {
                let line = extract(&volume, split)
                    .and_then(|p| check(&p, mesh.width))
                    .unwrap_or_else(|| ",,,,,,,".into());
                println!("{seed},{beta},{n},1,{},{}", usize::from(split), line);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gauss_degree_and_crossings_have_the_same_sign_for_known_rings() {
        for (case, k) in [("linked", 1), ("reversed", -1), ("parallel", 0)] {
            let paths: Vec<Vec<V>> = rings(case, 1.)
                .iter()
                .map(|ring| (0..37).map(|i| ring.point(TAU * i as f64 / 37.)).collect())
                .collect();
            let (a, b) = (&paths[0], &paths[1]);
            let (degree, gap) = pair(a, b).unwrap();
            assert!((degree - k as f64).abs() < 1e-12);
            assert!((gap - 1.).abs() < 0.02);
            assert!(pair(a, a).is_none());
        }
    }
    #[test]
    fn minimum_gap_need_not_be_at_a_vertex() {
        let (a, b) = ([-2., 0., 0.], [1., 0., 0.]);
        assert_eq!(distance(a, b, [0., -2., 0.5], [0., 2., 0.5]), 0.5);
        assert_eq!(distance(a, b, [0., -2., 0.], [0., 2., 0.]), 0.);
        assert_eq!(distance(a, b, [0., 2., 0.], [1., 2., 0.]), 2.);
    }
}
