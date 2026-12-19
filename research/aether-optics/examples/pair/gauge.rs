//! Can the two lobes be used as the ends of a ruler? The experimenter
//! tracks the two axial maxima of |spin|, without recentering the fields.
//! Start a fresh local dial at the right whenever the marks reappear.
use super::super::{
    instrument::{at, launch, Frame},
    paths::round_trip,
};
use super::{measure::tips, number, profile::Profile, strikes, Lattice, Law, Mesh, Pair, Result};
use aether_optics::matter::Clock;

#[derive(Clone, Copy)]
struct Marks {
    x: [f64; 2],
    sense: [f64; 2],
    strength: f64,
    dial: [f64; 2],
}

impl Marks {
    fn find(space: &Lattice) -> Option<Self> {
        let [a, b] = tips(space)?;
        Self::read(space, [a.x, b.x])
    }

    // Reflection in Y leaves both marks on Y=0. Only pairs of opposite
    // spin can provide this gauge. Read at the interpolated position.
    fn read(space: &Lattice, x: [f64; 2]) -> Option<Self> {
        let a = space.read([x[0], 0.])?;
        let b = space.read([x[1], 0.])?;
        if x[0] >= x[1] || a.spin * b.spin >= 0. {
            return None;
        }
        let sign = b.spin.signum();
        Some(Self {
            x,
            sense: [a.spin.signum(), sign],
            strength: a.spin.abs().min(b.spin.abs()),
            dial: [b.dial[0], sign * b.dial[1]],
        })
    }
    fn frame(self, turns: f64) -> Frame {
        Frame {
            centre: [self.x[1], 0.],
            ends: [[self.x[0], 0.]; 4],
            turns,
        }
    }
}

// In the second protocol the maxima only set the starting positions.
// Advect each mark by the signed spin flux/density, including its sign
// check at the predictor. Losing either mark breaks the history.
fn velocity(space: &Lattice, x: f64, sign: f64, floor: f64) -> Option<f64> {
    let r = space.read([x, 0.])?;
    (r.spin * sign > floor).then(|| r.current[0] / r.spin)
}

struct Carried {
    mark: Marks,
    velocity: [f64; 2],
}
impl Carried {
    fn advance(
        prev: Option<&Self>,
        space: &Lattice,
        start: Option<Marks>,
        dt: f64,
        floor: f64,
    ) -> Option<Self> {
        let mark = if let Some(p) = prev {
            let mut x = p.mark.x;
            for (i, xi) in x.iter_mut().enumerate() {
                let u = p.velocity[i];
                let v = velocity(space, *xi + dt * u, p.mark.sense[i], floor)?;
                *xi += 0.5 * dt * (u + v);
            }
            let next = Marks::read(space, x)?;
            if next.sense != p.mark.sense {
                return None;
            }
            next
        } else {
            start?
        };
        let v = |i: usize| velocity(space, mark.x[i], mark.sense[i], floor);
        Some(Self {
            mark,
            velocity: [v(0)?, v(1)?],
        })
    }
}

struct Window {
    start: usize,
    frames: Vec<Frame>,
    reason: &'static str,
}

// The tracking convention requires continuous, subluminal tips. A peak
// can jump even though no substance has travelled at the measured speed.
fn windows(trace: &[Option<Marks>], floor: f64, travel: f64) -> Result<Vec<Window>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < trace.len() {
        let Some(first) = trace[i].filter(|p| p.strength >= floor) else {
            i += 1;
            continue;
        };
        let start = i;
        let mut frames = vec![first.frame(0.)];
        let mut clock = Clock::start(first.dial)?;
        let mut prev = first;
        i += 1;
        let reason = loop {
            if i == trace.len() {
                break "end";
            }
            let Some(mark) = trace[i].filter(|p| p.strength >= floor) else {
                break "weak";
            };
            if mark.sense != first.sense {
                break "reversed";
            }
            if (0..2).any(|k| (mark.x[k] - prev.x[k]).abs() >= travel) {
                break "jump";
            }
            let Ok(turns) = clock.read(mark.dial) else {
                break "dial";
            };
            frames.push(mark.frame(turns));
            prev = mark;
            i += 1;
        };
        out.push(Window {
            start,
            frames,
            reason,
        });
    }
    Ok(out)
}

type Track = Vec<Option<Marks>>;

fn follow(mesh: Mesh, end: usize, mut space: Lattice) -> Result<[Track; 2]> {
    let mut trace = Vec::new();
    let mut flow = Vec::new();
    let mut moving = None;
    for k in 0..=end * mesh.steps {
        if k > 0 {
            space.step(mesh.dt())?;
        }
        let now = Marks::find(&space);
        trace.push(now);
        moving = Carried::advance(moving.as_ref(), &space, now, mesh.dt(), 0.1);
        flow.push(moving.as_ref().map(|c| c.mark));
    }
    Ok([trace, flow])
}

fn readout(mesh: Mesh, end: usize, space: Lattice, name: &str, floors: &[f64]) -> Result {
    let travel = space.law().light_speed * mesh.dt();
    let [trace, flow] = follow(mesh, end, space)?;
    let protocols = floors
        .iter()
        .map(|&level| ("peak", level, &trace))
        .chain(std::iter::once(("flow", 0.1, &flow)));
    for (label, floor, track) in protocols {
        let mut available = 0;
        for (idx, window) in windows(track, floor, travel)?.into_iter().enumerate() {
            let frames = &window.frames;
            let turns = frames.last().unwrap().turns;
            let stop = window.start + frames.len() - 1;
            available += frames.len();
            let id = format!(
                "{name},{label},{},{},{},{end},{floor},{idx},{},{stop},{},{turns:.6}",
                mesh.cells, mesh.steps, mesh.width, window.start, window.reason
            );
            if turns < 1. {
                println!("{id},,,,short,");
            }
            for tick in 1..=turns as usize {
                let start = launch(frames, tick as f64)?;
                let time = (window.start as f64 + start) * mesh.dt();
                let gap = at(frames, start).radii()[0];
                let result = round_trip(frames, start, travel, 0);
                let status = match result {
                    Ok(_) => "returned",
                    Err(_) if window.reason == "end" => "cutoff",
                    Err(_) => "lost",
                };
                println!(
                    "{id},{tick},{time:.6},{gap:.7},{status},{}",
                    number(result.ok())
                );
            }
        }
        if available == 0 {
            println!(
                "{name},{label},{},{},{},{end},{floor},,,,,,,,,absent,",
                mesh.cells, mesh.steps, mesh.width
            );
        }
    }
    Ok(())
}

pub(super) fn run() -> Result {
    println!("case,mark,cells_per_unit,steps_per_unit,span,end,threshold,window,start_step,last_step,closed_by,total_turns,launch_tick,launch_time,lab_gap,result,return_turns");
    let mesh = Mesh::new(2, 8, 128);
    let field = |m| strikes(m, Law::default(), Some(super::COUNTER));
    readout(mesh, 224, field(mesh)?, "strikes", &[0.05, 0.10, 0.20])?;
    let initial = Profile::solve(mesh)?.single()?;
    for (name, gap) in [("near", 6), ("escape", 10), ("far", 16)] {
        readout(
            mesh,
            224,
            Pair::new(gap, 0, -1).overlay(&initial)?,
            name,
            &[0.1],
        )?;
    }
    for m in [Mesh::new(3, 12, 128), Mesh::new(2, 16, 128)] {
        readout(m, 224, field(m)?, "strikes", &[0.1])?;
    }
    Ok(())
}

mod wave;
pub(super) use wave::run as wave;

#[cfg(test)]
mod tests {
    use super::*;
    fn mark(t: f64) -> Marks {
        let a = t * std::f64::consts::FRAC_PI_4;
        Marks {
            x: [-2., 2.],
            sense: [-1., 1.],
            strength: 1.,
            dial: [a.cos(), a.sin()],
        }
    }
    #[test]
    fn a_material_clock_reads_a_known_round_trip_without_the_mesh_time() -> Result {
        let trace: Vec<_> = (0..=32).map(|i| Some(mark(i as f64))).collect();
        let intervals = windows(&trace, 0.1, 0.5)?;
        assert_eq!(intervals.len(), 1);
        let frames = &intervals[0].frames;
        let start = launch(frames, 1.)?;
        assert!((round_trip(frames, start, 0.5, 0)? - 2.).abs() < 1e-12);
        assert!(round_trip(frames, launch(frames, 3.)?, 0.5, 0).is_err());
        Ok(())
    }

    #[test]
    fn a_broken_mark_cannot_complete_an_old_echo_after_reacquisition() -> Result {
        for (kind, signal) in [
            ("weak", None),
            (
                "jump",
                Some(Marks {
                    x: [-2.6, 2.],
                    ..mark(12.)
                }),
            ),
            (
                "reversed",
                Some(Marks {
                    sense: [1., -1.],
                    ..mark(12.)
                }),
            ),
            ("dial", Some(mark(10.))),
        ] {
            let mut trace: Vec<_> = (0..=40).map(|i| Some(mark(i as f64))).collect();
            trace[12] = signal;
            let intervals = windows(&trace, 0.1, 0.5)?;
            assert!(intervals.len() > 1);
            assert_eq!(intervals[0].reason, kind);
            let frames = &intervals[0].frames;
            assert!(round_trip(frames, launch(frames, 1.)?, 0.5, 0).is_err());
            assert_eq!(intervals.last().unwrap().frames[0].turns, 0.);
        }
        Ok(())
    }
}
