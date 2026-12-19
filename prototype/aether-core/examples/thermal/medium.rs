//! Shared physical conditions for the frame and pulse-train experiments.
use aether_optics::{Dissipation, ElasticSheet, HeatBath, Material, ThermalFeedback};
use std::f64::consts::FRAC_PI_2;

pub const GAIN: f64 = 0.005;
pub const WORK: f64 = 0.24;
pub const PROBE_WORK: f64 = 0.00017;
pub const CAPACITY: f64 = 0.1;
pub const EDGE: usize = 19;
pub const Y: [f64; 2] = [4., 10.];
pub const ACTIVE: ThermalFeedback = ThermalFeedback {
    expansion: 0.03,
    modulus_slope: 2.,
    viscosity_slope: 1.,
};

pub fn traffic(side: usize, x: f64, y: f64) -> f64 {
    let (x, y) = (x - 10., y - Y[side]);
    (FRAC_PI_2 * x).cos()
        * (FRAC_PI_2 * y).cos()
        * (-0.5 * ((x / 3.).powi(2) + (y / 2.6).powi(2))).exp()
}

pub fn probe(x: f64) -> f64 {
    let x = (x - 3.) / 1.1;
    x * (-0.5 * x * x).exp()
}

// Scale = reference cells per physical length. A face scales as s²,
// an edge as s, time as s. Thus a surface conductance scales as 1/s
// and the conductance per rim length is unchanged.
pub fn sheet<const N: usize>(
    law: ThermalFeedback,
    scale: usize,
    dt: f64,
    conductivity: f64,
    bath: HeatBath,
    from_right: bool,
) -> Result<ElasticSheet<N>, &'static str> {
    sheet_with_viscosity(
        law,
        scale,
        dt,
        conductivity,
        bath,
        from_right,
        Rheology {
            mechanical: 0.16,
            relaxation: 0.,
        },
    )
}

/// Vary the mechanical viscosities and optical relaxation time independently.
pub struct Rheology {
    pub mechanical: f64,
    pub relaxation: f64,
}

pub fn sheet_with_viscosity<const N: usize>(
    law: ThermalFeedback,
    scale: usize,
    dt: f64,
    conductivity: f64,
    bath: HeatBath,
    from_right: bool,
    rheology: Rheology,
) -> Result<ElasticSheet<N>, &'static str> {
    sheet_with_lambda(
        law,
        scale,
        dt,
        conductivity,
        bath,
        from_right,
        (rheology, 1.),
    )
}

/// Keep the shear modulus fixed while varying the resistance to changes of area.
pub fn sheet_with_lambda<const N: usize>(
    law: ThermalFeedback,
    scale: usize,
    dt: f64,
    conductivity: f64,
    bath: HeatBath,
    from_right: bool,
    (
        Rheology {
            mechanical,
            relaxation,
        },
        lambda_ratio,
    ): (Rheology, f64),
) -> Result<ElasticSheet<N>, &'static str> {
    let s = scale as f64;
    ElasticSheet::from_fn(
        24 * scale + 1,
        14 * scale + 1,
        lambda_ratio,
        dt * s,
        |_, _| Material::REFERENCE,
    )?
    .with_dissipation_fn(|x, _| {
        // Move the absorbing strip with the receiver side.
        // Its physical rate profile is the same on every mesh.
        let x = if from_right { 24 * scale - 1 - x } else { x };
        let depth = (x / scale + 1).saturating_sub(EDGE);
        Dissipation {
            specific_heat: CAPACITY,
            conductivity: conductivity * s,
            shear_viscosity: mechanical * s,
            bulk_viscosity: mechanical * s,
            optical_viscosity: 0.10 * s,
            optical_relaxation_time: relaxation * s,
            absorption_rate: 0.6 * depth as f64 / s,
        }
    })?
    .with_thermal_feedback(law)?
    .with_heat_bath(HeatBath {
        surface: bath.surface / s,
        radiation: bath.radiation / s,
        edge: bath.edge,
    })
}
