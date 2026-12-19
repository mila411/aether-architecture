//! Does the rotating pair persist in the absence of nonlinear contact?
//! Compare two histories of the same age, with and without interaction,
//! for both choices of the local spring. No length or mark is required.
use super::{measure::relative_difference, strikes, Lattice, Law, Mesh, Result, COUNTER};

struct Reading {
    energy: f64,
    fraction: f64,
    right: f64,
    peak: f64,
}

impl Reading {
    fn of(s: &Lattice) -> Self {
        let energy = s.balance().energy();
        let core = s.balance_in(|x, y| x * x + y * y <= 100.);
        let mut right = 0.;
        let mut peak = 0_f64;
        for (x, y, site) in s.samples() {
            if x * x + y * y <= 100. {
                peak = peak.max(site.spin().abs());
                if x >= 0. {
                    right += site.spin() * if x == 0. { 0.5 } else { 1. };
                }
            }
        }
        Self {
            energy,
            fraction: core.energy() / energy,
            right: right * s.spacing().powi(2),
            peak,
        }
    }
}

fn follow(
    mesh: Mesh,
    beta: f64,
    end: usize,
    mut observe: impl FnMut(usize, Reading, Reading, f64),
) -> Result {
    let law = Law {
        binding: beta,
        ..Law::default()
    };
    let mut together = strikes(mesh, law, Some(COUNTER))?;
    let mut alone = strikes(mesh, law, None)?;
    for time in (0..=end).step_by(4) {
        if time > 0 {
            mesh.advance(&mut together, 4)?;
            mesh.advance(&mut alone, 4)?;
        }
        let superposed = COUNTER.overlay(&alone)?;
        let residual = relative_difference(&together, &superposed);
        observe(
            time,
            Reading::of(&together),
            Reading::of(&superposed),
            residual,
        );
    }
    Ok(())
}

pub(super) fn run() -> Result {
    let mesh = Mesh::new(2, 8, 128);
    println!("cells_per_unit,steps_per_unit,span,beta,time,field_residual,energy,energy_fraction_r10,q_right_r10,max_spin_r10,independent_energy,independent_fraction_r10,independent_q_right_r10,independent_max_spin_r10");
    for beta in [0.5, 0.] {
        follow(mesh, beta, 224, |t, a, b, residual| {
            println!("{},{},{},{beta},{t},{residual:.6e},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8}",
                mesh.cells, mesh.steps, mesh.width,a.energy,a.fraction,a.right,a.peak,b.energy,b.fraction,b.right,b.peak);
        })?;
    }
    Ok(())
}

#[test]
fn the_linear_counter_rotating_drives_superpose_after_wrapping() -> Result {
    follow(Mesh::new(1, 6, 24), 0., 32, |_, a, b, residual| {
        assert!(residual < 1e-12);
        assert!((a.right - b.right).abs() < 1e-10);
        assert!((a.fraction - b.fraction).abs() < 1e-11);
    })
}
