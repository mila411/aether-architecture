use super::{Lattice, Law, Mesh, Result};

fn flash(space: &mut Lattice, frequency: f64) -> Result {
    space.kick(|x, y, _| {
        let dx = x + 9.;
        let r2 = dx * dx + y * y;
        let pulse = 0.1 * (-r2 / 8.).exp() * (frequency * dx).cos();
        [0., 0., 0., pulse]
    })
}

fn compare(mesh: Mesh, g: f64, frequency: Option<f64>) -> Result {
    let law = Law {
        coupling: g,
        ..Law::default()
    };
    let mut dark = mesh.packet(law, 2.6, 0., None)?;
    mesh.advance(&mut dark, 12)?;
    let mut sample = dark.clone();
    let mut empty = mesh.rest(law)?;
    let (name, k) = if let Some(k) = frequency {
        flash(&mut empty, k)?;
        flash(&mut sample, k)?;
        ("incident", k)
    } else {
        // Change only an internal velocity. No transverse field is added.
        sample.kick(|_, _, s| [0., 0., 0.15 * s.q[0], 0.])?;
        ("tip", 0.)
    };
    let input = sample.balance().energy() - dark.balance().energy();
    for time in (0..=28).step_by(4) {
        if time != 0 {
            mesh.advance(&mut sample, 4)?;
            mesh.advance(&mut dark, 4)?;
            if frequency.is_some() {
                mesh.advance(&mut empty, 4)?;
            }
        }
        let b = sample.balance();
        let baseline = dark.balance();
        let isolated = empty.balance();
        let gained = (b.internal - baseline.internal) / input;
        let near = |x: f64, y: f64| x * x + y * y <= 36.;
        let core = sample.balance_in(near);
        let core_gain = (core.internal - dark.balance_in(near).internal) / input;
        let outside = (b.light - core.light) / input;
        let delta = (b.energy() - baseline.energy()) / input - 1.;
        let relative = delta
            - if frequency.is_some() {
                isolated.light / input - 1.
            } else {
                0.
            };
        println!("{name},{},{},{g},{k},{time},{input:.9},{gained:.7},{core_gain:.7},{:.7},{outside:.7},{:.7},{delta:.4e},{relative:.4e}",
            mesh.cells,mesh.steps,b.light/input,isolated.light/input);
    }
    Ok(())
}

pub(super) fn experiment() -> Result {
    println!("case,cells_per_unit,steps_per_unit,g,k,time,input,extra_internal,extra_internal_r6,light,light_outside_r6,empty_light,closure_error,control_subtracted_error");
    let mesh = Mesh::new(2, 8, 72);
    for g in [0., 0.2, 0.45] {
        for k in [None, Some(1.)] {
            compare(mesh, g, k)?;
        }
    }
    for k in [0.5, 1.5] {
        compare(mesh, 0.45, Some(k))?;
    }
    for refined in [Mesh::new(2, 16, 72), Mesh::new(3, 12, 72)] {
        for k in [None, Some(1.)] {
            compare(refined, 0.45, k)?;
        }
    }
    Ok(())
}

// Each excitation alone is optically dark. They touch only at their zero
// contour. Both kicks occur once at t=0, with neither w nor w-dot driven.
fn dark_pair(mesh: Mesh, name: &str, law: Law, axes: [usize; 2]) -> Result {
    let mut space = mesh.rest(law)?;
    space.kick(|x, y, _| {
        let mut drive = [0.; 4];
        for (axis, dx) in axes.into_iter().zip([x + 6., x - 6.]) {
            drive[axis] += 1.1 * (1. - (dx * dx + y * y) / 36.).max(0.).powi(2);
        }
        drive
    })?;
    let initial = space.balance().energy();
    for time in (0..=48).step_by(8) {
        if time > 0 {
            mesh.advance(&mut space, 8)?;
        }
        let b = space.balance();
        let outside = space.balance_in(|x, y| x * x + y * y > 144.);
        let kinetic = 0.5
            * space.spacing().powi(2)
            * space
                .samples()
                .filter(|(x, y, _)| x * x + y * y > 144.)
                .map(|(_, _, s)| s.rate * s.rate)
                .sum::<f64>();
        println!(
            "{name},{},{},{time},{initial:.8},{:.9},{:.9},{:.9},{:.9}",
            mesh.cells,
            mesh.steps,
            b.light / initial,
            outside.light / initial,
            kinetic / initial,
            b.energy() / initial - 1.
        );
    }
    Ok(())
}

pub(super) fn overlap() -> Result {
    println!("drive,cells_per_unit,steps_per_unit,time,input,light_fraction,outside_r12,transverse_kinetic_outside_r12,relative_energy_change");
    let law = Law {
        coupling: 0.45,
        ..Law::default()
    };
    let mesh = Mesh::new(2, 16, 80);
    dark_pair(mesh, "xx", law, [0, 0])?;
    dark_pair(mesh, "zz", law, [2, 2])?;
    dark_pair(
        mesh,
        "xz_no_coupling",
        Law {
            coupling: 0.,
            ..law
        },
        [0, 2],
    )?;
    dark_pair(mesh, "xz_no_binding", Law { binding: 0., ..law }, [0, 2])?;
    for variant in [mesh, Mesh::new(2, 32, 80), Mesh::new(3, 24, 80)] {
        dark_pair(variant, "xz", law, [0, 2])?;
    }
    Ok(())
}
