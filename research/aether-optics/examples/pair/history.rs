//! Free histories and a single perturbation. Record the first and last
//! (censored) swing too. Never count them as complete oscillations.
use super::{
    measure::{relative_momentum, shape, tips, Flux, Shape},
    number,
    profile::Profile,
    strikes, Lattice, Law, Mesh, Pair, Result,
};

#[derive(Clone, Copy)]
struct Trial {
    seed: &'static str,
    mesh: Mesh,
    pair: Pair,
    age: usize,
    target: f64,
    end: usize,
}

const BORN: Trial = Trial {
    seed: "strikes",
    mesh: Mesh::new(2, 8, 128),
    pair: super::COUNTER,
    age: 0,
    target: 0.,
    end: 224,
};

struct Sample {
    index: usize,
    body: Shape,
    peak: Option<f64>,
    strength: Option<f64>,
    central: f64,
    seam: f64,
    closure: f64,
    energy: Option<(f64, f64, f64)>,
}

// An instantaneous pressure like the single-body experiment. The two
// centres are measured once. The increment is parallel to q everywhere
// and preserves every site's spin. There is no feedback after the tap.
fn pressure(l: &mut Lattice, strength: f64) -> Result {
    let [left, right] = tips(l).ok_or("missing mark at the intervention")?;
    l.kick(|x, y, s| {
        let dx = if x >= 0. { x - right.x } else { left.x - x };
        let gain = strength * dx * (-(dx * dx + y * y) / (2. * 2.6_f64.powi(2))).exp();
        [gain * s.q[0], gain * s.q[1], gain * s.q[2], 0.]
    })
}

struct Impulse {
    gain: f64,
    work: f64,
    momentum: f64,
    at: f64,
}

impl Trial {
    fn follow(self, mut space: Lattice, dense: bool) -> Result {
        let mut flux = Flux::default();
        let mut samples = Vec::new();
        let start = space.balance();
        let mut tap = Impulse {
            gain: 0.,
            work: 0.,
            momentum: 0.,
            at: 0.,
        };
        let initial = shape(&space).right;
        for index in 0..=2 * (self.end - self.age) {
            if index > 0 {
                for _ in 0..self.mesh.steps / 2 {
                    flux.step(&mut space, self.mesh.dt())?;
                }
            } else if self.target != 0. {
                let p = relative_momentum(&space);
                tap.at = tips(&space).ok_or("no mark")?[1].x;
                // Match the impulse, not the gain. The momentum change is
                // linear in gain for a fixed instantaneous displacement.
                let mut unit = space.clone();
                pressure(&mut unit, 1.)?;
                tap.gain = self.target / (relative_momentum(&unit) - p);
                pressure(&mut space, tap.gain)?;
                tap.work = space.balance().energy() - start.energy();
                tap.momentum = relative_momentum(&space) - p;
            }
            let body = shape(&space);
            let marks = tips(&space);
            let energy = if index % 8 == 0 {
                let b = space.balance();
                let core = space.balance_in(|x, y| x * x + y * y <= 100.);
                Some((
                    core.energy() / b.energy(),
                    b.energy() / (start.energy() + tap.work) - 1.,
                    b.spin - start.spin,
                ))
            } else {
                None
            };
            samples.push(Sample {
                index,
                peak: marks.map(|[a, b]| b.x - a.x),
                strength: marks.map(|[a, b]| a.spin.abs().min(b.spin.abs())),
                closure: body.right - initial - flux.middle - flux.seam,
                body,
                central: flux.middle,
                seam: flux.seam,
                energy,
            });
        }
        self.report(&samples, tap, start.energy(), dense);
        Ok(())
    }

    fn report(self, samples: &[Sample], tap: Impulse, energy: f64, dense: bool) {
        let Self {
            seed,
            mesh,
            pair,
            age,
            target,
            ..
        } = self;
        let Pair {
            gap,
            degrees,
            sense,
        } = pair;
        let id = format!(
            "{seed},{},{},{},{gap},{degrees},{sense},{age},{target},{:.8},{:.6},{:.8},{:.8},{energy:.8}",
            mesh.cells, mesh.steps, mesh.width, tap.gain, tap.at, tap.momentum, tap.work
        );
        // One maximum per uninterrupted interval of like-signed Q_right.
        // No amplitude filter, skipped reversals or preferred distance.
        let sign = |s: &Sample| s.body.right >= 0.;
        for (i, run) in samples.chunk_by(|a, b| sign(a) == sign(b)).enumerate() {
            let peak = run
                .iter()
                .max_by(|a, b| a.body.right.abs().total_cmp(&b.body.right.abs()))
                .unwrap();
            let open = i == 0 || run.last().unwrap().index + 1 == samples.len();
            for row in run {
                let event = row.index == peak.index;
                if !dense && row.energy.is_none() && !event && row.index != run[0].index {
                    continue;
                }
                let time = age as f64 + row.index as f64 * 0.5;
                let ledger = if let Some((fraction, error, spin)) = row.energy {
                    format!("{fraction:.8},{error:.3e},{spin:.3e}")
                } else {
                    ",,".to_owned()
                };
                println!("{id},{time},{i},{open},{event},{:.8},{},{:.7},{},{},{},{:.8},{:.5e},{:.2e},{ledger}",
                    row.body.right,number(row.body.gap),row.body.valley,
                    number(row.body.spin_gap),number(row.peak),number(row.strength),
                    row.central,row.seam,row.closure);
            }
        }
    }
}

pub(super) fn run(mode: &str, dense: bool) -> Result {
    println!("seed,cells_per_unit,steps_per_unit,span,gap,phase_degrees,right_sense,pulse_time,target_dp_rel,gain,aperture_x,delta_p_rel,work,energy_before,time,interval,censored,extremum,q_right,length,valley,spin_length,tip_length,min_tip_spin,central_flux,seam_flux,flux_residual,energy_fraction_r10,energy_drift,spin_change");
    let birth = |case: Trial| {
        let l = strikes(case.mesh, Law::default(), Some(case.pair))?;
        case.follow(l, dense)
    };
    let mesh = BORN.mesh;
    match mode {
        "birth" => {
            for (degrees, sense) in [
                (0, 1),
                (90, 1),
                (180, 1),
                (0, -1),
                (90, -1),
                (180, -1),
                (-90, -1),
            ] {
                birth(Trial {
                    pair: Pair::new(10, degrees, sense),
                    ..BORN
                })?;
            }
        }
        "spacing" => {
            let initial = Profile::solve(mesh)?.single()?;
            for gap in [4, 5, 6, 7, 8, 9, 10, 12, 14] {
                let pair = Pair::new(gap, 0, -1);
                Trial {
                    seed: "profile",
                    pair,
                    ..BORN
                }
                .follow(pair.overlay(&initial)?, dense)?;
            }
        }
        "press" => {
            let age = 108;
            let mut field = strikes(mesh, Law::default(), Some(BORN.pair))?;
            let far = Pair::new(16, 0, -1);
            let mut control = far.overlay(&Profile::solve(mesh)?.single()?)?;
            mesh.advance(&mut field, age)?;
            mesh.advance(&mut control, age)?;
            for target in [0., -0.15, 0.15, -0.45, 0.45] {
                Trial {
                    age,
                    target,
                    ..BORN
                }
                .follow(field.clone(), dense)?;
                Trial {
                    age,
                    target,
                    seed: "profile",
                    pair: far,
                    ..BORN
                }
                .follow(control.clone(), dense)?;
            }
        }
        "refine" => {
            for (grid, end) in [
                (Mesh::new(2, 16, 128), 224),
                (Mesh::new(3, 12, 144), 176),
                (Mesh::new(2, 8, 240), 224),
            ] {
                birth(Trial {
                    mesh: grid,
                    end,
                    ..BORN
                })?;
            }
        }
        _ => return Err("unknown history"),
    }
    Ok(())
}

#[test]
fn a_symmetric_pressure_preserves_local_spin_and_changes_relative_momentum() -> Result {
    let mesh = Mesh::new(1, 6, 36);
    let left = strikes(mesh, Law::default(), Some(BORN.pair))?;
    let p0 = relative_momentum(&left);
    let mut sum = 0.;
    for gain in [-0.1, 0.1] {
        let mut field = left.clone();
        pressure(&mut field, gain)?;
        for (a, b) in field.sites().iter().zip(left.sites()) {
            assert_eq!(a.q, b.q);
            assert!((a.spin() - b.spin()).abs() < 1e-12);
        }
        let dp = relative_momentum(&field) - p0;
        assert!(dp * gain > 0.);
        assert!(field.balance().momentum[0].abs() < 1e-11);
        sum += dp;
    }
    assert!(sum.abs() < 1e-10);
    Ok(())
}
