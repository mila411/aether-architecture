//! Displace every point identically. Excite the medium once in velocity,
//! with no zeros in either complex field, then let the medium evolve.
use super::{
    math::*,
    medium::{taper, Mesh, WIDTH},
    snapshot::{header, Trial},
    Result,
};
use aether_optics::matter::{Law, Site, Volume};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

const MODES: usize = 18;

struct Stream(u64);
impl Stream {
    // SplitMix64 gives the same mode list independent of mesh and platform.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    fn mode(&mut self) -> (V, f64) {
        loop {
            let m = std::array::from_fn(|_| (self.next() % 9) as f64 - 4.);
            if (4.0..=25.).contains(&dot(m, m)) {
                let phase = TAU * (self.next() >> 11) as f64 / (1_u64 << 53) as f64;
                return (mul(m, TAU / WIDTH), phase);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Drive {
    Packet,
    Compensated,
    Inward,
    Outward,
}
impl Drive {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Packet => "packet",
            Self::Compensated => "compensated",
            Self::Inward => "inward",
            Self::Outward => "outward",
        }
    }
}

pub fn packet(mesh: Mesh, beta: f64, seed: u64, strength: f64) -> Result<Volume> {
    make_packet(mesh, beta, seed, strength, Drive::Packet)
}

pub(super) fn make_packet(
    mesh: Mesh,
    beta: f64,
    seed: u64,
    strength: f64,
    drive: Drive,
) -> Result<Volume> {
    let mut rng = Stream(seed);
    let waves: [[_; MODES]; 2] = std::array::from_fn(|_| std::array::from_fn(|_| rng.mode()));
    let law = Law {
        binding: beta,
        ..Law::default()
    };
    let mut v = Volume::from_fn(mesh.side, mesh.h(), law, |_| Site {
        q: [1., 0., 0.],
        p: [0., FRAC_1_SQRT_2, 0.],
        ..Site::default()
    })?;
    v.kick(|pos, _| {
        let r = sub(pos, mesh.offset);
        let window = taper(norm(r), 0.27 * WIDTH, 0.41 * WIDTH);
        let amp = strength * window;
        if amp == 0. {
            return [0.; 4];
        }
        let [a, b] = waves.each_ref().map(|modes| {
            modes
                .iter()
                .map(|&(k, phase)| (dot(k, r) + phase).cos())
                .sum::<f64>()
                * (2. / MODES as f64).sqrt()
        });
        let radial = amp * (1. + 0.8 * a.tanh());
        // The first two preserve nonzero p, since p_x < 0 inside
        // the window. The last two keep the local spin uniform and
        // strictly positive, ruling out zeros in every real combination
        // of initial displacement and velocity.
        match drive {
            Drive::Packet => [-radial, amp * b, 0., 0.],
            Drive::Compensated => [-radial, amp * b - FRAC_1_SQRT_2 * window, 0., 0.],
            Drive::Inward => [-radial, 0., 0., 0.],
            Drive::Outward => [radial, 0., 0., 0.],
        }
    })?;
    Ok(v)
}

fn run(mesh: Mesh, seed: u64, beta: f64, strength: f64, end: usize, drive: Drive) -> Result {
    let v = make_packet(mesh, beta, seed, strength, drive)?;
    let trial = Trial {
        mesh,
        case: drive.name(),
        radius: None,
        seed: Some(seed),
        strength: Some(strength),
    };
    trial.evolve(v, end, 4)
}

// Both compensated survey hits at t = 1. Replay both regardless of
// whether the additional resolutions agree with the initial reading.
pub(super) const CANDIDATES: [(u64, f64); 2] = [(20, 0.), (31, 0.5)];

fn witness(check: bool) -> Result {
    let base = Mesh::new(72);
    for (seed, beta) in CANDIDATES {
        let replay = |mesh, end| run(mesh, seed, beta, 1., end, Drive::Compensated);
        if check {
            replay(Mesh::new(24), 1)?;
            continue;
        }
        for mesh in [
            Mesh { ticks: 24, ..base },
            Mesh {
                offset: add(base.offset, [0.17, -0.13, 0.11]),
                ..base
            },
            Mesh::new(96),
            Mesh::new(144),
        ] {
            replay(mesh, 6)?;
        }
        replay(Mesh::new(192), 1)?;
    }
    Ok(())
}

// Before the medium moves, look for a pre-existing link in a projection
// of its initial motion. theta = 1 also gives the exact displacement of
// isolated linear oscillators after one time unit. Never step this copy.
fn projections(sizes: &[usize]) -> Result {
    use super::snapshot::{geometry_header, geometry_row};
    println!("case,side,seed,beta,angle,{}", geometry_header());
    for &n in sizes {
        for (seed, beta) in CANDIDATES {
            let v = make_packet(Mesh::new(n), beta, seed, 1., Drive::Compensated)?;
            for j in 0..=33 {
                let angle = if j == 33 { 1. } else { TAU * j as f64 / 128. };
                let (s, c) = if j == 32 { (1., 0.) } else { angle.sin_cos() };
                let mut input = v.sites().iter().copied();
                let probe = Volume::from_fn(n, v.spacing(), v.law(), |_| {
                    let mut p = input.next().unwrap();
                    p.q = add(mul(p.q, c), mul(p.p, s));
                    p
                })?;
                println!(
                    "compensated,{n},{seed},{beta},{angle:.12},{}",
                    geometry_row(&probe)
                );
            }
        }
    }
    Ok(())
}

pub fn experiment(name: Option<&str>) -> Result {
    match name {
        Some("projection-check") => return projections(&[24]),
        Some("projection") => return projections(&[48, 72, 96, 144]),
        _ => {}
    }
    header();
    match name {
        None | Some("check") => run(Mesh::new(24), 0, 0.5, 1., 3, Drive::Packet),
        Some("sample") => run(Mesh::new(48), 0, 0.5, 1., 3, Drive::Packet),
        Some("offset") => run(Mesh::new(48), 0, 0.5, 1., 3, Drive::Compensated),
        Some("witness" | "witness-check") => witness(name == Some("witness-check")),
        Some("radial" | "radial48" | "radial72") => {
            let mesh = Mesh::new(if name == Some("radial72") { 72 } else { 48 });
            let count = if name == Some("radial") { 1 } else { 32 };
            for seed in 0..count {
                for drive in [Drive::Inward, Drive::Outward] {
                    run(mesh, seed, 0.5, 1., 6, drive)?;
                    if seed < 8 && count > 1 {
                        run(mesh, seed, 0., 1., 6, drive)?;
                    }
                }
            }
            Ok(())
        }
        Some("coarse" | "fine" | "offset48" | "offset72") => {
            let compensate = matches!(name, Some("offset48" | "offset72"));
            let mesh = Mesh::new(if matches!(name, Some("coarse" | "offset48")) {
                48
            } else {
                72
            });
            for seed in 0..32 {
                for beta in [0.5, 0.] {
                    run(
                        mesh,
                        seed,
                        beta,
                        1.,
                        6,
                        if compensate {
                            Drive::Compensated
                        } else {
                            Drive::Packet
                        },
                    )?;
                }
                if seed < 8 && !compensate {
                    run(mesh, seed, 0.5, 0.25, 6, Drive::Packet)?;
                }
            }
            Ok(())
        }
        _ => Err("see ether3 --help for the birth trials"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::measure;
    #[test]
    fn both_initial_phases_have_no_zero_and_the_linear_control_gets_the_same_kick() {
        let mesh = Mesh::new(24);
        let v = packet(mesh, 0.5, 0, 1.).unwrap();
        let control = packet(mesh, 0., 0, 1.).unwrap();
        assert_eq!(v.sites(), control.sites());
        for s in v.sites() {
            assert_eq!(s.q, [1., 0., 0.]);
            assert!(s.p[0] < 0. || s.p[1] > 0.);
        }
        assert_eq!(measure(&v, false).unwrap().topology.count, 0);
        let adjusted = make_packet(mesh, 0.5, 0, 1., Drive::Compensated).unwrap();
        for (a, b) in v.sites().iter().zip(adjusted.sites()) {
            assert_eq!(a.q, b.q);
            assert_eq!(a.p[0], b.p[0]);
            assert!(b.p[0] < 0. || b.p[1] > 0.);
            assert!((0.0..=FRAC_1_SQRT_2 + 1e-14).contains(&(a.p[1] - b.p[1])));
        }
    }
}

#[test]
fn two_loops_follow_from_interference_alone_with_an_exact_lattice_solution() {
    // A constant and three single-axis cosines. No singularity in q
    // or p initially. At t = 3/4 the two level sets intersect in two
    // circles up to deformation, one in each of two parallel planes.
    let mesh = Mesh::new(24);
    let mode = |x: f64| (TAU * x / WIDTH).cos();
    let profile = |pos: V| {
        let [x, y, z] = sub(pos, mesh.offset);
        [mode(x) + mode(y), mode(z)]
    };
    let mut m = Volume::from_fn(
        mesh.side,
        mesh.h(),
        Law {
            binding: 0.,
            ..Law::default()
        },
        |pos| {
            let [a, b] = profile(pos);
            Site {
                q: [1., 0., 0.],
                p: [-1. - 0.32 * a, 0.3 + 0.9 * b, 0.],
                ..Site::default()
            }
        },
    )
    .unwrap();
    let dt = mesh.dt();
    let omega = (1. + (2. * (TAU / (2. * mesh.side as f64)).sin() / mesh.h()).powi(2)).sqrt();
    for i in 0..=6 {
        if i != 0 {
            m.step(dt).unwrap();
        }
        let mode_pair = |w: f64| {
            let theta = 2. * (w * dt / 2.).asin();
            let (s, c) = (i as f64 * theta).sin_cos();
            (c, s * dt * (1. - (w * dt / 2.).powi(2)) / theta.sin())
        };
        let (c, s) = mode_pair(1.);
        let (_, f) = mode_pair(omega);
        for (pos, v) in m.samples() {
            let [a, b] = profile(pos);
            assert!((v.q[0] - (c - s - 0.32 * f * a)).abs() < 2e-14);
            assert!((v.q[1] - (0.3 * s + 0.9 * f * b)).abs() < 2e-14);
        }
        for split in [false, true] {
            let topo = crate::curve::measure(&m, split).unwrap().topology;
            assert_eq!(topo.count, if i == 3 || i == 4 { 2 } else { 0 }, "i={i}");
            assert_eq!((topo.winding, topo.absolute, topo.coloured), (0, 0, 0));
        }
    }
}

#[test]
fn reflection_and_time_reversal_exchange_the_two_radial_preparations() {
    let m = Mesh::new(12);
    let mut v = make_packet(m, 0.5, 0, 1., Drive::Inward).unwrap();
    let outward = make_packet(m, 0.5, 0, 1., Drive::Outward).unwrap();
    for _ in 0..m.ticks * 3 {
        v.step(m.dt()).unwrap();
    }
    // Reflect y and reverse time in the dark subspace.
    let mut past = v.sites().iter();
    let mut back = Volume::from_fn(m.side, m.h(), v.law(), |_| {
        let mut s = *past.next().unwrap();
        s.q[1] *= -1.;
        s.p[0] *= -1.;
        s
    })
    .unwrap();
    for _ in 0..m.ticks * 3 {
        back.step(m.dt()).unwrap();
    }
    for (a, b) in back.sites().iter().zip(outward.sites()) {
        assert!(norm(sub(a.q, b.q)) < 1e-12);
        assert!(norm(sub(a.p, b.p)) < 1e-12);
    }
}

#[test]
fn the_first_transfer_is_predicted_by_the_curvature_of_the_kick() {
    use super::snapshot::neighbours;
    let m = Mesh::new(12);
    let dt = m.dt() / 4.;
    for beta in [0., 0.5] {
        for drive in [Drive::Inward, Drive::Outward] {
            let mut v = make_packet(m, beta, 0, 1., drive).unwrap();
            let original = v.sites().to_vec();
            v.step(dt).unwrap();
            let mut peak = 0_f64;
            for (i, s) in v.sites().iter().enumerate() {
                let lap = neighbours(i, m.side)
                    .iter()
                    .flatten()
                    .map(|&j| original[j].p[0] - original[i].p[0])
                    .sum::<f64>()
                    / m.h().powi(2);
                // Exact for one drift-kick-drift step, not the coefficient
                // of the continuous-time Taylor expansion.
                let change = -dt.powi(3) * v.law().bond_speed.powi(2) * FRAC_1_SQRT_2 * lap / 4.;
                assert!((s.spin() - original[i].spin() - change).abs() < 5e-16);
                peak = peak.max(change.abs());
            }
            assert!(peak > 1e-5);
        }
    }
}
