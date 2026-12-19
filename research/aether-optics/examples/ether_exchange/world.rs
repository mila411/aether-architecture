//! Laboratory. A trial has one interacting field, never a sum of legs.
//! The two clocks see only q at their own travelling marks.
use super::medium::{distance2, release, Field, Mesh, Point, Release, A, B};
use super::station::Station;
use super::trace::Trace;
use super::Result;
pub type Pair = [Trace; 2];

/// A verdict can depend on this local film only. The callback has no
/// access to the field, the lab book or the other station.
pub type Verdict<'a> = &'a dyn Fn(&Trace) -> Result<bool>;

pub struct Run {
    pub first: Pair,
    pub audit: Audit,
    pub report: Option<Pair>,
    pub bits: [bool; 2],
    pub reply_steps: [usize; 2],
    pub completed: [usize; 2],
}

pub fn seeds(d: f64) -> [(Point, f64); 4] {
    [
        ([-d, 0., 0.], 0.01),
        ([d, 0., 0.], 0.01),
        (A, 0.01),
        (B, 0.0103),
    ]
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub angle: f64,
    pub width: f64,
    pub alarm: f64,
    pub skew: f64,
}

impl Lamp {
    pub fn at(self, [x, y, z]: Point) -> Release {
        Release {
            centre: [x + self.skew, y, z],
            radius: self.width,
            angle: self.angle,
        }
    }
}

// Neither coincidence, equal launch power, nor mirror centring.
pub const LAMPS: [Lamp; 2] = [
    Lamp {
        angle: 0.12,
        width: 0.94,
        alarm: 1.69,
        skew: 0.11,
    },
    Lamp {
        angle: 0.09,
        width: 0.86,
        alarm: 1.87,
        skew: -0.065,
    },
];

#[derive(Clone, Copy, Default)]
pub struct Audit {
    pub dark: f64,
    pub min_spin: f64,
    pub max_move: f64,
    pub energy_drift: f64,
    pub release_work: f64,
    pub spin_drift: f64,
    pub spin_cost: f64,
    pub opened: [usize; 2],
    pub old_light: f64,
    pub old_peak: f64,
    pub pre_tilt: f64,
    pub edit_energy: f64,
}

impl Audit {
    fn turn(&mut self, v: &mut Field, actions: &[Release]) -> Result {
        let before = v.balance();
        release(v, actions)?;
        let after = v.balance();
        self.release_work += (after.energy - before.energy).abs();
        self.spin_cost += before.spin - after.spin;
        Ok(())
    }
    fn observe(&mut self, points: [Point; 2], k: usize, spin: f64) {
        self.min_spin = self.min_spin.min(spin);
        self.max_move = self.max_move.max(distance2(points[k], [A, B][k]).sqrt());
    }
}

#[derive(Clone)]
pub struct Past {
    pub mesh: Mesh,
    pub field: Field,
    pub audit: Audit,
    points: [Point; 2],
    clocks: [Station; 2],
    initial_energy: f64,
    initial_spin: f64,
    step: usize,
}

impl Past {
    pub fn start(
        mesh: Mesh,
        dark: &Field,
        distance: f64,
        angle: f64,
        imbalance: f64,
    ) -> Result<Self> {
        let mut field = dark.clone();
        let initial = field.balance();
        let mut audit = Audit {
            min_spin: f64::INFINITY,
            ..Audit::default()
        };
        if angle != 0. {
            audit.turn(
                &mut field,
                &[
                    Release {
                        centre: [-distance, 0., 0.],
                        radius: 1.25,
                        angle,
                    },
                    Release {
                        centre: [distance, 0., 0.],
                        radius: 1.25,
                        angle: -angle * (1. + imbalance),
                    },
                ],
            )?;
        }
        audit.dark = field.dark_error(mesh.n);
        let clocks = [
            Station::arm(field.read(A)?.q, 10.)?,
            Station::arm(field.read(B)?.q, 10.)?,
        ];
        Ok(Self {
            mesh,
            field,
            audit,
            initial_energy: initial.energy,
            initial_spin: initial.spin,
            points: [A, B],
            clocks,
            step: 0,
        })
    }

    /// Cache the common prefix of all trials, including both running
    /// clocks. There is no restart when the shutter setting is chosen.
    pub fn wait(&mut self, ticks: usize) -> Result {
        let m = self.mesh;
        for _ in 0..ticks {
            self.field.carry(&mut self.points, m.dt())?;
            self.step += 1;
            self.audit.dark = self.audit.dark.max(self.field.dark_error(m.n));
            for k in 0..2 {
                let mark = self.field.read(self.points[k])?;
                self.audit.observe(self.points, k, mark.spin);
                self.audit.pre_tilt = self.audit.pre_tilt.max(mark.q[2].abs());
                if self.clocks[k].observe(mark.q)? {
                    return Err("unexpected early opening");
                }
            }
            if self.step == m.ticks {
                self.audit.old_peak = self.field.balance().light;
            }
        }
        Ok(())
    }

    /// A control, never part of the uninterrupted trajectory. Account for
    /// the change of energy and spin caused by the substituted state.
    pub fn replace(&mut self, other: Field, mesh: Mesh) {
        let before = self.field.balance();
        let after = other.balance();
        let work = after.energy - before.energy;
        self.audit.edit_energy += work;
        self.initial_energy += work;
        self.initial_spin += after.spin - before.spin;
        self.mesh = mesh;
        self.field = other;
    }

    pub fn go(&self, lamps: [Lamp; 2]) -> Result<(Pair, Audit)> {
        let run = self.travel(lamps, None)?;
        Ok((run.first, run.audit))
    }

    pub fn travel(&self, lamps: [Lamp; 2], votes: Option<[(Verdict, Lamp); 2]>) -> Result<Run> {
        let mut v = self.field.clone();
        let m = self.mesh;
        let mut audit = self.audit;
        let mut marks = self.points;
        let mut clocks = self.clocks;
        for (clock, lamp) in clocks.iter_mut().zip(lamps) {
            clock.set_alarm(lamp.alarm)?;
        }
        let mut active = false;
        let mut reports: [Option<Station>; 2] = [None, None];
        let mut bits = [false; 2];
        let mut reply_steps = [0; 2];
        let mut completed = [0; 2];
        let horizon = if votes.is_some() { 64 } else { 38 };
        for step in self.step + 1..=horizon * m.ticks {
            v.carry(&mut marks, m.dt())?;
            if !active {
                audit.dark = audit.dark.max(v.dark_error(m.n));
            }
            let mut actions = Vec::new();
            for k in 0..2 {
                let mark = v.read(marks[k])?;
                audit.observe(marks, k, mark.spin);
                if !active {
                    audit.pre_tilt = audit.pre_tilt.max(mark.q[2].abs());
                }
                if clocks[k].observe(mark.q)? {
                    audit.opened[k] = step;
                    if !active {
                        audit.old_light = v.balance().light;
                    }
                    active = true;
                    if lamps[k].angle != 0. {
                        actions.push(lamps[k].at(marks[k]));
                    }
                }
                if completed[k] == 0 && clocks[k].trace().is_some() {
                    completed[k] = step;
                }
                if let Some(vote) = votes {
                    if let Some(listener) = &mut reports[k] {
                        listener.observe(mark.q)?;
                    } else if clocks[k].age().is_some_and(|age| age >= vote[k].1.alarm) {
                        let first = clocks[k].trace().ok_or("premature vote")?;
                        bits[k] = (vote[k].0)(&first)?;
                        reply_steps[k] = step;
                        reports[k] = Some(Station::reopen(mark.q)?);
                        let mut action = vote[k].1.at(marks[k]);
                        action.angle *= if bits[k] { 2. } else { -2. };
                        actions.push(action);
                    }
                }
            }
            if !actions.is_empty() {
                audit.turn(&mut v, &actions)?;
            }
            if let [Some(a), Some(b)] = clocks.map(|s| s.trace()) {
                let report = if votes.is_some() {
                    let [Some(x), Some(y)] = reports.map(|o| o.and_then(|r| r.trace())) else {
                        continue;
                    };
                    Some([x, y])
                } else {
                    None
                };
                let final_state = v.balance();
                audit.energy_drift =
                    (final_state.energy - self.initial_energy) / self.initial_energy;
                audit.spin_drift =
                    (final_state.spin - self.initial_spin + audit.spin_cost) / self.initial_spin;
                return Ok(Run {
                    first: [a, b],
                    audit,
                    report,
                    bits,
                    reply_steps,
                    completed,
                });
            }
        }
        Err("incomplete records")
    }
}
