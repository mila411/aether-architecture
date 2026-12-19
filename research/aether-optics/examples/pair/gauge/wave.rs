//! Replace the ideal ray with a local perturbation of the out-of-plane
//! oscillator. The receiver triggers the reply. Compare all launches of
//! the same unilluminated track, including the incomplete ones.
use super::super::super::waves::between;
use super::{
    at, follow, launch, number, round_trip, strikes, windows, Lattice, Law, Mesh, Pair, Profile,
    Result,
};

const FLOOR: f64 = 0.1;
const PROBES: &[(f64, f64)] = &[
    (0.01, 0.00125),
    (0.01, 0.0025),
    (0.01, 0.005),
    (0.001, 0.0025),
];

fn record(mesh: Mesh, end: usize, space: Lattice, name: &str) -> Result {
    let law = space.law();
    let travel = law.light_speed * mesh.dt();
    let tracks = follow(mesh, end, space.clone())?;
    for (mark, path) in ["peak", "flow"].into_iter().zip(tracks) {
        let mut dark = space.clone();
        let mut step = 0;
        for (i, window) in windows(&path, FLOOR, travel)?.into_iter().enumerate() {
            let frames = &window.frames;
            let sense = path[window.start].unwrap().sense[1];
            for tick in 1..=frames.last().unwrap().turns as usize {
                let start = launch(frames, tick as f64)?;
                let time = (window.start as f64 + start) * mesh.dt();
                let anchor = window.start + start as usize;
                mesh.integrate(&mut dark, anchor - step)?;
                step = anchor;
                let gap = at(frames, start).radii()[0];
                let ideal = number(round_trip(frames, start, travel, 0).ok());
                for &(epsilon, threshold) in PROBES {
                    if law.coupling == 0. && threshold != 0.00125 {
                        continue;
                    }
                    let [out, back] =
                        between(mesh, frames, &dark, start, sense, epsilon, threshold)?;
                    let status = match (out, back, window.reason) {
                        (_, Some(_), _) => "returned",
                        (_, _, "end") => "cutoff",
                        (None, _, _) => "no_trigger",
                        _ => "no_reply",
                    };
                    println!("{name},{mark},{},{},{},{end},{FLOOR},{i},{},{},{tick},{time:.6},{gap:.7},{},{epsilon},{threshold},{ideal},{},{status},{}",
                        mesh.cells,mesh.steps,mesh.width,window.start,window.reason,law.coupling,number(out),number(back));
                }
            }
        }
    }
    Ok(())
}

pub(in super::super) fn run() -> Result {
    println!("case,mark,cells_per_unit,steps_per_unit,span,end,threshold,window,start_step,closed_by,launch_tick,launch_time,lab_gap,coupling,tip,trigger,ray_turns,out_turns,result,return_turns");
    let mesh = Mesh::new(2, 8, 128);
    for coupling in [0.2, 0.] {
        let law = Law {
            coupling,
            ..Law::default()
        };
        let field = strikes(mesh, law, Some(super::super::COUNTER))?;
        record(mesh, 224, field, "strikes")?;
    }
    let far = Pair::new(16, 0, -1).overlay(&Profile::solve(mesh)?.single()?)?;
    record(mesh, 56, far, "far")
}

#[test]
fn opposite_tips_require_a_coupled_channel_to_exchange_light() -> Result {
    let mesh = Mesh::new(1, 6, 64);
    let pair = Pair::new(16, 0, -1).overlay(&Profile::solve(mesh)?.single()?)?;
    let [path, _] = follow(mesh, 48, pair.clone())?;
    let track = windows(&path, FLOOR, mesh.dt())?;
    let frames = &track[0].frames;
    let [a, b] = between(mesh, frames, &pair, 0., -1., 0.01, 0.00125)?;
    assert!(a.unwrap() > 0. && b.unwrap() > a.unwrap());
    let mut sites = pair.sites().iter();
    let control = Lattice::from_fn(
        pair.side(),
        pair.spacing(),
        Law {
            coupling: 0.,
            ..pair.law()
        },
        |_, _| *sites.next().unwrap(),
    )?;
    assert_eq!(
        between(mesh, frames, &control, 0., -1., 0.01, 0.00125)?,
        [None; 2]
    );
    Ok(())
}
