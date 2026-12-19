use super::{Lattice, Law, Mesh, Result};

// No inward tilt. The two footprints have disjoint interiors, with
// precisely zero drive on the centre line, even on the coarsest mesh.
fn pair(mesh: Mesh, binding: f64, relative: f64) -> Result<Lattice> {
    excite_pair(
        mesh,
        Law {
            binding,
            ..Law::default()
        },
        relative,
        0.,
        false,
    )
}

pub(super) fn excite_pair(
    mesh: Mesh,
    law: Law,
    relative: f64,
    twist: f64,
    vertical: bool,
) -> Result<Lattice> {
    mesh.strikes(
        law,
        |x, y| {
            let (u, v) = if vertical { (y, x) } else { (x, y) };
            let tap = |du: f64| (1. - (du * du + v * v) / 36.).max(0.).powi(2);
            let amplitude = 0.54 * (tap(u + 6.) + relative * tap(u - 6.));
            let (sin, cos) = (-twist * x).sin_cos();
            [amplitude * cos, amplitude * sin]
        },
        None,
    )
}

// Follow the spatial angle around a square of half-width three. An
// unresolved edge/vanishing amplitude is different from winding zero.
fn winding(space: &Lattice, cells: usize) -> Option<i32> {
    let r = 3 * cells;
    let n = space.side();
    let lo = n / 2 - r;
    let hi = n / 2 + r;
    let mut phase = 0.;
    let mut previous = space.sites()[lo * n + lo].q;
    for edge in 0..4 {
        for j in 1..=2 * r {
            let (x, y) = match edge {
                0 => (lo + j, lo),
                1 => (hi, lo + j),
                2 => (hi - j, hi),
                _ => (lo, hi - j),
            };
            let [a, b, _] = previous;
            let q = space.sites()[y * n + x].q;
            let dot = a * q[0] + b * q[1];
            if a * a + b * b < 1e-6 || dot <= 0. {
                return None;
            }
            phase += (a * q[1] - b * q[0]).atan2(dot);
            previous = q;
        }
    }
    Some((phase / std::f64::consts::TAU).round() as i32)
}

fn follow(mesh: Mesh, name: &str, mut space: Lattice, end: usize) -> Result {
    let initial = space.balance();
    let limit = space
        .participation_limit()
        .map(|v| format!("{v:.5}"))
        .unwrap_or_default();
    let mut max_drift = 0_f64;
    for time in 0..=end {
        if time != 0 {
            mesh.advance(&mut space, 1)?;
        }
        if time % 5 != 0 {
            continue;
        }
        let b = space.balance();
        let drift = (b.energy() / initial.energy() - 1.).abs();
        max_drift = max_drift.max(drift);
        if time % 20 != 0 {
            continue;
        }
        let core = space.balance_in(|x, y| x * x + y * y <= 36.);
        let mid = space.sites()[space.sites().len() / 2].amplitude2();
        let mut peak = 0_f64;
        let mut s2 = 0.;
        let mut s4 = 0.;
        for site in space.sites() {
            let value = site.amplitude2();
            peak = peak.max(value);
            s2 += value;
            s4 += value * value;
        }
        let area = (s2 * space.spacing()).powi(2) / s4;
        let winding = winding(&space, mesh.cells)
            .map(|n| n.to_string())
            .unwrap_or_default();
        let share = core.energy() / b.energy();
        let centre = space.balance_in(|x, y| x * x + y * y <= 9.).energy() / b.energy();
        let delta = b.spin - initial.spin;
        println!("{name},{},{},{},{time},{:.7},{:.7},{share:.7},{centre:.7},{mid:.7},{peak:.7},{area:.5},{limit},{winding},{max_drift:.3e},{delta:.3e}",
            mesh.cells,mesh.steps,mesh.width,b.energy(),b.spin);
    }
    Ok(())
}

pub(super) fn experiment() -> Result {
    println!("case,cells_per_unit,steps_per_unit,span,time,energy,spin,energy_fraction_r6,energy_fraction_r3,centre_q2,peak_q2,participation_area,initial_area_limit,winding_square3,max_rel_energy_drift,spin_change");
    let mesh = Mesh::new(2, 8, 128);
    for (name, binding, relative) in [
        ("left", 0.5, 0.),
        ("together", 0.5, 1.),
        ("opposed", 0.5, -1.),
        ("linear", 0., 1.),
        ("unequal", 0.5, 0.95),
    ] {
        follow(mesh, name, pair(mesh, binding, relative)?, 100)?;
    }
    // Same injected norm on an infinite plane, with one unit of initial
    // spatial winding in the second case. Neither is an Euler vortex.
    let law = Law::default();
    let width = 2.6;
    follow(mesh, "turning", mesh.packet(law, width, 0., None)?, 100)?;
    let winding = mesh.strikes(
        law,
        |x, y| {
            let a = 0.85 * (-(x * x + y * y) / (2. * width * width)).exp() / width;
            [a * x, a * y]
        },
        None,
    )?;
    follow(mesh, "winding", winding, 100)?;
    let mut line = mesh.rest(law)?;
    line.kick(|x, y, _| {
        [
            2_f64.sqrt() * 0.85 * (-(x * x + y * y) / (2. * width * width)).exp(),
            0.,
            0.,
            0.,
        ]
    })?;
    mesh.integrate(&mut line, mesh.steps * 3 / 2)?;
    follow(mesh, "single_axis", line, 100)?;
    for test in [
        Mesh::new(2, 16, 128),
        Mesh::new(3, 12, 128),
        Mesh::new(2, 8, 160),
    ] {
        follow(test, "together", pair(test, 0.5, 1.)?, 100)?;
    }
    Ok(())
}
