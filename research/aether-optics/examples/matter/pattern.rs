//! Nearly uniform preparation. No preferred origin, circular seed, random
//! number generator, particle count or list of measurement positions.
use super::{
    instrument::{launch, trace_from, Point},
    paths::flight,
    Lattice, Law, Mesh, Result,
};
use std::f64::consts::TAU;

fn prepare(mesh: Mesh, binding: f64, ripple: f64) -> Result<Lattice> {
    // Exactly one period, without a duplicated endpoint.
    let law = Law {
        binding,
        ..Law::default()
    };
    let l = Lattice::new(mesh.width * mesh.cells, 1. / mesh.cells as f64, law)?;
    let f = TAU / mesh.width as f64;
    mesh.excite(
        l,
        |x, y| {
            let modulation = ((f * (2. * x + y)).sin()
                + (f * (x - 3. * y)).cos()
                + (f * (4. * x - y)).sin()
                + (f * 3. * y).sin())
                / 4.;
            [0.38 * (1. + ripple * modulation), 0.]
        },
        None,
    )
}

// Return one peak per connected component on the torus. The threshold is
// used only here. The participation ratio and time evolution do not use it.
fn peaks(l: &Lattice, level: f64) -> Vec<Point> {
    let n = l.side();
    let spin: Vec<_> = l.sites().iter().map(|s| s.spin()).collect();
    let mut above: Vec<_> = spin.iter().map(|&x| x > level).collect();
    let mut points = Vec::new();
    let mut stack = Vec::new();
    for start in 0..above.len() {
        if !above[start] {
            continue;
        }
        let mut peak = start;
        above[start] = false;
        stack.push(start);
        while let Some(i) = stack.pop() {
            if spin[i] > spin[peak] {
                peak = i;
            }
            let (x, y) = (i % n, i / n);
            for j in [
                y * n + (x + n - 1) % n,
                y * n + (x + 1) % n,
                ((y + n - 1) % n) * n + x,
                ((y + 1) % n) * n + x,
            ] {
                if above[j] {
                    above[j] = false;
                    stack.push(j);
                }
            }
        }
        let pos = |i: usize| (i as f64 - 0.5 * (n - 1) as f64) * l.spacing();
        points.push([pos(peak % n), pos(peak / n)]);
    }
    points
}

const BASE: Mesh = Mesh::new(2, 8, 48);
const FINE: Mesh = Mesh::new(3, 12, 48);

pub(super) fn experiment() -> Result {
    println!("cells_per_unit,steps_per_unit,binding,ripple,time,spin_participation,min_spin,max_spin,regions_2,regions_3,regions_4,relative_energy_change,spin_change");
    for (mesh, binding, ripple) in [
        (BASE, 0.5, 0.),
        (BASE, 0., 0.01),
        (BASE, 0.5, 0.01),
        (BASE, 0.5, 0.001),
        (FINE, 0.5, 0.01),
    ] {
        let mut space = prepare(mesh, binding, ripple)?;
        let initial = space.balance();
        let mean = initial.spin / (mesh.width * mesh.width) as f64;
        for t in (0..=120).step_by(5) {
            if t != 0 {
                mesh.advance(&mut space, 5)?;
            }
            let (mut total, mut norm, mut low, mut high) =
                (0., 0., f64::INFINITY, f64::NEG_INFINITY);
            for s in space.sites() {
                let q = s.spin();
                total += q;
                norm += q * q;
                low = low.min(q);
                high = high.max(q);
            }
            let p = total * total / (norm * space.sites().len() as f64);
            let [a, b, c] = [2., 3., 4.].map(|scale| peaks(&space, scale * mean).len());
            let balance = space.balance();
            println!(
                "{},{},{binding},{ripple},{t},{p:.8},{low:.7},{high:.7},{a},{b},{c},{:.3e},{:.3e}",
                mesh.cells,
                mesh.steps,
                balance.energy() / initial.energy() - 1.,
                balance.spin - initial.spin
            );
        }
    }
    Ok(())
}

// Report every peak, including clocks which stall, rulers which lose a
// mark and arms which outrun their flashes. No survivor filter.
pub(super) fn cohort() -> Result {
    println!("cells_per_unit,region,x,y,clock_turns,ruler,echo,x_plus,x_minus,y_plus,y_minus");
    for mesh in [BASE, FINE] {
        let mut space = prepare(mesh, 0.5, 0.01)?;
        mesh.advance(&mut space, 40)?;
        let mean = space.balance().spin / (mesh.width * mesh.width) as f64;
        for (i, p) in peaks(&space, 3. * mean).into_iter().enumerate() {
            let record = trace_from(mesh, space.clone(), p, Some(0.5), 6.);
            print!("{},{},{:.4},{:.4},", mesh.cells, i + 1, p[0], p[1]);
            match record {
                Ok(path) => {
                    let round_trip = launch(&path, 2.).and_then(|t| flight(&path, t, mesh.dt()));
                    match round_trip {
                        Ok([a, b, c, d]) => {
                            println!("6,intact,complete,{a:.8},{b:.8},{c:.8},{d:.8}")
                        }
                        Err(e) => println!("6,intact,{e},,,,"),
                    }
                }
                Err(e) => {
                    let clock = trace_from(mesh, space.clone(), p, None, 6.);
                    let turns = if clock.is_ok() { "6" } else { "incomplete" };
                    println!("{turns},{e},not tested,,,,");
                }
            }
        }
    }
    Ok(())
}

#[test]
fn concentration_needs_a_perturbation_and_the_nonlinear_spring() -> Result {
    let mesh = Mesh::new(1, 4, 48);
    for (beta, noise, expected) in [(0.5, 0., false), (0., 0.01, false), (0.5, 0.01, true)] {
        let mut l = prepare(mesh, beta, noise)?;
        let level = 3. * l.balance().spin / 48_f64.powi(2);
        assert!(peaks(&l, level).is_empty());
        mesh.advance(&mut l, 40)?;
        assert_eq!(!peaks(&l, level).is_empty(), expected);
    }
    Ok(())
}
