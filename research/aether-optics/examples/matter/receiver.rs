//! Does the material clock itself register illumination? Drive only the
//! transverse field in a distant annulus. There is no detector threshold,
//! active reply or new impulse after that. Reflection symmetry keeps the
//! centre still. A second, unlit history is for the experimenter only.
use super::{Lattice, Law, Mesh, Result};
use aether_optics::matter::Clock;

#[derive(Clone, Copy)]
struct Tick {
    turn: f64,
    tilt: f64,
    phase_change: f64,
    lab_time: f64,
    input: f64,
    near_light: f64,
}

fn centre(space: &Lattice) -> [f64; 3] {
    // The odd square has a single site on both axes of symmetry.
    space.sites()[space.sites().len() / 2].q
}

fn receive(mesh: Mesh, g: f64, amplitude: f64, turns: usize) -> Result<Vec<Tick>> {
    let law = Law {
        coupling: g,
        ..Law::default()
    };
    let mut dark = mesh.packet(law, 2.6, 0., None)?;
    mesh.advance(&mut dark, 12)?;
    let mut lit = dark.clone();
    lit.kick(|x, y, _| {
        let envelope = (1. - ((x.hypot(y) - 9.) / 3.).powi(2)).max(0.).powi(2);
        [0., 0., 0., amplitude * envelope]
    })?;
    let input = lit.balance().light;
    let [x, y, _] = centre(&lit);
    let mut clock = Clock::start([x, y])?;
    let mut reference = clock;
    let mut rows = Vec::new();
    let mut previous = (0., 0., 0.);
    let mut previous_light = 0.; // the pulse starts outside radius 6
    for step in 1..=mesh.steps * 40 {
        lit.step(mesh.dt())?;
        let [x, y, z] = centre(&lit);
        let phase = clock.read([x, y])?;
        let tilt = z / x.hypot(y).hypot(z);
        dark.step(mesh.dt())?;
        let [u, v, _] = centre(&dark);
        let unlit = reference.read([u, v])?;
        let light = lit.balance_in(|x, y| x * x + y * y <= 36.).light;
        let turn = (rows.len() + 1) as f64;
        if phase >= turn {
            // Sample the tilt at the illuminated clock's own tick.
            let f = (turn - previous.0) / (phase - previous.0);
            rows.push(Tick {
                turn,
                tilt: previous.1 + f * (tilt - previous.1),
                phase_change: turn - (previous.2 + f * (unlit - previous.2)),
                lab_time: (step as f64 - 1. + f) * mesh.dt(),
                input,
                near_light: previous_light + f * (light - previous_light),
            });
            if rows.len() == turns {
                return Ok(rows);
            }
        }
        previous = (phase, tilt, unlit);
        previous_light = light;
    }
    Err("passive clock did not complete the observation")
}

pub(super) fn experiment() -> Result {
    println!("cells_per_unit,steps_per_unit,span,g,pulse,local_turn,local_tilt,phase_change_vs_dark,lab_time,input,light_r6");
    let base = Mesh::new(2, 8, 96);
    for (mesh, g, amplitude) in [
        (base, 0.45, 0.),
        (base, 0., 0.1),
        (base, 0.2, 0.1),
        (base, 0.45, 0.025),
        (base, 0.45, 0.05),
        (base, 0.45, 0.1),
        (base, 0.45, -0.1),
        (Mesh::new(2, 16, 96), 0.45, 0.1),
        (Mesh::new(3, 12, 96), 0.45, 0.1),
        (Mesh::new(2, 8, 128), 0.45, 0.1),
    ] {
        for row in receive(mesh, g, amplitude, 4)? {
            println!(
                "{},{},{},{g},{amplitude},{},{:.10},{:.10},{:.7},{:.10},{:.10}",
                mesh.cells,
                mesh.steps,
                mesh.width,
                row.turn,
                row.tilt,
                row.phase_change,
                row.lab_time,
                row.input,
                row.near_light
            );
        }
    }
    Ok(())
}

#[test]
fn reversing_the_pulse_reverses_the_tilt_but_not_the_clock_shift() -> Result {
    let mesh = Mesh::new(1, 6, 40);
    let positive = receive(mesh, 0.45, 0.1, 2)?;
    let negative = receive(mesh, 0.45, -0.1, 2)?;
    let uncoupled = receive(mesh, 0., 0.1, 2)?;
    assert!(positive[1].tilt.abs() > 1e-4);
    assert!(positive[1].phase_change.abs() > 1e-7);
    for ((a, b), c) in positive.into_iter().zip(negative).zip(uncoupled) {
        assert!((a.tilt + b.tilt).abs() < 1e-13);
        assert!((a.phase_change - b.phase_change).abs() < 1e-13);
        assert_eq!(c.tilt, 0.);
        assert!(c.phase_change.abs() < 1e-13);
    }
    Ok(())
}
