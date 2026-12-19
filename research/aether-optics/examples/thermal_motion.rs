//! Three free sheets with a common random stress stream. A spatially
//! uniform transverse flash heats two of them through absorption.
//! cargo run -p aether-optics --example thermal_motion -- 42

use aether_optics::{Dissipation, ElasticSheet, HeatBath, Material, ThermalFluctuations};
use std::io::{self, Write};

const DT: f64 = 0.08;
const SIDE: usize = 5;
const K: f64 = 1e-6;
// Subtract the two conserved translations and one rigid rotation.
const MODES: usize = 2 * SIDE * SIDE - 3;

fn prepare(flash: bool, surface: f64, seed: u64) -> Result<ElasticSheet<1>, &'static str> {
    let mut s = ElasticSheet::uniform(SIDE, SIDE, Material::REFERENCE, DT)?
        .with_dissipation(Dissipation {
            shear_viscosity: 0.16,
            bulk_viscosity: 0.16,
            absorption_rate: 1000.,
            conductivity: 0.05,
            ..Default::default()
        })?
        .with_two_stage_integrator()?;
    // Unit heat capacity per unit mass. Absorb one unit of work per
    // mass before opening the bath. No direct edit of temperature.
    if flash {
        s.kick_profile(|_| [std::f64::consts::SQRT_2])?;
    }
    s.advance()?;
    s.with_heat_bath(HeatBath {
        surface,
        ..Default::default()
    })?
    .with_thermal_fluctuations(ThermalFluctuations { boltzmann: K, seed })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let seed = args
        .next()
        .map(|s| s.parse::<u64>())
        .transpose()?
        .unwrap_or(42);
    if args.next().is_some() {
        return Err("thermal_motion [seed]".into());
    }
    let mut sheets = [
        prepare(false, 0., seed)?,
        prepare(true, 0., seed)?,
        prepare(true, 0.05, seed)?,
    ];
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        "time,T_dark,kinetic_T_dark,T_hot,kinetic_T_hot,T_cooling,kinetic_T_cooling,vx_cooling,vy_cooling,optical_cooling"
    )?;
    // kinetic_T columns are window means of 2*kinetic/(number of modes*k).
    // The other readings are instantaneous, in simulation units.
    let mut sum = [0.; 3];
    for tick in 1..=2000 {
        for (s, value) in sheets.iter_mut().zip(&mut sum) {
            s.advance()?;
            *value += 2. * s.balance().kinetic / (MODES as f64 * K);
        }
        if tick % 100 != 0 {
            continue;
        }
        write!(out, "{:.2}", tick as f64 * DT)?;
        for (s, value) in sheets.iter().zip(sum) {
            let b = s.balance();
            write!(out, ",{:.8},{:.8}", 1. + b.thermal / b.mass, value / 100.)?;
        }
        let [vx, vy] = sheets[2].at([2., 2.]).ok_or("centre left sheet")?.velocity;
        writeln!(out, ",{vx:.9},{vy:.9},{}", sheets[2].balance().optical)?;
        sum = [0.; 3];
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uniform_flash_alters_the_stress_variance_without_leaving_light() {
        let mut cold = prepare(false, 0., 42).unwrap();
        let mut hot = prepare(true, 0., 42).unwrap();
        let b = hot.balance();
        assert!((b.generated.absorption / b.mass - 1.).abs() < 1e-14);
        assert_eq!(b.field_energy(), 0.);
        cold.advance().unwrap();
        hot.advance().unwrap();
        // Same Gaussian draws. At small k the first kinetic work scales
        // with absolute temperature, even with constant viscosity.
        let ratio = hot.balance().kinetic / cold.balance().kinetic;
        assert!((ratio - 2.).abs() < 0.002, "K_hot/K_dark={ratio}");
        assert_eq!(hot.balance().optical, 0.);
    }
}
