//! Break the exact parity used by the long calculation. Both components
//! and both spatial coordinates are evolved over the full periodic domain.
use super::{drive, number, Lattice, Law, Mesh, Pair, Result};

#[derive(Default)]
struct Patch {
    signed: f64,
    weight: f64,
    first: [f64; 2],
}

impl Patch {
    fn add(&mut self, x: f64, y: f64, spin: f64) {
        self.signed += spin;
        self.weight += spin * spin;
        self.first[0] += x * spin * spin;
        self.first[1] += y * spin * spin;
    }
}

// Split by *rotation sign*, independent of any prescribed centre or
// division into left and right halves. Report both lobe strengths.
fn patches(l: &Lattice) -> [Patch; 2] {
    let mut p = [Patch::default(), Patch::default()];
    for (x, y, s) in l.samples() {
        let spin = s.spin();
        p[usize::from(spin > 0.)].add(x, y, spin);
    }
    p
}

fn vector([a, b]: &[Patch; 2]) -> Option<[f64; 2]> {
    if a.weight <= 0. || b.weight <= 0. {
        return None;
    }
    Some([0, 1].map(|k| b.first[k] / b.weight - a.first[k] / a.weight))
}

fn sample(mesh: Mesh, phase: i32, bias: f64, angle: f64) -> Result {
    let (y, x) = angle.to_radians().sin_cos();
    let mut space = drive(
        mesh,
        Law::default(),
        Some(Pair::new(10, phase, -1)),
        [x, y],
        bias,
    )?;
    let initial = space.balance();
    let area = space.spacing().powi(2);
    for t in (0..=224).step_by(2) {
        if t > 0 {
            mesh.advance(&mut space, 2)?;
        }
        let p = patches(&space);
        let line = vector(&p);
        let length = number(line.map(|[u, v]| u.hypot(v)));
        let projection = number(line.map(|[u, v]| u * x + v * y));
        let cross = number(line.map(|[u, v]| v * x - u * y));
        let norm = p[0].weight + p[1].weight;
        let [dx, dy] = [0, 1].map(|k| (p[0].first[k] + p[1].first[k]) / norm);
        let b = space.balance();
        let inner = space
            .balance_in(|u, v| (u - dx).powi(2) + (v - dy).powi(2) <= 100.)
            .energy();
        println!("{},{},{},{phase},{bias},{angle},{t},{:.7},{:.7},{projection},{cross},{length},{dx:.7},{dy:.7},{:.8},{:.7},{:.3e},{:.2e}",
            mesh.cells,mesh.steps,mesh.width,p[0].signed*area,p[1].signed*area,
            inner/b.energy(),initial.energy(),b.energy()/initial.energy()-1.,b.spin-initial.spin);
    }
    Ok(())
}

pub(super) fn run() -> Result {
    println!("cells_per_unit,steps_per_unit,span,phase_degrees,bias,axis_degrees,time,q_negative,q_positive,oriented_length,cross_length,length,centre_x,centre_y,energy_fraction_r10,energy0,energy_drift,spin_change");
    let grid = Mesh::new(2, 8, 128);
    for bias in [0., 0.01, -0.01, 0.05, 0.1] {
        sample(grid, 180, bias, 0.)?;
    }
    for phase in [175, 185, 160, 200] {
        sample(grid, phase, 0., 0.)?;
    }
    for angle in [22.5, 45.] {
        sample(grid, 180, 0., angle)?;
    }
    Ok(())
}
