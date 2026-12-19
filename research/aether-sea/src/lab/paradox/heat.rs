use super::{empty, Check, Model, World};
use aether_sea::continuum::{Constraint, Region, Reservoir};

pub(super) fn heat() -> Check {
    println!("case,n,seed,contacts_per_pass,passes,modes,thermal_prediction,thermometer_mean,\
       early_mean,late_mean,final_reservoir,final_support,energy_error,drift_rms,fixed_temperature_energy");
    // Coordinates and orientation are held fixed in this experiment.
    // A second experiment in harbour allows motion between collisions.
    for n in [8, 16, 32] {
        for (tag, c, region) in [
            ("isolated", Constraint::Both, Region::Whole),
            ("local", Constraint::Free, Region::Single),
            ("transverse", Constraint::Solenoidal, Region::Whole),
            ("both", Constraint::Free, Region::Whole),
        ] {
            for seed in [37, 73, 211] {
                if tag == "isolated" && seed != 37 {
                    continue;
                }
                let mut w = World::new(
                    empty(n, 16.)?,
                    Model {
                        constraint: c,
                        ..Model::default()
                    },
                    |_| ([0.; 2], [0.; 2]),
                )?;
                let mut pool = Reservoir::new(1., seed)?;
                let (contacts, modes) = match tag {
                    "isolated" => (0, 0),
                    "local" => (1, 1),
                    "transverse" => (n * n, n * n - 1),
                    _ => (n * n, 2 * (n * n - 1)),
                };
                let mut early = 0.;
                let mut late = 0.;
                // Fixed burn-in, equal non-overlapping windows. No
                // stopping condition based on the observed temperature.
                for pass in 0..1152 {
                    pool.sweep(&mut w, region)?;
                    match pass {
                        128..640 => early += pool.energy() / 512.,
                        640.. => late += pool.energy() / 512.,
                        _ => (),
                    }
                }
                let end = w.budget()?;
                let pred = 1. / (1 + modes) as f64;
                println!(
                    "{tag},{n},{seed},{contacts},1152,{modes},{pred:.10e},{:.10e},\
                    {early:.10e},{late:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
                    0.5 * (early + late),
                    pool.energy(),
                    end.kinetic,
                    end.energy + pool.energy() - 1.,
                    end.flow.mean[0].hypot(end.flow.mean[1]),
                    0.5 * (1 + modes) as f64
                );
            }
        }
    }
    Ok(())
}
