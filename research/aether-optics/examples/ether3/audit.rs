//! A sufficient test for the absence of zeros that needs no tetrahedra.
//! Its scope is every convex interpolation of the eight cell values.
//! It makes no assertion about arbitrary continuous sub-grid fields.
use super::{
    birth::{make_packet, packet, Drive},
    math::*,
    medium::{with_support, Mesh, WIDTH},
    snapshot::consensus,
    Result,
};
use aether_optics::matter::{Law, Volume};
use std::f64::consts::TAU;

struct Bound {
    failed: usize,
    lower: f64,
    upper: f64,
    cycles: Option<[i32; 3]>,
}

fn support(cube: &[V; 8], direction: V) -> f64 {
    let size = norm(direction);
    if size == 0. {
        return 0.;
    }
    cube.iter()
        .map(|&p| dot(p, direction) / size)
        .fold(f64::INFINITY, f64::min)
        .max(0.)
}

fn margin(cube: &[V; 8], best: f64) -> f64 {
    // A direction with every projection >= d puts the entire convex
    // hull at least d from the origin. Quickly reject distant cells.
    let quick = support(cube, cube.iter().copied().fold([0.; 3], add));
    if quick > best.max(1e-12) {
        return quick;
    }
    // Outside a planar hull the nearest point lies on a vertex or
    // edge. Check its direction against all vertices even if inside.
    let mut foot = cube[0];
    for (i, &a) in cube.iter().enumerate() {
        for &b in &cube[..i] {
            let edge = sub(b, a);
            let d = dot(edge, edge);
            if d == 0. {
                continue;
            }
            let closest = add(a, mul(edge, (-dot(a, edge) / d).clamp(0., 1.)));
            if dot(closest, closest) < dot(foot, foot) {
                foot = closest;
            }
        }
    }
    quick.max(support(cube, foot))
}

fn bound(v: &Volume) -> Bound {
    let n = v.side();
    let q = |j: usize| {
        let [x, y, _] = v.sites()[j].q;
        [x, y, 0.]
    };
    let mut low = f64::INFINITY;
    let mut high = f64::INFINITY;
    let mut failed = 0;
    for i in 0..n * n * n {
        let x = i % n;
        let y = i / n % n;
        let z = i / n / n;
        let cube: [V; 8] = std::array::from_fn(|j| {
            let a = (x + (j & 1)) % n;
            let b = (y + ((j >> 1) & 1)) % n;
            let c = (z + (j >> 2)) % n;
            q((c * n + b) * n + a)
        });
        high = high.min(norm(cube[0]));
        let d = margin(&cube, low);
        if d <= 1e-12 {
            failed += 1;
        }
        low = low.min(d.max(0.));
    }
    // If every cell is clear, any parallel representative of each
    // periodic cycle gives the same integer phase change.
    let cycles = (failed == 0).then(|| {
        [1, n, n * n].map(|d| {
            let mut phase = 0.;
            for i in 0..n {
                let a = q(i * d);
                let b = q((i + 1) % n * d);
                phase += cross(a, b)[2].atan2(dot(a, b));
            }
            (phase / TAU).round() as i32
        })
    });
    Bound {
        failed,
        lower: low,
        upper: high,
        cycles,
    }
}

fn follow(mesh: Mesh, case: &str) -> Result {
    // Keep the same physical taper and add uniform medium when enlarging
    // the box. This differs intentionally from the rescaled taper trial.
    let r = if case == "trefoil" { 2.5 } else { 3. };
    let mut v = with_support(mesh, Law::default(), case, r, WIDTH)?;
    for t in 0..=12 {
        if t != 0 {
            for _ in 0..mesh.ticks {
                v.step(mesh.dt())?;
            }
        }
        if ![0, 3, 4, 6, 8, 9, 10, 11, 12].contains(&t) {
            continue;
        }
        let b = bound(&v);
        let info = consensus(&v);
        let cycles = b
            .cycles
            .map(|[x, y, z]| format!("{x},{y},{z}"))
            .unwrap_or_else(|| ",,".into());
        println!(
            "{case},{},{},{},{},{t},{info},{},{:.10},{:.10},{cycles}",
            mesh.side, mesh.width, mesh.ticks, mesh.offset[1], b.failed, b.lower, b.upper
        );
    }
    Ok(())
}

// For the same convex weights on q and p, the spin of the interpolated
// pair is a convex combination of (q_i × p_j + q_j × p_i)/2. A strictly
// positive bound certifies ALL real nonzero linear combinations of q,p.
pub(super) fn spin_floor(v: &Volume) -> (f64, f64) {
    let n = v.side();
    let sites = v.sites();
    let mut minimum = f64::INFINITY;
    let mut lower = f64::INFINITY;
    for (index, site) in sites.iter().enumerate() {
        minimum = minimum.min(site.spin());
        let [x, y, z] = [index % n, index / n % n, index / n / n];
        // Across all cells, each corner is paired with itself and
        // its 26 neighbours. Opposite offsets repeat the same pair.
        for offset in 0..=13 {
            let a = (x + offset % 3 + n - 1) % n;
            let b = (y + offset / 3 % 3 + n - 1) % n;
            let c = (z + offset / 9 + n - 1) % n;
            let other = &sites[(c * n + b) * n + a];
            let pair = 0.5 * (cross(site.q, other.p)[2] + cross(other.q, site.p)[2]);
            lower = lower.min(pair);
        }
    }
    (minimum, lower)
}

// Signed crossings of the positive real ray. Half-open edges avoid
// counting a vertex twice. An edge through the origin is indeterminate.
fn degree(face: [V; 4]) -> Option<i32> {
    let mut wind = 0;
    for (a, b) in edges(&face) {
        let area = cross(a, b)[2];
        if dot(a, b) <= 0. && area.abs() <= 1e-12 * norm(a) * norm(b) {
            return None;
        }
        if a[1] <= 0. && b[1] > 0. && area > 0. {
            wind += 1;
        }
        if b[1] <= 0. && a[1] > 0. && area < 0. {
            wind -= 1;
        }
    }
    Some(wind)
}

// A nonzero winding on even one face forces a zero for any continuous
// filling of that face which is linear on its four perimeter edges.
fn faces(v: &Volume) -> (usize, usize) {
    let n = v.side();
    let mut pierced = 0;
    let mut unknown = 0;
    for i in 0..n * n * n {
        let [x, y, z] = [i % n, i / n % n, i / n / n];
        let at = |a: usize, b: usize, c: usize| v.sites()[((c % n * n) + b % n) * n + a % n].q;
        let origin = v.sites()[i].q;
        let (a, b, c) = (at(x + 1, y, z), at(x, y + 1, z), at(x, y, z + 1));
        for f in [
            [origin, a, at(x + 1, y + 1, z), b],
            [origin, b, at(x, y + 1, z + 1), c],
            [origin, c, at(x + 1, y, z + 1), a],
        ] {
            match degree(f) {
                Some(0) => {}
                Some(_) => pierced += 1,
                None => unknown += 1,
            }
        }
    }
    (pierced, unknown)
}

fn read_state(v: &Volume, case: &str, time: usize) -> Result {
    let omega = (1. - v.law().binding).sqrt();
    let (min_site, guarantee) = spin_floor(v);
    for tick in 0..16 {
        if v.side() > 96 && ![0, 3, 8].contains(&tick) {
            continue;
        }
        let (s, c) = if tick == 8 {
            (1., 0.)
        } else {
            (TAU * tick as f64 / 32.).sin_cos()
        };
        // The copy is read only. It is never evolved.
        let mut input = v.sites().iter().copied();
        let probe = Volume::from_fn(v.side(), v.spacing(), v.law(), |_| {
            let mut p = input.next().unwrap();
            p.q = add(mul(p.q, c), mul(p.p, s / omega));
            p
        })?;
        let info = consensus(&probe);
        let b = bound(&probe);
        let (pierced, unknown) = faces(&probe);
        println!(
            "{case},{},{time},{tick},{info},{},{:.10},{min_site:.10},{guarantee:.10},{pierced},{unknown}",
            v.side(),
            b.failed,
            b.lower
        );
    }
    Ok(())
}

fn state(sizes: &[usize]) -> Result {
    println!("case,side,time,angle_step,agreement,loops,link,fox3,uncertified_cells,lower_bound,min_spin_site,spin_lower_bound,pierced_faces,ambiguous_faces");
    for &n in sizes {
        let mesh = Mesh::new(n);
        let mut start = packet(mesh, 0.5, 0, 1.)?;
        for t in 0..=2 {
            if t > 0 {
                for _ in 0..mesh.ticks {
                    start.step(mesh.dt())?;
                }
            }
            read_state(&start, "packet", t)?;
        }
        drop(start);
        for case in ["linked", "trefoil"] {
            let r = if case == "linked" { 3. } else { 2.5 };
            let mut v = with_support(mesh, Law::default(), case, r, WIDTH)?;
            for t in 1..=12 {
                for _ in 0..mesh.ticks {
                    v.step(mesh.dt())?;
                }
                if t == 10 || t == 12 {
                    read_state(&v, case, t)?;
                }
            }
        }
    }
    Ok(())
}

// Inward and outward motion have the same pointwise energy and the
// same initial spin. Observe how spin is redistributed before any loop.
fn radial(sizes: &[usize]) -> Result {
    println!("case,side,time,agreement,loops,link,fox3,uncertified_cells,lower_bound,min_spin_site,spin_lower_bound,pierced_faces,ambiguous_faces,negative_volume,negative_spin,energy,spin");
    for &n in sizes {
        let mesh = Mesh::new(n);
        for drive in [Drive::Inward, Drive::Outward] {
            let mut v = make_packet(mesh, 0.5, 0, 1., drive)?;
            for i in 0..=24 {
                if i > 0 {
                    for _ in 0..mesh.ticks / 4 {
                        v.step(mesh.dt())?;
                    }
                }
                if n > 96 && ![0, 4, 8, 10, 11, 12, 13, 14, 15, 16, 20, 24].contains(&i) {
                    continue;
                }
                let t = i as f64 / 4.;
                let info = consensus(&v);
                let b = bound(&v);
                let (a, c) = spin_floor(&v);
                let (pierced, unknown) = faces(&v);
                let (mut count, mut negative) = (0, 0.);
                for s in v.sites() {
                    let spin = s.spin();
                    if spin < 0. {
                        count += 1;
                        negative -= spin;
                    }
                }
                let dv = mesh.h().powi(3);
                let total = v.balance();
                println!("{},{n},{t},{info},{},{:.10},{a:.10},{c:.10},{pierced},{unknown},{:.10},{:.10},{:.11},{:.11}",
                    drive.name(),b.failed,b.lower,count as f64*dv,negative*dv,total.energy(),total.spin);
            }
        }
    }
    Ok(())
}

// Replay precisely the two outward starts for which the two-mesh
// survey disagreed at t = 4. Distinguish existence from the loop count.
fn presence(meshes: &[Mesh]) -> Result {
    use super::snapshot::{geometry_header, geometry_row};
    println!("case,seed,side,ticks,origin_x,origin_y,origin_z,time,uncertified_cells,lower_bound,pierced_faces,ambiguous_faces,{}",geometry_header());
    for &mesh in meshes {
        for seed in [12, 14] {
            let mut v = make_packet(mesh, 0.5, seed, 1., Drive::Outward)?;
            for i in 1..=18 * mesh.ticks / 4 {
                v.step(mesh.dt())?;
                if i < 14 * mesh.ticks / 4 || i % (mesh.ticks / 4) != 0 {
                    continue;
                }
                let b = bound(&v);
                let (pierced, ambiguous) = faces(&v);
                let [x, y, z] = mesh.offset;
                println!(
                    "outward,{seed},{},{},{x},{y},{z},{:.2},{},{:.10},{pierced},{ambiguous},{}",
                    mesh.side,
                    mesh.ticks,
                    i as f64 * mesh.dt(),
                    b.failed,
                    b.lower,
                    geometry_row(&v)
                );
            }
        }
    }
    Ok(())
}

// Measure the first redistribution of spin without detecting curves.
// This is a projection of the observed field change, not a driving term.
fn onset() -> Result {
    use super::snapshot::neighbours;
    println!("case,side,beta,seed,time,steps,coefficient,residual");
    let mesh = Mesh::new(24);
    for beta in [0., 0.5] {
        for drive in [Drive::Inward, Drive::Outward] {
            let initial = make_packet(mesh, beta, 0, 1., drive)?;
            let sites = initial.sites();
            let shape: Vec<f64> = sites
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let lap = neighbours(i, mesh.side)
                        .iter()
                        .flatten()
                        .map(|&j| sites[j].p[0] - s.p[0])
                        .sum::<f64>()
                        / mesh.h().powi(2);
                    -s.spin() * initial.law().bond_speed.powi(2) * lap
                })
                .collect();
            let power = shape.iter().map(|x| x * x).sum::<f64>();
            for t in [0.25_f64, 0.125, 0.0625, 0.03125] {
                for steps in [1, 4, 16] {
                    let mut m = initial.clone();
                    for _ in 0..steps {
                        m.step(t / steps as f64)?;
                    }
                    let data = || {
                        m.sites()
                            .iter()
                            .zip(sites)
                            .zip(&shape)
                            .map(|((a, b), &x)| ((a.spin() - b.spin()) / t.powi(3), x))
                    };
                    let coefficient = data().map(|(y, x)| x * y).sum::<f64>() / power;
                    let residual = (data()
                        .map(|(y, x)| (y - coefficient * x).powi(2))
                        .sum::<f64>()
                        / power)
                        .sqrt();
                    println!(
                        "{},{},{beta},0,{t},{steps},{coefficient:.12},{residual:.12e}",
                        drive.name(),
                        mesh.side
                    );
                }
            }
        }
    }
    Ok(())
}

pub fn experiment(name: Option<&str>) -> Result {
    match name {
        Some("onset") => return onset(),
        Some("presence-check") => return presence(&[Mesh::new(24)]),
        Some("presence") => {
            let m = Mesh::new(72);
            return presence(&[
                Mesh::new(48),
                m,
                Mesh { ticks: 24, ..m },
                Mesh {
                    offset: add(m.offset, [0.17, -0.13, 0.11]),
                    ..m
                },
                Mesh::new(96),
                Mesh::new(144),
            ]);
        }
        Some("radial-check") => return radial(&[24]),
        Some("radial") => return radial(&[48, 72, 96, 144]),
        Some("state-check") => return state(&[24]),
        Some("state") => return state(&[48, 72, 96, 144]),
        _ => {}
    }
    println!("case,side,width,ticks,origin_y,time,agreement,loops,link,fox3,uncertified_cells,lower_bound,min_site,cycle_x,cycle_y,cycle_z");
    let sizes: &[usize] = match name {
        None | Some("check") => return follow(Mesh::new(24), "linked"),
        Some("box") => &[48, 72, 96],
        Some("padded") => &[48, 72, 96],
        Some("fine") => &[120, 144],
        _ => return Err("see ether3 --help for the audit trials"),
    };
    for &n in sizes {
        let mut m = Mesh::new(n);
        if name == Some("padded") {
            m.width = 36.;
            m.side = 3 * n / 2;
        }
        for case in ["linked", "trefoil"] {
            follow(m, case)?;
        }
        if name == Some("box") {
            m.offset[1] = 0.;
            follow(m, "linked")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_optics::matter::Site;
    #[test]
    fn opposite_radial_drives_cannot_hide_an_initial_zero_in_a_real_mixture() {
        let m = Mesh::new(24);
        let a = make_packet(m, 0.5, 0, 1., Drive::Inward).unwrap();
        let b = make_packet(m, 0.5, 0, 1., Drive::Outward).unwrap();
        assert_eq!(a.balance(), b.balance());
        assert!(spin_floor(&a).1 > 0.70);
        assert_eq!(spin_floor(&a), spin_floor(&b));
        for (l, r) in a.sites().iter().zip(b.sites()) {
            assert_eq!(l.q, r.q);
            assert_eq!(l.p[0], -r.p[0]);
            assert!(l.p[0].abs() <= 1.8);
            assert_eq!(l.p[1], r.p[1]);
            assert_eq!(l.spin(), std::f64::consts::FRAC_1_SQRT_2);
        }
        assert!(a.spin_fluxes().all(|v| v == [0.; 3]));
    }
    #[test]
    fn face_winding_is_signed_and_requires_a_regular_perimeter() {
        let mut f = [[1., 0., 0.], [0., 1., 0.], [-1., 0., 0.], [0., -1., 0.]];
        assert_eq!(degree(f), Some(1));
        f.reverse();
        assert_eq!(degree(f), Some(-1));
        f.swap(1, 2);
        assert_eq!(degree(f), None);
        for p in &mut f {
            p[0] += 2.;
        }
        assert_eq!(degree(f), Some(0));
        let uniform = with_support(Mesh::new(24), Law::default(), "uniform", 0., WIDTH).unwrap();
        assert_eq!(faces(&uniform), (0, 0));
        let (minimum, lower) = spin_floor(&uniform);
        assert!(minimum > 0.);
        assert_eq!(minimum, lower);
    }
    #[test]
    fn an_edge_can_pass_closer_to_zero_than_any_corner() {
        let mut cube = [[1., -3., 0.]; 8];
        cube[0] = [1., 2., 0.];
        assert!((margin(&cube, f64::INFINITY) - 1.).abs() < 1e-14);
        cube[1] = [-1., 0., 0.];
        assert_eq!(margin(&cube, f64::INFINITY), 0.);
    }

    #[test]
    fn a_nonzero_phase_can_still_wind_around_the_world() {
        let n = 16;
        let v = Volume::from_fn(n, 1., Law::default(), |[x, y, z]| {
            let (a, b) = ((x - y + 2. * z) * TAU / n as f64).sin_cos();
            Site {
                q: [b, a, 0.],
                ..Site::default()
            }
        })
        .unwrap();
        let b = bound(&v);
        assert!(b.lower > 0.6 && b.lower <= b.upper);
        assert_eq!(b.cycles, Some([1, -1, 2]));
        let linked = with_support(Mesh::new(24), Law::default(), "linked", 3., WIDTH).unwrap();
        assert!(bound(&linked).failed > 0);
    }
}
