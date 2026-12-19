//! Compare local weak-light transport with straight, uniform Wind::flight.
//! All times and lengths are in reference units, even on a refined mesh.
use aether_optics::{ElasticSheet, LightDrag, LightProbes, Material, Wind};
use std::io::{self, Write};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn measure(out: &mut dyn Write, scale: usize, index: f64, fraction: f64) -> Result<()> {
    let s = scale as f64;
    let medium = Material::new(index * index, 1.)?;
    let wind = Wind::new(fraction * medium.speed(), 0.)?;
    let dt = 0.125 * index;
    let mut sheet = ElasticSheet::<1>::uniform(82 * scale + 1, 8 * scale + 1, medium, dt)?;
    sheet.boost(wind)?;
    let middle = if index == 1. {
        LightDrag::new(0.5)?
    } else {
        LightDrag::fresnel(index)?
    };
    let drag = [LightDrag::NONE, middle, LightDrag::FULL];
    let mut probes = LightProbes::launch(&sheet, drag, 0.1 * s * s, |[x, _]| {
        (-0.5 * ((x as f64 / s - 41.) / 3.).powi(2)).exp()
    })?;
    let mut sum = [[0.; 3]; 2];
    let mut moment = sum;
    let mut peak = sum;
    let mut peak_time = sum;
    // Two fixed receivers, 18 units either side of a Gaussian source.
    // Stop after both direct arrivals, before the end reflections return.
    for tick in 1..=248 * scale {
        probes.advance(&mut sheet)?;
        let time = tick as f64 * dt / s;
        for (j, x) in [23., 59.].into_iter().enumerate() {
            let reading = probes
                .at(&sheet, [x * s, 4. * s])
                .ok_or("receiver outside sheet")?;
            for (m, rate) in reading.rate.into_iter().enumerate() {
                let weight = rate * rate;
                moment[j][m] += weight * time;
                sum[j][m] += weight;
                if weight > peak[j][m] {
                    peak[j][m] = weight;
                    peak_time[j][m] = time;
                }
            }
        }
    }
    for (j, direction) in [-1., 1.].into_iter().enumerate() {
        for (m, law) in drag.into_iter().enumerate() {
            let expected = law
                .wind(wind)
                .flight(medium, [18. * direction, 0.])?
                .phase_speed;
            let centroid = moment[j][m] / sum[j][m];
            let speed = 18. / centroid;
            if !speed.is_finite() {
                return Err("no direct arrival".into());
            }
            writeln!(
                out,
                "{scale},{index},{},{direction},{},{expected},{speed},{},{centroid},{}",
                wind.components()[0],
                law.fraction(),
                speed - expected,
                peak_time[j][m]
            )?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut scale = 1;
    let mut index = 1.;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--scale" => scale = args.next().ok_or("missing scale")?.parse()?,
            "--index" => index = args.next().ok_or("missing index")?.parse()?,
            _ => return Err("local_wind [--scale 1|2|4|8] [--index 1..2]".into()),
        }
    }
    if !matches!(scale, 1 | 2 | 4 | 8) || !(1.0..=2.).contains(&index) {
        return Err("unsupported scale or index".into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        "scale,index,wind,direction,drag,expected,speed,error,centroid,peak_time"
    )?;
    for fraction in [0.12, -0.12, 0.] {
        measure(&mut out, scale, index, fraction)?;
    }
    Ok(out.flush()?)
}
