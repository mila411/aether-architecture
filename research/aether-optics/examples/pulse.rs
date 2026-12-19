//! A point source in a 2D world. Observe the same two points in three
//! worlds, first without a material change and then with two different ones.
use aether_optics::{Material, Plane, PointForce};
use std::f64::consts::{PI, TAU};
use std::io::{self, Write};

const SOURCE: usize = 112;
const UPSTREAM: usize = 130;
const BOUNDARY: usize = 152;
const DOWNSTREAM: usize = 186;
const Y: usize = 128;
const TICKS: usize = 216;

fn run(b: Material) -> Result<Vec<[f64; 3]>, &'static str> {
    let mut space = Plane::from_fn(
        312,
        257,
        |x, _| {
            if x < BOUNDARY {
                Material::REFERENCE
            } else {
                b
            }
        },
    )?;
    let dt = space.time_step();
    let mut samples = Vec::with_capacity(TICKS);
    for tick in 0..TICKS {
        let periods = tick as f64 * dt / 20.;
        if periods < 3. {
            let value = (PI * periods / 3.).sin().powi(2) * (TAU * periods).sin();
            space.advance(&[PointForce {
                x: SOURCE,
                y: Y,
                value,
            }])?;
        } else {
            space.advance(&[])?;
        }
        samples.push([
            space.tick() as f64 * dt,
            space.at(UPSTREAM, Y).unwrap().displacement,
            space.at(DOWNSTREAM, Y).unwrap().displacement,
        ]);
    }
    Ok(samples)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let uniform = run(Material::REFERENCE)?;
    let dense = run(Material::new(2.25, 1.)?)?;
    let soft = run(Material::new(1., 4. / 9.)?)?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out,"time,upstream_uniform,upstream_delta_dense,upstream_delta_soft,downstream_uniform,downstream_dense,downstream_soft")?;
    // The upstream difference isolates the disturbance caused by the
    // material change. This is a control experiment, not a source label.
    for (([t, u, v], [td, ud, vd]), [ts, us, vs]) in uniform.into_iter().zip(dense).zip(soft) {
        assert_eq!((td, ts), (t, t));
        writeln!(out, "{t},{u},{},{},{v},{vd},{vs}", ud - u, us - u)?;
    }
    out.flush()?;
    Ok(())
}
