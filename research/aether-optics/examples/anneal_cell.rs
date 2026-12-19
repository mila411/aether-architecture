//! A small, fully local recovery experiment. Wait for the light to
//! dissipate before splitting each history into equal-age specimens.
//! All units and the larger experiment are described in docs/notes/ANNEALING.md.
use aether_optics::{
    Annealing, BondExchange, Compaction, Dissipation, ElasticSheet, HeatBath, Material,
    ThermalFeedback, ThermalFluctuations, Viscoplasticity,
};

type Sheet = ElasticSheet<1>;
const DT: f64 = 0.1;
const PULSE: f64 = 0.2;
const DELAY: usize = 400;
const REPAIR: f64 = 50.;

#[derive(Clone, Copy)]
struct MaterialLaw {
    memory: bool,
    activation: f64,
    feedback: bool,
    onset: f64,
}

const MOBILE: MaterialLaw = MaterialLaw {
    memory: true,
    activation: 6.,
    feedback: false,
    onset: 0.,
};

fn sample(
    law: MaterialLaw,
    writes: bool,
    noise: ThermalFluctuations,
) -> Result<Sheet, &'static str> {
    let mut s = Sheet::uniform(6, 5, Material::REFERENCE, DT)?
        .with_dissipation(Dissipation {
            shear_viscosity: 0.5,
            bulk_viscosity: 0.5,
            optical_viscosity: 0.18,
            absorption_rate: 0.35,
            conductivity: 0.05,
            ..Default::default()
        })?
        .with_heat_bath(HeatBath {
            surface: 0.025,
            ..Default::default()
        })?
        .with_viscoplasticity(Viscoplasticity {
            shear_time: 1.1,
            yield_strain: law.onset,
            compaction: Some(Compaction {
                time: 1.1,
                yield_compression: 0.0002,
                limit: 0.12,
            }),
        })?
        .with_bond_exchange(BondExchange {
            mechanical: 0.,
            optical: 0.8,
            cohesion: 0.0003,
            rate: 1. / REPAIR,
            activation: law.activation,
        })?
        .with_thermal_fluctuations(noise)?
        .with_two_stage_integrator()?;
    if law.memory {
        s = s.with_annealing(Annealing {
            shear_memory: 0.025,
            area_memory: 0.025,
            activation: law.activation,
        })?;
    }
    if law.feedback {
        s = s.with_thermal_feedback(ThermalFeedback {
            expansion: 0.03,
            modulus_slope: 2.,
            viscosity_slope: 1.,
        })?;
    }
    if writes {
        s.kick_with_work(0, PULSE, |p| if p == [2, 2] { 1. } else { 0. })?;
    }
    for _ in 0..DELAY {
        s.advance()?;
    }
    Ok(s)
}

struct Reading {
    rest: f64,
    compact: f64,
    shape: f64,
    free: f64,
    order: f64,
    local_free: f64,
    local_temperature: f64,
}

fn inspect(s: &Sheet) -> Reading {
    let mut shape = 0.;
    let mut rest = 0.;
    let mut compact = 0.;
    let mut order = 0.;
    let mut free = 0.;
    let mut local_free = 0.;
    for e in s.deformation_elements() {
        shape += e.shear * e.shear;
        rest += e.rest_shear * e.rest_shear;
        compact += (1. - e.rest_area_ratio).powi(2);
    }
    for b in s.bond_cells() {
        free += b.unbound();
        order += (b.bound[0] - b.bound[1]).powi(2);
        if b.cell == [2, 2] {
            local_free = b.unbound();
        }
    }
    let mut local_temperature = 1.;
    for y in 2..=3 {
        for x in 2..=3 {
            local_temperature += s.thermal_node(x, y).unwrap().temperature_rise() * 0.25;
        }
    }
    Reading {
        rest: (rest / 40.).sqrt(),
        compact: (compact / 40.).sqrt(),
        shape: (shape / 40.).sqrt(),
        free: free / 20.,
        order: (order / 20.).sqrt(),
        local_free,
        local_temperature,
    }
}

fn main() -> Result<(), &'static str> {
    println!("material,seed,writes,heat,elapsed,optical,wind,thermal,shape,rest,compact,free,orientation,local_t,local_free,\
activation_time,predicted_free,hardening,bond_energy,shear_work,compact_work,recovery_work,exchange_work,bath,entropy,balance_error");
    let irreversible = MaterialLaw {
        memory: false,
        ..MOBILE
    };
    let coupled = MaterialLaw {
        feedback: true,
        ..MOBILE
    };
    for (name, law, writes) in [
        ("one_way", irreversible, true),
        ("mobile", MOBILE, true),
        (
            "constant",
            MaterialLaw {
                activation: 0.,
                ..MOBILE
            },
            true,
        ),
        (
            "yield",
            MaterialLaw {
                onset: 0.0002,
                ..MOBILE
            },
            true,
        ),
        ("coupled", coupled, true),
        ("dark", coupled, false),
        ("noise_one_way", irreversible, false),
        ("noise_mobile", MOBILE, false),
    ] {
        let random = name.starts_with("noise_");
        for seed in 1..=if random { 3 } else { 1 } {
            let initial = sample(
                law,
                writes,
                ThermalFluctuations {
                    boltzmann: if random { 1e-6 } else { 0. },
                    seed,
                },
            )?;
            for &rise in if random { &[0.][..] } else { &[0., 0.25][..] } {
                let mut s = initial.clone();
                let heat = s.deposit_heat(|_, node| node.capacity * rise)?;
                let start = inspect(&s);
                let mut activation_time = 0.;
                let mut last = 0.;
                for k in 0..=3200 {
                    if k > 0 {
                        s.advance()?;
                    }
                    let r = inspect(&s);
                    // Independent trapezoidal estimate of the local thermal
                    // clock. Exact prediction in the limit of a dark sample
                    // with zero in-plane stiffness of the diagonal springs.
                    let rate = (law.activation * (1. - 1. / r.local_temperature)).exp();
                    if k > 0 {
                        activation_time += 0.5 * DT * (last + rate);
                    }
                    last = rate;
                    if k % 50 != 0 {
                        continue;
                    }
                    let b = s.balance();
                    let error = b.accounted_energy() - heat - if writes { PULSE } else { 0. };
                    let predicted = start.local_free * (-activation_time / REPAIR).exp();
                    let values = [
                        heat,
                        k as f64 * DT,
                        b.optical,
                        (2. * b.kinetic / b.mass).sqrt(),
                        b.thermal,
                        r.shape,
                        r.rest,
                        r.compact,
                        r.free,
                        r.order,
                        r.local_temperature,
                        r.local_free,
                        activation_time,
                        predicted,
                        b.hardening,
                        b.bond_storage,
                        b.generated.plastic_shear,
                        b.generated.compaction,
                        b.generated.decompaction,
                        b.generated.rearrangement,
                        b.exchange.net(),
                        b.total_entropy_change(),
                        error,
                    ];
                    print!("{name},{seed},{}", usize::from(writes));
                    for v in values {
                        print!(",{v}");
                    }
                    println!();
                }
            }
        }
    }
    Ok(())
}
