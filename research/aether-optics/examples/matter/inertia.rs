use super::{Lattice, Law, Mesh, Result};

// Two definitions of position. The second includes diffuse outgoing spin.
fn centres(space: &Lattice) -> [f64; 2] {
    let mut sum = [0.; 2];
    let mut moment = [0.; 2];
    for (x, _, s) in space.samples() {
        for (i, w) in [s.amplitude2().powi(2), s.spin()].into_iter().enumerate() {
            sum[i] += w;
            moment[i] += w * x;
        }
    }
    [moment[0] / sum[0], moment[1] / sum[1]]
}

// Ordinary least squares with one sample per unit of time.
fn slope(trace: &[[f64; 2]], axis: usize) -> f64 {
    let centre = 0.5 * (trace.len() - 1) as f64;
    let (mut cov, mut var) = (0., 0.);
    for (i, p) in trace.iter().enumerate() {
        let t = i as f64 - centre;
        cov += t * p[axis];
        var += t * t;
    }
    cov / var
}

// A local odd pressure pulse, no direct translation of the profile.
pub(super) fn pressure(space: &mut Lattice, width: f64, strength: f64) -> Result {
    space.kick(|x, y, s| {
        let f = strength * x * (-(x * x + y * y) / (2. * width * width)).exp();
        [f * s.q[0], f * s.q[1], f * s.q[2], 0.]
    })
}

fn push(mesh: Mesh, mut space: Lattice, width: f64, age: usize, strength: f64) -> Result {
    let before = space.balance();
    pressure(&mut space, width, strength)?;
    let start = space.balance();
    let impulse = start.momentum[0] - before.momentum[0];
    let mut trace = vec![centres(&space)];
    let mut drift = 0_f64;
    for t in 1..=40 {
        mesh.advance(&mut space, 1)?;
        trace.push(centres(&space));
        if t % 4 == 0 {
            drift = drift.max((space.balance().momentum[0] - start.momentum[0]).abs());
        }
    }
    let velocity = slope(&trace, 0);
    let early = slope(&trace[..21], 0);
    let late = slope(&trace[20..], 0);
    let spin_velocity = slope(&trace, 1);
    let retained = space
        .balance_in(|x, y| (x - trace[40][0]).powi(2) + y * y <= 36.)
        .energy()
        / space.balance().energy();
    let mass = if strength == 0. || velocity.abs() < 1e-12 {
        String::new()
    } else {
        format!("{:.6}", impulse / velocity)
    };
    println!("{},{},{width},{age},{strength},{:.7},{impulse:.8},{drift:.8},{:.8},{velocity:.8},{early:.8},{late:.8},{spin_velocity:.8},{mass},{retained:.7}",
        mesh.cells,mesh.steps,before.energy(),trace[40][0]-trace[0][0]);
    Ok(())
}

pub(super) fn experiment() -> Result {
    println!("cells_per_unit,steps_per_unit,width,age,push,energy_before,impulse,max_abs_momentum_drift,displacement40,v_0_40,v_0_20,v_20_40,v_spin,m_response,energy_fraction_r6");
    for (mesh, width) in [
        (Mesh::new(2, 8, 72), 2.6),
        (Mesh::new(2, 8, 72), 3.3),
        (Mesh::new(2, 16, 72), 2.6),
        (Mesh::new(3, 12, 72), 2.6),
    ] {
        let mut space = mesh.packet(Law::default(), width, 0., None)?;
        mesh.advance(&mut space, 12)?;
        for strength in [0., 0.04, -0.04, 0.08] {
            push(mesh, space.clone(), width, 12, strength)?;
        }
    }
    let mesh = Mesh::new(2, 8, 72);
    for (age, strength) in [
        (4, 0.04),
        (8, 0.04),
        (16, 0.04),
        (20, 0.04),
        (12, 0.25),
        (12, -0.25),
    ] {
        let mut space = mesh.packet(Law::default(), 2.6, 0., None)?;
        mesh.advance(&mut space, age)?;
        push(mesh, space, 2.6, age, strength)?;
    }
    Ok(())
}

#[test]
fn a_pressure_impulse_preserves_the_local_spin_and_moves_the_pattern() -> Result {
    let mesh = Mesh::new(1, 6, 36);
    let mut right = mesh.packet(Law::default(), 2.6, 0., Some(16.))?;
    mesh.advance(&mut right, 12)?;
    let mut left = right.clone();
    pressure(&mut right, 2.6, 0.25)?;
    for (a, b) in right.sites().iter().zip(left.sites()) {
        assert_eq!(a.q, b.q);
        assert!((a.spin() - b.spin()).abs() < 1e-12);
    }
    pressure(&mut left, 2.6, -0.25)?;
    let [p, _] = right.balance().momentum;
    assert!(p > 0.);
    assert!((p + left.balance().momentum[0]).abs() < 1e-12);
    mesh.advance(&mut left, 16)?;
    mesh.advance(&mut right, 16)?;
    let (l, r) = (centres(&left), centres(&right));
    assert!(l[0] < -0.5 && r[0] > 0.5);
    assert!((r[0] + l[0]).abs() < 1e-11);
    Ok(())
}
