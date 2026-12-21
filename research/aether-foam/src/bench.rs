//! Calibrations for the laboratory. Never called by a material update.
use super::*;

/// Incident amplitude on an unloaded site for the same stored energy as
/// a paid drive of amplitude four. Both sites start at rest. Uses the
/// standard pressure and conversion and a fully returning two-mode load.
pub fn unpaid_drive(quantum: f64) -> f64 {
    let law = Material::engine();
    let mut m = Motion::default();
    let y = Material { quantum, ..law }.encounter(&mut m, Beam::new(H * 4., false), true);
    assert!(y.paid());
    let k = (m.energy() / (1. - law.conversion)).sqrt();
    let p = law.pressure;
    (k / (2. * p - k * p * p)).sqrt()
}
