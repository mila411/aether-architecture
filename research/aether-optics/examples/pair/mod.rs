//! Two preparations, one local equation. Separations and all diagnostics
//! below are laboratory observations. They never enter Lattice::step.
mod control;
mod gauge;
mod history;
mod horizon;
mod measure;
mod profile;
mod scan;
mod stability;
mod stress;

use super::{Lattice, Law, Mesh, Result};
use aether_optics::matter::Site;

const BASE: Mesh = Mesh::new(2, 8, 80);
const FINE: Mesh = Mesh::new(3, 12, 80);

#[derive(Clone, Copy)]
struct Pair {
    gap: usize,
    degrees: i32,
    sense: i32,
}

// Reference case for the control, perturbation and optical runs.
const COUNTER: Pair = Pair {
    gap: 10,
    degrees: 180,
    sense: -1,
};

impl Pair {
    fn new(gap: usize, degrees: i32, sense: i32) -> Self {
        assert!(sense == 1 || sense == -1);
        Self {
            gap,
            degrees,
            sense,
        }
    }

    // R(phi) diag(1, sense). Keep the cardinal symmetries exact.
    fn axes(self) -> [[f64; 2]; 2] {
        let (s, c) = match self.degrees.rem_euclid(360) {
            0 => (0., 1.),
            90 => (1., 0.),
            180 => (0., -1.),
            270 => (-1., 0.),
            _ => (self.degrees as f64).to_radians().sin_cos(),
        };
        let k = self.sense as f64;
        [[c, s], [-s * k, c * k]]
    }

    // Translate copies of a *single* history on the torus without
    // interpolation. At t=0 this also prepares the profile pair.
    fn overlay(self, single: &Lattice) -> Result<Lattice> {
        let n = single.side();
        let h = single.spacing();
        let shift = 0.5 * self.gap as f64 / h;
        if (shift - shift.round()).abs() > 1e-9 || shift >= (n / 2) as f64 {
            return Err("profile centres must be on the mesh");
        }
        let shift = shift.round() as usize;
        let [[a, b], [c, d]] = self.axes();
        let add =
            |[x, y, _]: [f64; 3], [u, v, _]: [f64; 3]| [x + a * u + c * v, y + b * u + d * v, 0.];
        let coord = |x: f64| (x / h + (n / 2) as f64).round() as usize;
        Lattice::from_fn(n, h, single.law(), |x, y| {
            let row = coord(y) * n;
            let i = coord(x);
            let l = single.sites()[row + (i + shift) % n];
            let r = single.sites()[row + (i + n - shift) % n];
            Site {
                q: add(l.q, r.q),
                p: add(l.p, r.p),
                ..Site::default()
            }
        })
    }
}

// Two finite impulses on a resting medium, 1.5 apart. Neither has a
// component towards the other centre. Radius five, disjoint drives.
fn strikes(mesh: Mesh, law: Law, pair: Option<Pair>) -> Result<Lattice> {
    drive(mesh, law, pair, [1., 0.], 0.)
}

fn drive(mesh: Mesh, law: Law, pair: Option<Pair>, axis: [f64; 2], bias: f64) -> Result<Lattice> {
    let mut space = mesh.rest(law)?;
    let d = pair.map_or(0., |p| p.gap as f64 / 2.);
    if pair.is_some() && d < 5. {
        return Err("overlapping drives");
    }
    let axes = pair.map_or([[0.; 2]; 2], Pair::axes);
    let [dx, dy] = axis.map(|x| x * d);
    let norm = (1. + bias * bias).sqrt();
    for (j, [a, b]) in axes.into_iter().enumerate() {
        if j > 0 {
            mesh.integrate(&mut space, mesh.steps * 3 / 2)?;
        }
        space.kick(|x, y, _| {
            let tap = |u: f64, v: f64| (1. - (u * u + v * v) / 25.).max(0.).powi(2);
            let left = tap(x + dx, y + dy) * (1. - bias) / norm;
            let [u, v] = if j == 0 { [left, 0.] } else { [0., left] };
            let right = tap(x - dx, y - dy) * (1. + bias) / norm;
            [u + a * right, v + b * right, 0., 0.]
        })?;
    }
    Ok(space)
}

fn number(value: Option<f64>) -> String {
    value.map(|v| format!("{v:.8}")).unwrap_or_default()
}

pub(super) fn experiment(mode: Option<&str>) -> Result {
    let detail = std::env::args().nth(3);
    match mode {
        Some("contact") => scan::run(false),
        Some("control") => control::run(),
        Some("prepared") => scan::run(true),
        Some("stress") => stress::run(),
        Some(m @ ("birth" | "spacing" | "press" | "refine")) => match detail.as_deref() {
            None => history::run(m, false),
            Some("all") => history::run(m, true),
            _ => Err("use all for every half-time sample"),
        },
        Some("gauge") => gauge::run(),
        Some("wave") => gauge::wave(),
        Some("horizon") => horizon::run(detail.as_deref()),
        Some("rim") => horizon::rim(detail.as_deref()),
        Some("modes") => horizon::modes(detail.as_deref()),
        Some("stability") => stability::run(),
        _ => Err(concat!(
            "choose contact, control, prepared, stress, birth, spacing, press, ",
            "refine, stability, horizon, rim, modes, gauge or wave"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use measure::{relative_difference, shape, Flux};
    const GRID: Mesh = Mesh::new(1, 6, 44);

    #[test]
    fn interference_is_not_a_nonlinear_interaction() -> Result {
        for beta in [0., 0.5] {
            let law = Law {
                binding: beta,
                ..Law::default()
            };
            let pair = Pair::new(12, 45, -1);
            let mut field = strikes(GRID, law, Some(pair))?;
            let mut single = strikes(GRID, law, None)?;
            GRID.advance(&mut field, 18)?;
            GRID.advance(&mut single, 18)?;
            let free = pair.overlay(&single)?;
            let delta = relative_difference(&field, &free);
            if beta == 0. {
                assert!(delta < 1e-12);
            } else {
                assert!(delta > 0.01);
            }
        }
        Ok(())
    }

    #[test]
    fn equal_kicks_can_close_or_open_the_gap() -> Result {
        let mut single = strikes(GRID, Law::default(), None)?;
        GRID.advance(&mut single, 24)?;
        for (phase, direction) in [(0, -1.), (180, 1.)] {
            let pair = Pair::new(12, phase, 1);
            let mut field = strikes(GRID, Law::default(), Some(pair))?;
            let start = field.balance();
            GRID.advance(&mut field, 24)?;
            let gap = shape(&field).gap.ok_or("one peak")?;
            let free = shape(&pair.overlay(&single)?)
                .gap
                .ok_or("one independent peak")?;
            assert!((gap - 12.) * direction > 0.2);
            assert!((gap - free) * direction > 0.2);
            assert!((field.balance().spin - start.spin).abs() < 1e-9);
        }
        Ok(())
    }

    #[test]
    fn swapping_the_phase_exchanges_the_direction_of_spin_transport() -> Result {
        let mesh = Mesh::new(1, 6, 28);
        let mut transfers = [0.; 2];
        for (result, angle) in transfers.iter_mut().zip([90, -90]) {
            let mut field = strikes(mesh, Law::default(), Some(Pair::new(12, angle, 1)))?;
            let initial = shape(&field).right;
            let mut flux = Flux::default();
            for _ in 0..mesh.steps * 24 {
                flux.step(&mut field, mesh.dt())?;
            }
            *result = shape(&field).right - initial;
            assert!(flux.seam.abs() > 0.01);
            assert!((*result - flux.middle - flux.seam).abs() < 1e-10);
        }
        assert!(transfers[0] < -0.1);
        assert!((transfers[0] + transfers[1]).abs() < 1e-10);
        Ok(())
    }

    #[test]
    fn the_same_undriven_field_reverses_both_rotations_twice() -> Result {
        // Exercise the unrestricted lattice here, with no folding and no
        // forced zero at the centre. Only the two initial drives are used.
        let mesh = Mesh::new(1, 6, 56);
        let mut field = strikes(mesh, Law::default(), Some(Pair::new(10, 180, -1)))?;
        for (duration, direction) in [(0, -1.), (68, 1.), (40, -1.)] {
            mesh.advance(&mut field, duration)?;
            let right = shape(&field).right;
            assert!(direction * right > 8.);
            assert!(field.balance().spin.abs() < 1e-9);
        }
        Ok(())
    }

    #[test]
    fn a_prepared_rotation_is_stationary_when_alone() -> Result {
        let mesh = Mesh::new(1, 6, 60);
        let mut field = profile::Profile::solve(mesh)?.single()?;
        let initial = field.clone();
        assert!(Pair::new(11, 0, 1).overlay(&field).is_err());
        mesh.advance(&mut field, 16)?;
        for (a, b) in initial.sites().iter().zip(field.sites()) {
            assert!((a.amplitude2() - b.amplitude2()).abs() < 1e-6);
        }
        assert!(shape(&field).gap.is_none());
        assert!(shape(&GRID.rest(Law::default())?).spin_gap.is_none());
        Ok(())
    }
}
