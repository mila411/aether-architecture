//! A turn in a material aether, then a modern two-port readout at each mark.
//! All times are in seconds. All phase biases and fringe orders are cycles.
use aether_optics::{ArmLaw, Material, Michelson, Photon, Port, Probabilities, Wind};
use std::f64::consts::TAU;
use std::io::{self, Write};

const USAGE: &str =
    "michelson [--events] [RHO G WX_OVER_C0 WY_OVER_C0 ARM_M LAMBDA0_NM [rigid|contracted [tone|marked|SIGMA_PERIODS]]]";
const SHOTS: usize = 8192;

fn configure(args: &[String], events: bool) -> Result<(Michelson, Photon), &'static str> {
    let default = if events {
        Photon::gaussian(1.)?
    } else {
        Photon::MONOCHROMATIC
    };
    if args.is_empty() {
        let mm = Michelson::new(
            Material::REFERENCE,
            Wind::new(1e-4, 0.)?,
            11.,
            550e-9,
            ArmLaw::Rigid,
        )?;
        return Ok((mm, default));
    }
    if !(6..=8).contains(&args.len()) {
        return Err(USAGE);
    }
    let value = |i: usize| args[i].parse::<f64>().map_err(|_| USAGE);
    let m = Material::new(value(0)?, value(1)?)?;
    let wind = Wind::new(value(2)?, value(3)?)?;
    let law = match args.get(6).map(String::as_str) {
        None | Some("rigid") => ArmLaw::Rigid,
        Some("contracted") => ArmLaw::Contracted,
        _ => return Err(USAGE),
    };
    let photon = match args.get(7).map(String::as_str) {
        None => default,
        Some("tone") if events => return Err("time stamps require a finite packet"),
        Some("tone") => default,
        Some("marked") => default.marked(),
        Some(_) => Photon::gaussian(value(7)?)?,
    };
    let mm = Michelson::new(m, wind, value(4)?, value(5)? * 1e-9, law)?;
    Ok((mm, photon))
}

// Local, fixed-seed xorshift64 stream for reproducible shot noise.
fn uniform(state: &mut u64) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 11) as f64 / (1u64 << 53) as f64
}

fn expose(p: Probabilities, state: &mut u64) -> Result<usize, &'static str> {
    let mut dark = 0;
    for _ in 0..SHOTS {
        let u = uniform(state);
        dark += usize::from(p.detect(u)? == Port::Dark);
    }
    Ok(dark)
}

// Only the two measured counts enter here. Suppress phases when the
// contrast is comparable with shot noise. This is a readout convention.
fn count_phase(dark: usize, shifted: usize) -> Option<f64> {
    let contrast = |d| 1. - 2. * d as f64 / SHOTS as f64;
    let (x, y) = (contrast(dark), contrast(shifted));
    (x.hypot(y) > 5. / (SHOTS as f64).sqrt()).then(|| y.atan2(x) / TAU)
}

fn record(out: &mut impl Write, mm: Michelson, photon: Photon) -> io::Result<()> {
    let mut rng = 0x616574686572;
    let mut last = None::<f64>;
    let mut shift = Some(0.);
    writeln!(out, "angle_deg,a_out_s,a_back_s,b_out_s,b_back_s,delay_s,fringes,quarter_turn,p_dark,p_dark_minus_quarter,phase_mod_1,shots_per_bias,dark_clicks,dark_clicks_minus_quarter,plane_fringes,spot_offset_a_m,count_shift_from_start")?;
    for j in 0..=16 {
        let angle = TAU * j as f64 / 16.;
        let obs = mm.observe(angle).map_err(io::Error::other)?;
        let turn = mm.quarter_turn(angle).map_err(io::Error::other)?;
        let plane = mm.observe_planes(angle).map_err(io::Error::other)?;
        let [x, y] = plane.a.mirror_m;
        let offset = (x - obs.a.mirror_m[0]).hypot(y - obs.a.mirror_m[1]);
        let p = photon.ports(&obs, 0.).map_err(io::Error::other)?;
        let q = photon.ports(&obs, -0.25).map_err(io::Error::other)?;
        let phase = p.phase_with(q).map(|x| x.to_string()).unwrap_or_default();
        let dark = expose(p, &mut rng).map_err(io::Error::other)?;
        let shifted = expose(q, &mut rng).map_err(io::Error::other)?;
        if let Some(current) = count_phase(dark, shifted) {
            if let Some(previous) = last {
                // Assumes the order changes by < half a cycle per mark.
                let step = previous - current;
                shift = shift.map(|sum| sum + (step - step.round()));
            }
            last = Some(current);
        } else {
            shift = None; // the cumulative count is no longer identifiable
        }
        let tracked = shift.map(|x| x.to_string()).unwrap_or_default();
        writeln!(
            out,
            "{:.1},{},{},{},{},{},{},{turn},{},{},{phase},{SHOTS},{dark},{shifted},{},{offset},{tracked}",
            angle.to_degrees(),
            obs.a.outward.seconds,
            obs.a.inward.seconds,
            obs.b.outward.seconds,
            obs.b.inward.seconds,
            obs.delay_s,
            obs.fringes,
            p.dark,
            q.dark,
            plane.fringes,
        )?;
    }
    Ok(())
}

fn events(out: &mut impl Write, mm: Michelson, packet: Photon) -> io::Result<()> {
    let mut rng = 0x616574686572;
    writeln!(out, "angle_deg,bias_cycles,trial,offset_periods,port")?;
    for j in 0..=16 {
        let angle = TAU * j as f64 / 16.;
        let obs = mm.observe(angle).map_err(io::Error::other)?;
        for bias in [0., -0.25] {
            for trial in 1..=32 {
                let u = std::array::from_fn(|_| uniform(&mut rng));
                let click = packet.click(&obs, bias, u).map_err(io::Error::other)?;
                writeln!(
                    out,
                    "{:.1},{bias},{trial},{},{:?}",
                    angle.to_degrees(),
                    click.time_periods,
                    click.port
                )?;
            }
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    if matches!(args.as_slice(), [x] if x == "--help" || x == "-h") {
        return writeln!(out, "{USAGE}");
    }
    let timed = args.first().is_some_and(|s| s == "--events");
    let (mm, photon) = configure(&args[usize::from(timed)..], timed)
        .map_err(|s| io::Error::new(io::ErrorKind::InvalidInput, s))?;
    if timed {
        events(&mut out, mm, photon)?;
    } else {
        record(&mut out, mm, photon)?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_stamped_trials_follow_the_packet_density_and_port_marginal() {
        let (mm, _) = configure(&[], true).unwrap();
        let obs = mm.observe(0.).unwrap();
        let sigma = 0.17;
        let packet = Photon::gaussian(sigma).unwrap();
        let expected = packet.ports(&obs, -0.25).unwrap();
        let n = 32768;
        let mut rng = 0x616574686572;
        let (mut mean, mut square, mut dark) = (0., 0., 0);
        for _ in 0..n {
            let u = std::array::from_fn(|_| uniform(&mut rng));
            let click = packet.click(&obs, -0.25, u).unwrap();
            mean += click.time_periods;
            square += click.time_periods.powi(2);
            dark += usize::from(click.port == Port::Dark);
        }
        assert!((mean / n as f64).abs() < 0.004);
        assert!((square / n as f64 - sigma * sigma - obs.fringes.powi(2) / 4.).abs() < 0.002);
        assert!((dark as f64 / n as f64 - expected.dark).abs() < 0.008);
    }

    #[test]
    fn intermediate_marks_disambiguate_a_shift_larger_than_one_fringe() {
        for (mode, visible) in [("tone", true), ("marked", false)] {
            let args = ["2.25", "1", "0.0001", "0", "11", "550", "rigid", mode].map(String::from);
            let (mm, packet) = configure(&args, false).unwrap();
            let mut csv = Vec::new();
            record(&mut csv, mm, packet).unwrap();
            let csv = String::from_utf8(csv).unwrap();
            let field = csv.lines().nth(5).unwrap().rsplit(',').next().unwrap();
            if visible {
                assert!((field.parse::<f64>().unwrap() - 1.35).abs() < 0.01);
            } else {
                assert_eq!(field, "");
            }
        }
    }

    #[test]
    fn sampled_counts_recover_the_historical_model_shift_without_using_the_times() {
        let (mm, input) = configure(&[], false).unwrap();
        let mut csv = Vec::new();
        record(&mut csv, mm, input).unwrap();
        let csv = String::from_utf8(csv).unwrap();
        assert_eq!(csv.lines().count(), 18);
        let measure = |j: usize| {
            let row = csv
                .lines()
                .nth(j + 1)
                .unwrap()
                .split(',')
                .collect::<Vec<_>>();
            let contrast = |i: usize| 1. - 2. * row[i].parse::<f64>().unwrap() / SHOTS as f64;
            contrast(13).atan2(contrast(12)) / TAU
        };
        assert!((measure(0) - measure(4) - 0.4).abs() < 0.01);
    }
}
