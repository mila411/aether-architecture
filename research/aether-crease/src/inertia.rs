//! Give the sliding end kinetic energy. Launch is prescribed on the
//! same line as in the zero-inertia construction. No terminal state
//! is supplied. All comparisons of returns use the receiver coordinate.
use crate::{
    alias::{History, DELAY, END_DRAG},
    guide::{Ray, Slide},
    Result,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Point {
    pub speed: f64,
    pub extension: f64,
    pub arrival: f64,
    pub field: f64,
    pub incident: f64,
    pub reflected: f64,
    pub drag: f64,
    pub kinetic_change: f64,
}
impl Point {
    pub fn residual(self) -> f64 {
        self.incident - self.reflected - self.drag - self.kinetic_change
    }
}

#[derive(Clone, Copy, Default)]
struct State {
    v: f64,
    x: f64,
    input: f64,
    out: f64,
    heat: f64,
}
impl State {
    fn step(self, d: Self, h: f64) -> Self {
        Self {
            v: self.v + h * d.v,
            x: self.x + h * d.x,
            input: self.input + h * d.input,
            out: self.out + h * d.out,
            heat: self.heat + h * d.heat,
        }
    }
}
/// Direct evolution. The lab parameter is x, the medium sees launch
/// increments ds, the mirror accelerates in wall time.
pub fn evolve(world: History, mass: f64, per_unit: u32) -> Result<Vec<Point>> {
    if !(0.015625..=4.).contains(&mass)
        || !(64..=16384).contains(&per_unit)
        || mass * (per_unit as f64) < 48.
    {
        return Err("choose mass in [1/64,4] and at least 48 steps per mass");
    }
    let h = 1. / per_unit as f64;
    let l = world.point(-8.);
    let v0 = Slide::new(END_DRAG, 0.)?.at(l.amp * l.amp, 0.).speed;
    let mut state = State {
        v: v0,
        ..State::default()
    };
    let deriv = |state: State, x: f64| -> Result<State> {
        let f = world.point(x);
        let i = f.amp * f.amp;
        let v = state.v;
        let k = Ray::moving(v)?.k;
        let dw = f.ds / (1. - v);
        Ok(State {
            v: dw * (2. * i * k - END_DRAG * v) / mass,
            x: dw * v,
            input: f.ds * i,
            out: f.ds * i * k,
            heat: dw * END_DRAG * v * v,
        })
    };
    let n = 16 * per_unit;
    let mut result = Vec::with_capacity(n as usize + 1);
    for j in 0..=n {
        let x = j as f64 * h - 8.;
        let l = world.point(x);
        let v = state.v;
        result.push(Point {
            speed: v,
            extension: state.x,
            arrival: l.s + DELAY + 2. * state.x,
            field: Ray::moving(v)?.reflect(l.amp),
            incident: state.input,
            reflected: state.out,
            drag: state.heat,
            kinetic_change: mass * (v * v - v0 * v0) / 2.,
        });
        if j == n {
            break;
        }
        let a = deriv(state, x)?;
        let b = deriv(state.step(a, h / 2.), x + h / 2.)?;
        let c = deriv(state.step(b, h / 2.), x + h / 2.)?;
        let d = deriv(state.step(c, h), x + h)?;
        state = state
            .step(a, h / 6.)
            .step(b, h / 3.)
            .step(c, h / 3.)
            .step(d, h / 6.);
    }
    Ok(result)
}

#[derive(Clone, Copy, Debug)]
pub struct Distance {
    pub first: f64,
    pub last: f64,
    pub peak: f64,
    pub rms: f64,
    pub balance: f64,
}
/// Compare piecewise linear records over their common return interval.
/// The two sets of knots need not agree. Integrate the squared linear
/// difference on the union of the knot sets.
pub fn compare(left: History, mass: f64, per_unit: u32) -> Result<Distance> {
    let a = evolve(left, mass, per_unit)?;
    let b = evolve(left.partner(), mass, per_unit)?;
    let mut i = 0;
    let mut j = 0;
    let first = a[0].arrival;
    let mut t = first;
    let mut last = a[0].field - b[0].field;
    let mut peak = last.abs();
    let mut sum = 0.;
    let lerp = |p: Point, q: Point, r: f64| {
        p.field + (q.field - p.field) * ((r - p.arrival) / (q.arrival - p.arrival))
    };
    while i + 1 < a.len() && j + 1 < b.len() {
        let r = a[i + 1].arrival.min(b[j + 1].arrival);
        if r <= t {
            return Err("return order lost");
        }
        let d = lerp(a[i], a[i + 1], r) - lerp(b[j], b[j + 1], r);
        sum += (r - t) * (last * last + last * d + d * d) / 3.;
        peak = peak.max(d.abs());
        last = d;
        t = r;
        if r == a[i + 1].arrival {
            i += 1
        }
        if r == b[j + 1].arrival {
            j += 1
        }
    }
    let balance = a
        .iter()
        .chain(b.iter())
        .map(|a| a.residual().abs())
        .fold(0., f64::max);
    Ok(Distance {
        first,
        last: t,
        peak,
        rms: (sum / (t - first)).sqrt(),
        balance,
    })
}
