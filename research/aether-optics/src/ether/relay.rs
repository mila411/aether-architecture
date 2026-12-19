//! A second instrument in the same material. A pair of opposed writers
//! leaves a dark crossing. Only later, four identical relays and their
//! own clocks are attached to material sites. Each can turn *itself*
//! once. Its decision is never sent to any other site.
//!
//! Every four-element array is in the order +X, −X, +Y, −Y.
use super::{Cell, Constitution, Index, Result, World};
use crate::matter::Clock;

pub const SIDE: usize = 25;
pub const WRITER: f64 = 0.84;
pub const PROBE: f64 = 0.055;
pub const RETURN: f64 = 0.44;
pub const SENSITIVITY: f64 = -0.0001;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

fn centre(shape: Index) -> Result<usize> {
    let [x, y, z] = shape;
    if x != y || x < 21 || x.is_multiple_of(2) || z != 1 {
        return Err("need an odd square at least 21 wide");
    }
    Ok(x / 2)
}

fn arms(m: usize, r: usize) -> [Index; 4] {
    [[m + r, m, 0], [m - r, m, 0], [m, m + r, 0], [m, m - r, 0]]
}

/// Only initial internal momenta depend on the writer direction.
pub fn prepare(n: usize, k: Constitution, axis: Axis, angle: f64) -> Result<World> {
    let m = centre([n, n, 1])?;
    let c = Cell::rotating(1., k.internal.binding)?;
    let mut w = World::new([n, n, 1], 1., k, |_| c)?;
    w.intervene(|[i, j, _], cell| {
        let (x, y) = match axis {
            Axis::X => (i, j),
            Axis::Y => (j, i),
        };
        if x.abs_diff(m) == 3 && y.abs_diff(m) <= 1 {
            cell.tip(if x > m { -angle } else { angle })?;
        }
        Ok(())
    })?;
    Ok(w)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response {
    /// Signed local tilt at or just after 2/3 turn.
    pub tilt: [f64; 4],
    /// Each true entry represents an actual second torque.
    pub fired: [bool; 4],
    /// Absolute peak tilt in the local interval `[1.2, 2]` turns.
    /// Row 0 is radius 3, row 7 is radius 10.
    pub peaks: [[f64; 4]; 8],
}

struct Dial {
    clock: Clock,
    peak: f64,
    turns: f64,
}

impl Dial {
    fn new([x, y, _]: [f64; 3]) -> Result<Self> {
        Ok(Self {
            clock: Clock::start([x, y])?,
            peak: 0.,
            turns: 0.,
        })
    }

    fn sample(&mut self, [x, y, z]: [f64; 3]) -> Result<f64> {
        self.turns = self.clock.read([x, y])?;
        let tilt = z / x.hypot(y);
        if (1.2..=2.).contains(&self.turns) {
            self.peak = self.peak.max(tilt.abs());
        }
        Ok(tilt)
    }
}

struct Gate {
    dial: Dial,
    decision: Option<f64>,
}

impl Gate {
    // A single local displacement is the only input. There is no access
    // to the original axis, other gates, the lattice or the elapsed time.
    fn react(&mut self, q: [f64; 3]) -> Result<bool> {
        if self.decision.is_some() {
            return Ok(false);
        }
        let tilt = self.dial.sample(q)?;
        if self.dial.turns < 2. / 3. {
            return Ok(false);
        }
        self.decision = Some(tilt);
        Ok(tilt < SENSITIVITY)
    }
}

/// Launch one central pulse, listen independently and let the relays act.
/// A zero return angle is the passive control. A failed observation
/// leaves the supplied state untouched.
pub fn interrogate(world: &mut World, probe: f64, reply: f64, dt: f64) -> Result<Response> {
    observe(world, probe, reply, dt, |_, _| {})
}

/// As [interrogate], with a laboratory tap of state and actual torques after each step. The tap
/// cannot change a cell, deliver a message, or supply a relay decision.
pub fn observe(
    world: &mut World,
    probe: f64,
    reply: f64,
    dt: f64,
    mut sample: impl FnMut(&World, [bool; 4]),
) -> Result<Response> {
    let mut w = world.clone();
    let m = centre(w.shape())?;
    if w.spacing() != 1. || !reply.is_finite() {
        return Err("invalid relay arrangement");
    }
    let launch = [m, m, 0];
    let positions = arms(m, 2);
    let read = |at| Dial::new(w.at(at).unwrap().site.q);
    let mut gates = positions
        .map(|at| {
            read(at).map(|dial| Gate {
                dial,
                decision: None,
            })
        })
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    let mut receivers = (3..=10)
        .flat_map(|r| arms(m, r))
        .map(|p| Ok((p, read(p)?)))
        .collect::<Result<Vec<_>>>()?;
    w.intervene(|p, c| if p == launch { c.tip(probe) } else { Ok(()) })?;
    let mut fired = [false; 4];
    // Laboratory timeout. No missing rotation is inferred from it.
    for _ in 0..4096 {
        w.step(dt)?;
        let mut actions = [false; 4];
        for (i, gate) in gates.iter_mut().enumerate() {
            actions[i] = gate.react(w.at(positions[i]).unwrap().site.q)? && reply != 0.;
            fired[i] |= actions[i];
        }
        // Simultaneous torques, applied only after everyone sampled.
        if actions.contains(&true) {
            w.intervene(|p, c| {
                if positions
                    .iter()
                    .zip(actions)
                    .any(|(&at, fire)| fire && at == p)
                {
                    c.tip(reply)?;
                }
                Ok(())
            })?;
        }
        sample(&w, actions);
        for (p, eye) in &mut receivers {
            if eye.turns < 2. {
                eye.sample(w.at(*p).unwrap().site.q)?;
            }
        }
        if receivers.iter().all(|(_, eye)| eye.turns >= 2.)
            && gates.iter().all(|g| g.decision.is_some())
        {
            let response = Response {
                tilt: std::array::from_fn(|i| gates[i].decision.unwrap()),
                fired,
                peaks: std::array::from_fn(|r| {
                    std::array::from_fn(|i| receivers[4 * r + i].1.peak)
                }),
            };
            *world = w;
            return Ok(response);
        }
    }
    Err("relay clocks did not complete")
}
