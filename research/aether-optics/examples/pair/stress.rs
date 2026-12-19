//! Where does the initial impulse come from? This continuum diagnostic
//! reads only the cut between two prepared dark profiles. It is never
//! evaluated by the integrator. At release the outer seam is quiet.
use super::{
    measure::relative_momentum, profile::Profile, Lattice, Mesh, Pair, Result, BASE, FINE,
};

fn cut(space: &Lattice) -> [f64; 4] {
    let h = space.spacing();
    let n = space.side();
    let law = space.law();
    let sites = space.sites();
    let mut total = [0.; 4];
    for j in 0..n {
        let k = j * n + n / 2;
        let s = sites[k].amplitude2();
        total[3] -= 0.5 * h * s * (1. + law.binding * s * (s - 2.));
        for axis in 0..2 {
            let dx = (sites[k + 1].q[axis] - sites[k - 1].q[axis]) / (2. * h);
            let dy = (sites[(k + n) % (n * n)].q[axis]
                - sites[(k + n * (n - 1)) % (n * n)].q[axis])
                / (2. * h);
            total[0] += 0.5 * h * sites[k].p[axis].powi(2);
            total[1] += 0.5 * h * (law.bond_speed * dx).powi(2);
            total[2] -= 0.5 * h * (law.bond_speed * dy).powi(2);
        }
    }
    total
}

// Time reversal changes the sign of both the starting momentum and
// the momentum one step before release.
fn rate(initial: &Lattice, dt: f64) -> Result<f64> {
    let mut forward = initial.clone();
    let mut reverse = initial.clone();
    reverse.kick(|_, _, s| [-2. * s.p[0], -2. * s.p[1], 0., 0.])?;
    forward.step(dt)?;
    reverse.step(dt)?;
    Ok((relative_momentum(&forward) + relative_momentum(&reverse)) / (2. * dt))
}

pub(super) fn run() -> Result {
    println!("cells_per_unit,steps_per_unit,gap,phase_degrees,right_sense,kinetic,normal,tangential,potential,stress_integral,dp_rel_dt");
    for grid in [BASE, FINE, Mesh::new(4, 16, 80), Mesh::new(6, 24, 80)] {
        let single = Profile::solve(grid)?.single()?;
        for d in [10, 12, 14, 16] {
            for sign in [1, -1] {
                for phase in [0, 90, 180] {
                    let field = Pair::new(d, phase, sign).overlay(&single)?;
                    let terms = cut(&field);
                    let [kin, x, y, pot] = terms;
                    let measured = rate(&field, grid.dt())?;
                    println!("{},{},{d},{phase},{sign},{kin:.9},{x:.9},{y:.9},{pot:.9},{:.9},{measured:.9}",grid.cells,grid.steps,terms.iter().sum::<f64>());
                }
            }
        }
    }
    Ok(())
}

#[test]
fn stress_is_an_independent_diagnostic_of_the_initial_response() -> Result {
    let mesh = Mesh::new(2, 8, 64);
    let single = Profile::solve(mesh)?.single()?;
    for (angle, sign) in [(0, -1.), (180, 1.)] {
        let pair = Pair::new(12, angle, 1).overlay(&single)?;
        let force = cut(&pair).iter().sum::<f64>();
        let actual = rate(&pair, mesh.dt())?;
        assert!(force * sign > 0.);
        assert!((actual / force - 1.).abs() < 0.04);
    }
    Ok(())
}
