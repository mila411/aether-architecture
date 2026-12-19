//! One flash on 30 nodes, then free cooling with no readers or resets.
//! Compare a recoverable distortion, a relaxed one and a locked-in stress.
use aether_optics::{
    Dissipation, ElasticSheet, HeatBath, Material, ThermalFeedback, Viscoplasticity,
};

type Sheet = ElasticSheet<1>;

fn flash(onset: Option<f64>) -> Result<Sheet, &'static str> {
    let mut sheet = Sheet::uniform(6, 5, Material::REFERENCE, 0.1)?
        .with_dissipation(Dissipation {
            shear_viscosity: 0.5,
            bulk_viscosity: 0.5,
            optical_viscosity: 0.18,
            absorption_rate: 0.35,
            conductivity: 0.05,
            ..Default::default()
        })?
        .with_heat_bath(HeatBath {
            surface: 0.3,
            ..Default::default()
        })?
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.1,
            modulus_slope: 0.9,
            viscosity_slope: 0.8,
        })?
        .with_two_stage_integrator()?;
    if let Some(yield_strain) = onset {
        sheet = sheet.with_viscoplasticity(Viscoplasticity {
            yield_strain,
            ..Viscoplasticity::maxwell(1.1)
        })?;
    }
    sheet.kick_with_work(0, 0.2, |p| if p == [2, 2] { 1. } else { 0. })?;
    Ok(sheet)
}

#[derive(Default)]
struct Peak {
    temperature: f64,
    shear: f64,
    rest: f64,
    elastic: f64,
    area: f64,
}

fn measure(s: &Sheet) -> Peak {
    let mut p = Peak::default();
    let [w, h] = s.dimensions();
    for y in 0..h {
        for x in 0..w {
            p.temperature = p
                .temperature
                .max(s.thermal_node(x, y).unwrap().temperature_rise().abs());
        }
    }
    for e in s.deformation_elements() {
        p.shear = p.shear.max(e.shear);
        p.rest = p.rest.max(e.rest_shear);
        p.elastic = p.elastic.max(e.elastic_shear);
        p.area = p.area.max((1. - e.area_ratio).abs());
    }
    p
}

fn main() -> Result<(), &'static str> {
    println!("law,time,optical,max_temperature,kinetic,strain,max_shear,max_rest,max_elastic,max_area_change,shear_work,accounted");
    for (name, onset) in [
        ("elastic", None),
        ("maxwell", Some(0.)),
        ("yield", Some(0.001)),
    ] {
        let mut s = flash(onset)?;
        for k in 1..=3200 {
            s.advance()?;
            if [10, 40, 100, 400, 800, 1600, 3200].contains(&k) {
                let b = s.balance();
                let p = measure(&s);
                println!(
                    "{name},{},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",
                    k as f64 * s.time_step(),
                    b.optical,
                    p.temperature,
                    b.kinetic,
                    b.strain,
                    p.shear,
                    p.rest,
                    p.elastic,
                    p.area,
                    b.generated.plastic_shear,
                    b.accounted_energy()
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dark_cold_sheet_can_remember_shape_without_significant_stress() -> Result<(), &'static str>
    {
        for onset in [None, Some(0.), Some(0.001)] {
            let mut s = flash(onset)?;
            for _ in 0..800 {
                s.advance()?;
            }
            let b = s.balance();
            let p = measure(&s);
            assert!(b.optical < 1e-14 && b.kinetic < 1e-11 && p.temperature < 1e-7);
            assert!((b.accounted_energy() - 0.2).abs() < 1e-4);
            if onset.is_none() {
                assert!(p.shear < 1e-7 && p.rest == 0.);
            } else {
                assert!(p.shear > 1e-3 && p.rest > 1e-3);
                if onset == Some(0.) {
                    assert!(p.elastic < 1e-6 && b.strain < 1e-9);
                } else {
                    assert!(p.elastic > 1e-4 && p.elastic < 0.001 && b.strain > 1e-7);
                }
            }
        }
        Ok(())
    }
}
