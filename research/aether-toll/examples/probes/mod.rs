//! Physical queries selected on the 256-strip screen. Their intended
//! answers never enter the equations. Bit order in the archive is ++, -+, --.
use aether_toll::instrument::Probe;

pub const PHASES: [f64; 4] = [0., 0.25, 13. / 32., 21. / 32.];
pub const SELECTED: [Probe; 8] = [
    Probe::new(0., 0.125, 0.0625),
    Probe::new(0.21875, 0.5, 0.1484375),
    Probe::new(0.65625, 0.375, 0.1796875),
    Probe::new(0.46875, 0.375, 0.1796875),
    Probe::new(0., 0.375, 0.2109375),
    Probe::new(0.15625, 0.25, 0.2890625),
    Probe::new(0., 0.125, 0.5390625),
    Probe::new(0.3125, 0.25, 0.625),
];
