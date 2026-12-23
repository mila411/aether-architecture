//! A second local load. Expansion sets a moving yield threshold.
//! No credit, clock, distinguished phase or comparison across shocks.
use crate::{Field, Flux, Result};

impl Flux {
    /// Constant along one flight because the inverse square roots
    /// in the jump cancel those in the geometric mean of the slopes.
    pub fn span(self) -> Option<f64> {
        if self.jump > 0. && self.left > 0. && self.right > 0. {
            Some(if self.left == self.right {
                self.jump / self.left
            } else {
                self.jump / (self.left.sqrt() * self.right.sqrt())
            })
        } else {
            None
        }
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Deformation {
    pub work: f64,
    pub heat: f64,
    pub onset: Option<f64>,
}

/// Take excess over a local jump of ell * sqrt(left * right), only
/// during bilateral expansion. Onset is an outside diagnostic.
pub fn gauge(mut u: Field, ell: f64) -> Result<Deformation> {
    if !(ell > 0. && ell.is_finite()) {
        return Err("positive material span required");
    }
    let initial = u.energy();
    let steady = 0.5 * u.momentum().powi(2) / u.period();
    let mut y = Deformation::default();
    let mut t = 0f64;
    loop {
        let f = u.flight()?;
        for (i, &g) in f.fluxes().iter().enumerate() {
            let energy = f.capacity(i);
            let mut work = 0.;
            if let Some(span) = g.span() {
                if !span.is_finite() || span <= 0. {
                    return Err("unresolved span");
                }
                if span > ell {
                    let r = ell / span;
                    work = energy * ((span - ell) / span) * (1. + r + r * r);
                    if !(work > 0. && work.is_finite() && t.is_finite()) {
                        return Err("unresolved deformation");
                    }
                    y.onset.get_or_insert(t);
                }
            }
            y.work += work;
            y.heat += (energy - work).max(0.);
        }
        let Some(v) = f.next()? else { break };
        t += f.duration().unwrap();
        u = v;
    }
    let total = steady + y.work + y.heat;
    if !total.is_finite() || (total - initial).abs() > 1e-8 * initial {
        return Err("unresolved deformation balance");
    }
    Ok(y)
}
