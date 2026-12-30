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

/// Extra proof for an isolated record after the last admitted sample.
/// Caller must keep intercepting *all* further emissions towards C.
pub fn quiet_margin(w: &Trestle) -> Option<f64> {
    let l = w.layout();
    let s = w.sites()[2];
    if w.attached() || !l.shared || w.toward_c(0.) != 0. || s.sliding() {
        return None;
    }
    let m = l.mounts[2];
    let f = m.pair.strain(s.y);
    let z = l.half.z;
    let accel = z * s.v[2].abs() / (2. * m.mass() + z / w.rate() as f64);
    Some(
        (0..2)
            .map(|i| m.pair.drag[i] - f[i].abs() - m.pair.mass[i] * accel - 1e-14)
            .fold(f64::INFINITY, f64::min),
    )
}

#[derive(Clone, Copy, Debug)]
pub struct Hull {
    /// Enclosing absolute velocities for both sites and twice every
    /// characteristic on the direct and structural paths.
    pub range: [f64; 2],
    pub margin: [f64; 2],
}
impl Hull {
    pub fn holds(self) -> bool {
        self.margin.iter().all(|&m| m > 0.)
    }
}

/// A no-slip invariant for both floating triples after disconnection
/// from A. Requires unchanged topology and normal transmission from
/// this instant on. The lines may continue moving indefinitely.
pub fn hull(w: &Trestle) -> Option<Hull> {
    if w.fed() || w.sites[1..].iter().any(|s| s.sliding()) {
        return None;
    }
    let mut range = [
        w.sites[1].v[2].min(w.sites[2].v[2]),
        w.sites[1].v[2].max(w.sites[2].v[2]),
    ];
    for s in w.beams().skip(2) {
        s.extend_hull(&mut range)
    }
    range[0] -= 1e-14;
    range[1] += 1e-14;
    let z = w.layout.direct.map_or(0., |d| d.z);
    let beam = w.layout.half.z;
    let ports = [[0., z, beam], [if w.attached { z } else { 0. }, 0., beam]];
    let h = 1. / w.rate as f64;
    let margin = [0, 1].map(|j| {
        let m = w.layout.mounts[j + 1];
        let f = m.pair.strain(w.sites[j + 1].y);
        let z = ports[j];
        let den = 2. * m.mass() + h * z.iter().sum::<f64>();
        // The dry reactions are affine in the old speed and the
        // three incoming velocities. Extremes occur at box vertices.
        let mut slack = f64::INFINITY;
        for bits in 0_usize..16 {
            let before = range[bits & 1];
            let a = [0, 1, 2].map(|i| range[(bits >> (i + 1)) & 1]);
            let accel = (0..3).map(|i| z[i] * (a[i] - before)).sum::<f64>() / den;
            let after = before + h * accel;
            for i in 0..2 {
                let need = z[i] * (a[i] - after) * 0.5 - m.pair.mass[i] * accel - f[i];
                slack = slack.min(m.pair.drag[i] - need.abs())
            }
        }
        slack - 1e-14
    });
    Some(Hull { range, margin })
}
