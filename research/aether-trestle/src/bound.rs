//! A translating equilibrium bounds future changes of strain. Evaluate
//! from the entire mechanical world, with no feedback to its update.
use crate::{Mount, Trestle};
use aether_harp::Result;

#[derive(Debug, Clone, Copy)]
pub struct Bound {
    pub u: f64,
    pub z: [[f64; 2]; 3],
    pub field: f64,
    pub difference: f64,
    pub radius: [f64; 3],
    pub c_margin: Option<f64>,
}
impl Bound {
    pub fn interval(self, i: usize) -> [f64; 2] {
        [self.z[i][0] - self.radius[i], self.z[i][0] + self.radius[i]]
    }
    pub fn band(self, i: usize, clearance: f64) -> Option<i8> {
        let [lo, hi] = self.interval(i);
        if lo >= clearance {
            Some(1)
        } else if hi <= -clearance {
            Some(-1)
        } else if lo > -clearance && hi < clearance {
            Some(0)
        } else {
            None
        }
    }
}
// Project the two spring loads into the dry box and invert K. Back
// away from its edges and choose a dyadic point. Verify admissibility
// independently of the heuristic for selecting the centre.
fn supported(m: Mount, y: [f64; 2], inset: f64) -> [f64; 2] {
    let d = m.pair;
    let [f, g] = d.drag.map(|x| x * (1. - inset));
    let [a, b] = d.strain(y);
    let [u, v] = [a.clamp(-f, f), b.clamp(-g, g)];
    let [k, l] = d.spring;
    let c = d.link;
    let det = k * l + c * (k + l);
    let z = [((l + c) * u + c * v) / det, (c * u + (k + c) * v) / det].map(|x| {
        let grid = (1u64 << 47) as f64;
        (x * grid).round() / grid
    });
    if m.admissible(z) {
        z
    } else {
        [0.; 2]
    }
}
/// Preserve the early survey's choice of static reference. Rounding
/// could send a marginal point back to the origin and loosen its bound.
pub fn screen(w: &Trestle) -> Result<Bound> {
    against(w, 1e-9)
}
/// Allow more room for rounding the comparison state. This changes
/// no trajectory and is still only a sufficient test.
pub fn compare(w: &Trestle) -> Result<Bound> {
    against(w, 1e-6)
}
fn against(w: &Trestle, inset: f64) -> Result<Bound> {
    let layout = w.layout();
    let mounts = layout.mounts;
    let y = w.sites();
    let [m, p, _] = w.component(0.);
    let u = p / m;
    let z = std::array::from_fn(|i| supported(mounts[i], y[i].y, inset));
    let field = w.component(u)[2];
    let first = usize::from(!w.fed());
    let difference = field
        + (first..3)
            .map(|i| mounts[i].offset_energy(y[i], z[i], u))
            .sum::<f64>();
    // Padding in simulation units, not validated interval arithmetic.
    let d = difference * (1. + 1e-8) + 1e-30;
    let mut radius = mounts.map(|m| (2. * d / m.pair.stiffness()).sqrt() + 1e-14);
    if !w.fed() {
        // The tighter component bound above covers B and C. Use the
        // looser whole-world bound on A, which still owns its line.
        radius[0] = (2. * (w.difference(z, u)? * (1. + 1e-8) + 1e-30) / mounts[0].pair.stiffness())
            .sqrt()
            + 1e-14;
    }
    // With a free direct terminal, C only hears the support. Bound
    // its future inputs, including all the waves currently in flight.
    let c = mounts[2];
    let c_margin = if layout.shared && !w.attached() && !y[2].sliding() {
        let peak = w.toward_c(u).max((d / (2. * mounts[1].foot)).sqrt());
        let impedance = layout.half.z;
        let accel = impedance * (peak + (d / (2. * c.mass())).sqrt() + 1e-14)
            / (c.mass() + 0.5 * impedance / w.rate() as f64);
        let f = c.pair.strain(y[2].y);
        Some(
            (0..2)
                .map(|i| c.pair.drag[i] - f[i].abs() - c.pair.mass[i] * accel - 1e-14)
                .fold(f64::INFINITY, f64::min),
        )
    } else {
        None
    };
    Ok(Bound {
        u,
        z,
        field,
        difference,
        radius,
        c_margin,
    })
}
