//! Free evolution after one excitation. No prescribed velocity field,
//! observers in the update, or further external work.
//! cargo run -p aether-optics --example elastic -- [light|swirl]
use aether_optics::{ElasticSheet, Material};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "light".into());
    let mut sheet =
        ElasticSheet::<1>::uniform(13, 11, Material::REFERENCE, 0.005).map_err(io::Error::other)?;
    match (mode.as_str(), args.next()) {
        ("light", None) => sheet
            .impulse([6., 5.], [0., 0.], [0.4])
            .map_err(io::Error::other)?,
        ("swirl", None) => {
            // Equal and opposite forces in a couple, zero net linear momentum.
            for (point, kick) in [
                ([7., 5.], [0., 0.2]),
                ([5., 5.], [0., -0.2]),
                ([6., 6.], [-0.2, 0.]),
                ([6., 4.], [0.2, 0.]),
            ] {
                sheet.impulse(point, kick, [0.]).map_err(io::Error::other)?;
            }
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "elastic [light|swirl]",
            ))
        }
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out,"tick,time,vx,vy,density,divergence,vorticity,light,kinetic,strain,optical,relative_energy_error,px,py,angular_momentum,min_area_ratio")?;
    let initial = sheet.balance().energy();
    for step in 0..=1000 {
        if step > 0 {
            sheet.advance().map_err(io::Error::other)?;
        }
        if step % 10 == 0 {
            let p = sheet
                .at([6.4, 5.15])
                .ok_or_else(|| io::Error::other("probe outside material"))?;
            let b = sheet.balance();
            writeln!(
                out,
                "{},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                step,
                step as f64 * sheet.time_step(),
                p.velocity[0],
                p.velocity[1],
                p.material.density(),
                p.divergence,
                p.vorticity,
                p.light[0],
                b.kinetic,
                b.strain,
                b.optical,
                b.energy() / initial - 1.,
                b.momentum[0],
                b.momentum[1],
                b.angular_momentum,
                b.min_area_ratio
            )?;
        }
    }
    out.flush()
}
