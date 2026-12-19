//! Probe the same evolving medium with the scalar optical coordinate w.
//! A symmetric source permits an exact mirror check on two receivers.
use super::{
    echo::Turn,
    math::*,
    medium::{with_support, Mesh, WIDTH},
    snapshot::consensus,
    Result,
};
use aether_optics::matter::{Law, Volume};

const SOURCE: V = [-4.5, 0., 0.35];

pub(super) fn envelope(d: V) -> f64 {
    (1. - dot(d, d) / 6.25).max(0.).powi(3)
}

fn launch(m: &mut Volume, epsilon: f64) -> Result {
    m.kick(|p, _| [0., 0., 0., epsilon * envelope(sub(p, SOURCE))])
}

// Trilinear interpolation of the optical velocity and the local tilt.
// All receivers lie strictly inside the cube.
fn receiver(m: &Volume, y: f64) -> [f64; 2] {
    let n = m.side();
    let taps = [1., y, 0.65].map(|u| {
        let j = u / m.spacing() + 0.5 * (n - 1) as f64;
        let k = j.floor() as usize;
        [(k, 1. - j.fract()), (k + 1, j.fract())]
    });
    let mut read = [0.; 2];
    for (k, c) in taps[2] {
        for (j, b) in taps[1] {
            for (i, a) in taps[0] {
                let s = m.sites()[(k * n + j) * n + i];
                read[0] += a * b * c * s.rate;
                read[1] += a * b * c * s.q[2];
            }
        }
    }
    read
}

fn prepare_probe(mut mesh: Mesh, case: &str, coupling: f64) -> Result<Volume> {
    mesh.offset[1] = 0.;
    with_support(
        mesh,
        Law {
            coupling,
            ..Law::default()
        },
        case,
        3.,
        WIDTH,
    )
}

fn record(mesh: Mesh, case: &str, g: f64, eps: f64, delay: usize) -> Result {
    let mut v = prepare_probe(mesh, case, g)?;
    for _ in 0..delay * mesh.ticks {
        v.step(mesh.dt())?;
    }
    observe(mesh, v, case, eps, delay)
}

fn observe(mesh: Mesh, mut v: Volume, case: &str, eps: f64, delay: usize) -> Result {
    let g = v.law().coupling;
    let signature = consensus(&v);
    let b = v.balance();
    if b.light != 0. {
        return Err("expected an optically dark preparation");
    }
    launch(&mut v, eps)?;
    let incident = v.balance().light;
    for i in 0..=9 * mesh.ticks {
        if i > 0 {
            v.step(mesh.dt())?;
        }
        let [plus, z] = receiver(&v, 1.25);
        let [minus, _] = receiver(&v, -1.25);
        let [mid, _] = receiver(&v, 0.);
        println!("{case},{},{},{g},{eps},{delay},{:.10},{:.13e},{:.11},{:.11},{signature},{:.13e},{:.13e},{:.13e},{:.13e}",
            mesh.side,mesh.ticks,i as f64*mesh.dt(),incident,b.energy(),b.spin,
            plus/eps,minus/eps,mid/eps,z/eps);
    }
    Ok(())
}

fn memory(mesh: Mesh, g: f64, eps: f64) -> Result {
    let mut v = prepare_probe(mesh, "linked", g)?;
    for _ in 0..10 * mesh.ticks {
        v.step(mesh.dt())?;
    }
    // Two continuations of precisely the same displacement field, each
    // with the same kinetic energy and reversed spin density at every site.
    for turn in [Turn::All, Turn::Angular] {
        let mut state = v.clone();
        state.kick(|_, s| turn.impulse(0., s))?;
        observe(mesh, state, turn.label().0, eps, 10)?;
    }
    Ok(())
}

pub fn experiment(name: Option<&str>) -> Result {
    println!("case,side,ticks,coupling,epsilon,launch,elapsed,incident,energy0,spin0,agreement0,loops0,link0,fox0,plus,minus,mid,tilt_plus");
    if name == Some("memory") {
        for n in [48, 72, 96] {
            let mesh = Mesh::new(n);
            memory(mesh, 0.2, 0.01)?;
            memory(mesh, 0.2, 0.001)?;
            if n == 48 {
                memory(mesh, 0., 0.01)?;
            }
        }
        return memory(
            Mesh {
                side: 108,
                width: 36.,
                ..Mesh::new(72)
            },
            0.2,
            0.01,
        );
    }
    if name == Some("padded") {
        for n in [48, 72, 96] {
            let mesh = Mesh {
                side: 3 * n / 2,
                width: 36.,
                ..Mesh::new(n)
            };
            for case in ["linked", "reversed", "erased", "conjugate"] {
                record(mesh, case, 0.2, 0.01, 10)?;
            }
        }
        return Ok(());
    }
    let mesh = match name {
        None | Some("check") => Mesh::new(24),
        Some("coarse") => Mesh::new(48),
        Some("fine") => Mesh::new(72),
        Some("verify") => Mesh::new(96),
        _ => return Err("choose check, coarse, fine, verify, padded or memory"),
    };
    for delay in [0, 10] {
        for case in ["linked", "reversed", "conjugate", "erased", "uniform"] {
            record(mesh, case, 0.2, 0.01, delay)?;
        }
        if mesh.side == 24 {
            break;
        }
        for case in ["linked", "reversed", "erased"] {
            record(mesh, case, 0.2, 0.001, delay)?;
        }
    }
    for case in ["linked", "reversed", "erased"] {
        record(mesh, case, 0., 0.01, 0)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_keeps_the_old_initial_values_in_the_central_box() {
        let m = Mesh::new(24);
        let a = prepare_probe(m, "linked", 0.2).unwrap();
        let b = prepare_probe(
            Mesh {
                width: 36.,
                side: 36,
                ..m
            },
            "linked",
            0.2,
        )
        .unwrap();
        for (i, s) in a.sites().iter().enumerate() {
            let j = ((i / 576 + 6) * 36 + i / 24 % 24 + 6) * 36 + i % 24 + 6;
            assert_eq!(s, &b.sites()[j]);
        }
    }

    #[test]
    fn the_two_memory_probes_start_with_equal_flux_and_opposite_amplitude_rates() {
        let mesh = Mesh::new(24);
        let mut a = prepare_probe(mesh, "linked", 0.2).unwrap();
        for _ in 0..10 * mesh.ticks {
            a.step(mesh.dt()).unwrap();
        }
        let mut b = a.clone();
        a.kick(|_, s| Turn::All.impulse(0., s)).unwrap();
        b.kick(|_, s| Turn::Angular.impulse(0., s)).unwrap();
        assert!(a.spin_fluxes().eq(b.spin_fluxes()));
        let mut maximum = 0_f64;
        for (s, t) in a.sites().iter().zip(b.sites()) {
            assert_eq!(s.q, t.q);
            assert!((s.spin() - t.spin()).abs() < 1e-13);
            assert!((dot(s.p, s.p) - dot(t.p, t.p)).abs() < 1e-13);
            assert!((dot(s.q, s.p) + dot(t.q, t.p)).abs() < 1e-13);
            maximum = maximum.max(dot(s.q, s.p).abs());
        }
        assert!(maximum > 0.01);
    }

    #[test]
    fn conjugation_flips_spin_but_the_two_receivers_cannot_tell() {
        let mesh = Mesh::new(24);
        let mut a = prepare_probe(mesh, "linked", 0.2).unwrap();
        let mut b = prepare_probe(mesh, "conjugate", 0.2).unwrap();
        let mut mirror = prepare_probe(mesh, "reversed", 0.2).unwrap();
        assert_eq!(a.balance().spin, -b.balance().spin);
        for (left, right) in a.sites().iter().zip(mirror.sites()) {
            assert!((left.amplitude2() - right.amplitude2()).abs() < 1e-14);
        }
        for v in [&mut a, &mut b, &mut mirror] {
            launch(v, 0.01).unwrap();
        }
        for _ in 0..26 {
            for v in [&mut a, &mut b, &mut mirror] {
                v.step(mesh.dt()).unwrap();
            }
            for y in [-1.25, 0., 1.25] {
                let [signal, tilt] = receiver(&a, y);
                assert_eq!([signal, tilt], receiver(&b, y));
                assert!((signal - receiver(&mirror, -y)[0]).abs() < 1e-15);
            }
        }
        assert!(receiver(&a, 1.25)[0].abs() > 1e-8);
    }
}
