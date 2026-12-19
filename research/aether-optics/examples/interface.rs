//! Print measured plane-wave scattering as CSV. No files, clock or renderer.
//! cargo run -p aether-optics --example interface -- 1 1 2.25 1 30
use aether_optics::{scatter, Material};
use std::io::{self, Write};

const PPW: usize = 360;
const USAGE: &str = "interface [--sweep | RHO_A G_A RHO_B G_B DEGREES]";

fn experiment(
    out: &mut impl Write,
    a: Material,
    b: Material,
    degrees: f64,
    gap: Option<usize>,
) -> io::Result<()> {
    // Two cells at each open end suffice for the flux probes. In a gap
    // experiment the last half-space returns to A after a finite layer of B.
    let mut cells = vec![a; 2];
    if let Some(n) = gap {
        cells.extend(std::iter::repeat_n(b, n));
        cells.extend([a; 2]);
    } else {
        cells.extend([b; 2]);
    }
    let s = scatter(&cells, PPW, degrees.to_radians()).map_err(io::Error::other)?;
    let phase = (s.reflectance > 1e-12).then(|| s.reflection_at(1.5).phase());
    let angle = |rad: Option<f64>| rad.map(|x| x.to_degrees().to_string()).unwrap_or_default();
    writeln!(
        out,
        "{},{},{},{},{},{degrees},{},{},{},{},{},{},{}",
        a.density(),
        a.shear_modulus(),
        b.density(),
        b.shear_modulus(),
        gap.map(|n| (n as f64 / PPW as f64).to_string())
            .unwrap_or_default(),
        angle(s.reflected_angle),
        angle(s.transmitted_angle),
        s.reflectance,
        s.transmittance,
        s.reflectance + s.transmittance - 1.,
        angle(phase),
        s.decay_length.map(|x| x.to_string()).unwrap_or_default()
    )
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, USAGE);
    let parse = |s: &str| s.parse::<f64>().map_err(|_| invalid());
    let material =
        |rho, g| Material::new(rho, g).map_err(|s| io::Error::new(io::ErrorKind::InvalidInput, s));
    let mut out = io::BufWriter::new(io::stdout().lock());
    if matches!(args.as_slice(), [flag] if flag=="--help" || flag=="-h") {
        return writeln!(out, "{USAGE}");
    }
    writeln!(out, "rho_a,G_a,rho_b,G_b,gap_lambda0,incident_deg,reflected_deg,transmitted_deg,R,T,R_plus_T_minus_1,phase_deg,decay_lambda0")?;
    let a = Material::REFERENCE;
    let dense = material(2.25, 1.)?;
    let soft = material(1., 4. / 9.)?;
    let same_speed = material(2., 2.)?;
    let matched = material(1.5, 2. / 3.)?;
    let gaps = [PPW / 8, PPW / 4, PPW / 2, PPW];
    match args.as_slice() {
        [] => {
            for b in [a, dense, soft, same_speed, matched] {
                for angle in [0., 30.] {
                    experiment(&mut out, a, b, angle, None)?;
                }
            }
            experiment(&mut out, dense, a, 50., None)?;
            for width in gaps {
                experiment(&mut out, dense, a, 50., Some(width))?;
            }
        }
        [flag] if flag == "--sweep" => {
            let media = [a, dense, soft, same_speed, matched];
            for angle in 0..90 {
                for left in media {
                    for right in media {
                        experiment(&mut out, left, right, angle as f64, None)?;
                    }
                }
                for width in gaps {
                    experiment(&mut out, dense, a, angle as f64, Some(width))?;
                }
            }
        }
        [rho_a, g_a, rho_b, g_b, theta] => {
            let a = material(parse(rho_a)?, parse(g_a)?)?;
            let b = material(parse(rho_b)?, parse(g_b)?)?;
            experiment(&mut out, a, b, parse(theta)?, None)?;
        }
        _ => return Err(invalid()),
    }
    out.flush()
}
