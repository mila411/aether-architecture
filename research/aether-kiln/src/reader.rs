//! Material and bench setting selected on the two coarsest meshes.
//! No pulse generator or stored result is part of the contact.
use crate::{lab::WORK, Press};

pub const CAP: f64 = 465. / 64.;
pub const DOSE: f64 = WORK * 0.125;

pub const READER: Press = Press {
    mass: 8.,
    faster: 0.,
    weaker: 15.,
    limit: CAP,
};
pub const HIGH: Press = Press {
    limit: 100.,
    ..READER
};
