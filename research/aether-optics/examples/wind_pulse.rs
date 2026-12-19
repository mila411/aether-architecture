//! A short-arm interferometer built out of local forces. The source, mirrors
//! and detector are fixed in the laboratory. No ray times enter the evolution.
use aether_optics::{ArmLaw, LabForce, Material, Michelson, MovingPlane, Phasor, Plane, Wind};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, TAU};
use std::io::{self, Write};

struct Sample {
    time: f64,
    source: f64,
    free: f64,
    echo: [f64; 2],
}

// Place the wind along the diagonal so both axial arms cut across the mesh.
// beta uses the local propagation speed. Angles are relative to the diagonal.
fn setup(beta: f64) -> Result<(Material, Wind), &'static str> {
    let medium = Material::new(2.25, 1.)?;
    let w = medium.speed() * beta * FRAC_1_SQRT_2;
    Ok((medium, Wind::new(w, w)?))
}

fn trial(ppw: usize, beta: f64, angle: f64) -> Result<Vec<Sample>, &'static str> {
    let (medium, wind) = setup(beta)?;
    let length = 2. * ppw as f64;
    let period = ppw as f64 / medium.speed();
    let ticks = 15 * ppw; // ten periods in a uniform mesh
                          // Even a signal moving one cell per tick cannot reach an outer edge
                          // from the splitter and come back before recording stops.
    let margin = (ticks / 2 + 3) as f64 + length;
    let shift = (ticks as f64 * beta.abs() * Plane::COURANT).ceil();
    let side = (2. * margin + shift + 1.) as usize;
    let origin = margin + if beta > 0. { shift } else { 0. };
    let patch = || Plane::from_fn(side, side, |_, _| medium).map(|p| MovingPlane::new(p, wind));
    let mut free = patch()?;
    let dt = free.comoving().time_step();

    // Each arm gets the same source. A line of local restoring springs
    // makes a partially reflecting mirror of finite width, ten wavelengths.
    let mirror = |nx: f64, ny: f64| {
        let span = 5 * ppw as i32;
        let mut forces = vec![LabForce {
            x: origin,
            y: origin,
            value: 0.,
        }];
        for i in -span..=span {
            forces.push(LabForce {
                x: origin + length * nx - i as f64 * ny,
                y: origin + length * ny + i as f64 * nx,
                value: 0.,
            });
        }
        forces
    };
    let (s, c) = (angle + FRAC_PI_4).sin_cos();
    let mut arms = [(patch()?, mirror(c, s)), (patch()?, mirror(-s, c))];
    let read = |field: &MovingPlane| {
        field
            .at(origin, origin)
            .ok_or("splitter left the patch")
            .map(|u| u.displacement)
    };
    let mut history = Vec::with_capacity(ticks);
    for tick in 0..ticks {
        let time = tick as f64 * dt / period;
        let source = if time < 3. {
            (PI * time / 3.).sin().powi(4) * (TAU * time).cos()
        } else {
            0.
        };
        let direct = read(&free)?;
        let mut echo = [0.; 2];
        for ((field, forces), signal) in arms.iter_mut().zip(&mut echo) {
            *signal = read(field)? - direct;
            forces[0].value = source;
            for q in &mut forces[1..] {
                let u = field.at(q.x, q.y).ok_or("mirror left the patch")?;
                q.value = -0.8 * u.displacement;
            }
            field.advance(forces)?;
        }
        free.advance(&[LabForce {
            x: origin,
            y: origin,
            value: source,
        }])?;
        history.push(Sample {
            time,
            source,
            free: direct,
            echo,
        });
    }
    Ok(history)
}

struct Reading {
    order: f64,
    arrival: [f64; 2],
}

// Demodulate at the source frequency and also measure the temporal
// centroid of each squared echo relative to the squared source.
fn readout(trace: &[Sample]) -> Result<Reading, &'static str> {
    let mut carrier = [Phasor::default(); 2];
    let mut weight = [0.; 3];
    let mut moment = [0.; 3];
    for sample in trace {
        let (s, c) = (TAU * sample.time).sin_cos();
        for (p, u) in carrier.iter_mut().zip(sample.echo) {
            p.re += c * u;
            p.im += s * u;
        }
        for (i, u) in [sample.source, sample.echo[0], sample.echo[1]]
            .into_iter()
            .enumerate()
        {
            weight[i] += u * u;
            moment[i] += sample.time * u * u;
        }
    }
    let cross = carrier[0] * carrier[1].conjugate();
    if weight.contains(&0.) || cross.amplitude() == 0. {
        return Err("no echo to compare");
    }
    Ok(Reading {
        order: cross.phase() / TAU,
        arrival: [1, 2].map(|i| moment[i] / weight[i] - moment[0] / weight[0]),
    })
}

// Compare after measuring. One period is λ₀/c₀ and the arm is two
// wavelengths in the material at rest.
fn compare(out: &mut impl Write, ppw: usize, beta: f64, angle: f64) -> io::Result<()> {
    let measure = |theta| {
        trial(ppw, beta, theta)
            .and_then(|h| readout(&h))
            .map_err(io::Error::other)
    };
    let r = measure(angle)?;
    let q = measure(angle + FRAC_PI_2)?;
    let (medium, wind) = setup(beta).map_err(io::Error::other)?;
    let mm = Michelson::new(medium, wind, 2. * medium.speed(), 1., ArmLaw::Rigid)
        .map_err(io::Error::other)?;
    let theta = angle + FRAC_PI_4;
    let rays = mm.observe_planes(theta).map_err(io::Error::other)?;
    let turn = rays.fringes
        - mm.observe_planes(theta + FRAC_PI_2)
            .map_err(io::Error::other)?
            .fringes;
    let measured = r.order - q.order; // both within ±0.5 for these runs
    writeln!(
        out,
        "{ppw},{beta},{:.1},{},{},{},{},{},{},{},{},{}",
        angle.to_degrees(),
        r.arrival[0],
        r.arrival[1],
        rays.a.seconds() * aether_optics::C,
        rays.b.seconds() * aether_optics::C,
        r.order,
        q.order,
        measured,
        turn,
        measured - turn
    )
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {
            writeln!(out, "cells_per_wave,beta,angle_deg,centroid_a,centroid_b,ray_a,ray_b,order,rotated_order,shift,ray_shift,error")?;
            for n in [8, 12, 16, 24] {
                compare(&mut out, n, 0.25, 0.)?;
            }
            for (beta, angle) in [(0., 0.), (-0.25, 0.), (0.25, PI / 8.), (0.25, FRAC_PI_4)] {
                compare(&mut out, 12, beta, angle)?;
            }
        }
        [flag] if flag == "--trace" => {
            writeln!(
                out,
                "time_periods,source,no_mirror,echo_a,echo_b,bright,dark"
            )?;
            for row in trial(16, 0.25, 0.).map_err(io::Error::other)? {
                let [a, b] = row.echo;
                writeln!(
                    out,
                    "{},{},{},{a},{b},{},{}",
                    row.time,
                    row.source,
                    row.free,
                    (a + b) / 2.,
                    (a - b) / 2.
                )?;
            }
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "wind_pulse [--trace]",
            ))
        }
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echoes_emerge_only_after_emission_and_a_still_medium_is_balanced() {
        let trace = trial(8, 0., 0.).unwrap();
        assert!(trace.iter().take(8).all(|r| r.echo == [0.; 2]));
        assert!(trace
            .iter()
            .any(|r| r.source == 0. && r.echo[0].abs() > 1e-3));
        let reading = readout(&trace).unwrap();
        assert!(reading.order.abs() < 1e-12);
        assert!((reading.arrival[0] - reading.arrival[1]).abs() < 1e-12);
    }

    #[test]
    fn finer_moving_mesh_improves_both_round_trip_and_phase_measurements() {
        let (medium, wind) = setup(0.25).unwrap();
        let mm = Michelson::new(medium, wind, 2. * medium.speed(), 1., ArmLaw::Rigid).unwrap();
        let expected = mm.observe_planes(FRAC_PI_4).unwrap().fringes;
        let mut previous = [1.; 3];
        for ppw in [8, 12] {
            let a = readout(&trial(ppw, 0.25, 0.).unwrap()).unwrap();
            let b = readout(&trial(ppw, 0.25, FRAC_PI_2).unwrap()).unwrap();
            let errors = [
                (a.order - b.order - 2. * expected).abs(),
                (a.arrival[0] - a.arrival[1] - expected).abs(),
                (b.arrival[1] - b.arrival[0] - expected).abs(),
            ];
            assert!(a.order > 0. && b.order < 0.);
            for (error, last) in errors.into_iter().zip(previous) {
                assert!(error < last, "current error {error}, previous {last}");
            }
            previous = errors;
        }
        assert!(previous.into_iter().all(|error| error < 0.02));
    }
}
