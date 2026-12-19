//! Compare the full field with the translated sum of two freely evolved
//! histories at the *same* age. No force is inferred from a moving maximum.
use super::{
    measure::{relative_difference, relative_momentum, shape, Flux},
    number,
    profile::Profile,
    strikes, Law, Mesh, Pair, Result, BASE, FINE,
};

const END: usize = 24;

fn group(mesh: Mesh, prepared: bool, linear: bool, gaps: &[usize], phases: &[i32]) -> Result {
    let law = Law {
        binding: if linear { 0. } else { 0.5 },
        ..Law::default()
    };
    let (initial, residual) = if prepared {
        let p = Profile::solve(mesh)?;
        (p.single()?, format!("{:.2e}", p.residual))
    } else {
        (strikes(mesh, law, None)?, String::new())
    };
    let mut single = initial.clone();
    mesh.advance(&mut single, END)?;
    let single_change = initial
        .sites()
        .iter()
        .zip(single.sites())
        .map(|(a, b)| (a.amplitude2() - b.amplitude2()).abs())
        .fold(0., f64::max);
    for &gap in gaps {
        for sense in [1, -1] {
            for &degrees in phases {
                let pair = Pair::new(gap, degrees, sense);
                let free0 = pair.overlay(&initial)?;
                let mut field = if prepared {
                    free0.clone()
                } else {
                    strikes(mesh, law, Some(pair))?
                };
                let start = field.balance();
                let a = shape(&field);
                let delta0 = relative_difference(&field, &free0);
                let p0 = relative_momentum(&field);
                let mut flux = Flux::default();
                for _ in 0..mesh.steps * END {
                    flux.step(&mut field, mesh.dt())?;
                }
                let end = field.balance();
                let b = shape(&field);
                let free = pair.overlay(&single)?;
                let independent = shape(&free);
                let extra = b.gap.zip(independent.gap).map(|(x, y)| x - y);
                let dp = relative_momentum(&field) - p0;
                let dfree = relative_momentum(&free) - relative_momentum(&free0);
                let difference = relative_difference(&field, &free);
                let transfer = b.right - a.right;
                let free_transfer = independent.right - shape(&free0).right;
                let closure = transfer - flux.middle - flux.seam;
                let total_drift = end.momentum[0] - start.momentum[0];
                let mode = if prepared { "profile" } else { "strikes" };
                println!(
                    "{mode},{},{},{},{},{gap},{degrees},{sense},{END},{},{},{},{},{},{:.6},{p0:.8},{dp:.8},{dfree:.8},{:.8},{transfer:.8},{free_transfer:.8},{:.8},{:.3e},{closure:.2e},{delta0:.3e},{difference:.6e},{:.8},{:.8},{:.8},{:.3e},{:.2e},{total_drift:.3e},{residual},{single_change:.3e}",
                    mesh.cells,mesh.steps,mesh.width,law.binding,
                    number(a.gap),number(b.gap),number(independent.gap),number(extra),
                    number(b.spin_gap),b.valley,a.right,flux.middle,flux.seam,
                    start.energy(),start.spin,start.momentum[0],end.energy()/start.energy()-1.,end.spin-start.spin
                );
            }
        }
    }
    Ok(())
}

pub(super) fn run(prepared: bool) -> Result {
    println!("seed,cells_per_unit,steps_per_unit,span,beta,gap,phase_degrees,right_sense,time,length0,length,independent_length,extra_length,spin_length,valley,p_rel0,dp_rel,independent_dp_rel,q_right0,dq_right,independent_dq_right,central_flux,seam_flux,flux_residual,initial_residual,field_residual,energy0,spin0,p_x0,energy_drift,spin_change,p_x_change,profile_residual,single_amplitude2_drift");
    group(
        BASE,
        prepared,
        false,
        &[10, 12, 14, 16],
        &[-135, -90, -45, 0, 45, 90, 135, 180],
    )?;
    let phases = [0, 90, 180];
    if !prepared {
        group(BASE, false, true, &[10, 14], &phases)?;
    }
    for mesh in [Mesh::new(2, 16, 80), FINE] {
        group(mesh, prepared, false, &[10, 14], &phases)?;
    }
    Ok(())
}
