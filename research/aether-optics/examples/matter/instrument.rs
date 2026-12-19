//! Passive labels on the spin flow. The experimenter sees the trajectory.
//! Only local displacement samples reach Clock.
use super::{formation::excite_pair, Lattice, Law, Mesh, Result};
use aether_optics::matter::{Clock, Reading};

#[derive(Clone, Copy, Debug)]
pub(super) enum Seed {
    Packet,
    After12(f64),
    PairX,
    PairY,
}

impl Seed {
    pub fn prepare(self, mesh: Mesh, law: Law, twist: f64) -> Result<Lattice> {
        match self {
            Self::Packet => mesh.packet(law, 2.6, twist, Some(16.)),
            Self::After12(push) => {
                let mut space = mesh.packet(law, 2.6, twist, Some(16.))?;
                mesh.advance(&mut space, 12)?;
                super::inertia::pressure(&mut space, 2.6, push)?;
                Ok(space)
            }
            Self::PairX | Self::PairY => {
                let mut space = excite_pair(mesh, law, 1., twist, matches!(self, Self::PairY))?;
                mesh.advance(&mut space, 60)?;
                Ok(space)
            }
        }
    }
}

pub(super) type Point = [f64; 2];
const AXES: [Point; 4] = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]];
const MIN_SPIN: f64 = 0.01;

#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    pub centre: Point,
    pub ends: [Point; 4],
    pub turns: f64,
}

pub(super) fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn mix(a: Point, b: Point, f: f64) -> Point {
    [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])]
}

fn shift(p: Point, v: Point, dt: f64) -> Point {
    [p[0] + dt * v[0], p[1] + dt * v[1]]
}

fn local(l: &Lattice, p: Point) -> Result<Reading> {
    l.read_periodic(p).ok_or("invalid position")
}

fn velocity(l: &Lattice, p: Point) -> Result<Point> {
    local(l, p)?
        .transport(MIN_SPIN)
        .ok_or("mark lost its supporting spin")
}

impl Frame {
    pub fn between(self, other: Self, f: f64) -> Self {
        Self {
            centre: mix(self.centre, other.centre, f),
            ends: std::array::from_fn(|i| mix(self.ends[i], other.ends[i], f)),
            turns: self.turns + f * (other.turns - self.turns),
        }
    }

    // Artificially hold the initial lengths fixed on precisely the same
    // accelerated centre trajectory. Only the optical control sees this.
    pub fn rigid(self, radius: f64) -> Self {
        Self {
            ends: AXES.map(|axis| shift(self.centre, axis, radius)),
            ..self
        }
    }

    pub fn radii(self) -> [f64; 4] {
        self.ends.map(|p| distance(p, self.centre))
    }
}

fn start_point(space: &Lattice, centred: bool) -> Point {
    let mut point = [0.; 2];
    // Optional *initial* placement at the centroid of internal spin.
    // This is a preparation, not an ongoing correction to the trajectory.
    if centred {
        let mut spin = 0.;
        for (x, y, s) in space.samples() {
            point[0] += x * s.spin();
            point[1] += y * s.spin();
            spin += s.spin();
        }
        point = point.map(|a| a / spin);
    }
    point
}

// The initial marks are where the spin density first drops through a
// fraction of its central value. They are never reset to that contour.
fn labels(space: &Lattice, origin: Point, fraction: f64) -> Result<[Point; 5]> {
    let mut points = [origin; 5];
    let level = fraction * local(space, points[0])?.spin;
    for (index, axis) in AXES.iter().enumerate() {
        let h = space.spacing();
        let mut last = local(space, points[0])?.spin;
        let mut found = false;
        for i in 1..=space.side() / 2 {
            let r = h * i as f64;
            let spin = local(space, shift(points[0], *axis, r))?.spin;
            if spin <= level && last > level {
                points[index + 1] =
                    shift(points[0], *axis, r - h + h * (last - level) / (last - spin));
                found = true;
                break;
            }
            last = spin;
        }
        if !found {
            return Err("no material edge");
        }
    }
    Ok(points)
}

pub(super) fn trace(
    mesh: Mesh,
    space: Lattice,
    fraction: f64,
    centred: bool,
    turns: f64,
) -> Result<Vec<Frame>> {
    let origin = start_point(&space, centred);
    trace_from(mesh, space, origin, Some(fraction), turns)
}

pub(super) fn trace_from(
    mesh: Mesh,
    mut space: Lattice,
    origin: Point,
    fraction: Option<f64>,
    turns: f64,
) -> Result<Vec<Frame>> {
    let mut points = if let Some(level) = fraction {
        labels(&space, origin, level)?
    } else {
        [origin; 5]
    };
    let mut clock = Clock::start(local(&space, points[0])?.dial)?;
    let mut frames = Vec::new();
    let mut elapsed = 0.;
    // A laboratory stop limit only. All exposures are scheduled by turns.
    for _ in 0..=mesh.steps * 80 {
        frames.push(Frame {
            centre: points[0],
            ends: [points[1], points[2], points[3], points[4]],
            turns: elapsed,
        });
        if elapsed >= turns {
            return Ok(frames);
        }
        let mut before = [[0.; 2]; 5];
        for (p, v) in points.iter().zip(&mut before) {
            *v = velocity(&space, *p)?;
        }
        space.step(mesh.dt())?;
        for (p, v) in points.iter_mut().zip(before) {
            let end = velocity(&space, shift(*p, v, mesh.dt()))?;
            *p = shift(*p, mix(v, end, 0.5), mesh.dt());
            velocity(&space, *p)?;
        }
        elapsed = clock.read(local(&space, points[0])?.dial)?;
    }
    Err("clock did not reach the closing turn")
}

pub(super) fn at(frames: &[Frame], step: f64) -> Frame {
    let i = (step as usize).min(frames.len() - 2);
    frames[i].between(frames[i + 1], step - i as f64)
}

pub(super) fn launch(frames: &[Frame], turn: f64) -> Result<f64> {
    let n = frames.partition_point(|frame| frame.turns < turn);
    if n == 0 || n >= frames.len() {
        return Err("launch outside recorded turns");
    }
    let previous = frames[n - 1].turns;
    Ok((n - 1) as f64 + (turn - previous) / (frames[n].turns - previous))
}
