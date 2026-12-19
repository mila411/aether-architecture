use aether_sea::continuity::{Island, Motion};
use std::f64::consts::TAU;

// Second accounting convention. Keep the order of infinitesimal
// amounts of activity on the phase circle. No tags or trajectory array.
// After the last drive the spatial mean current is exactly the spin.
// A primitive of the continuity equation therefore translates uniformly.
#[derive(Clone, Copy)]
pub(super) struct MassArc {
    start: f64,
    length: f64,
}

impl MassArc {
    pub(super) fn at(field: &Motion, a: &Island, transport: f64) -> Self {
        Self {
            start: field.cumulative(a.midpoint() - 0.5 * a.width()) - transport / TAU,
            length: field.inside(a),
        }
    }
    pub(super) fn overlap(self, other: Self) -> f64 {
        let x = (other.start - self.start).rem_euclid(1.);
        let end = x + other.length;
        (self.length.min(end) - x).max(0.) + self.length.min((end - 1.).max(0.))
    }
}
