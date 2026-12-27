#![forbid(unsafe_code)]
//! Independent replay for the two dark preparations and the length transition.
//! Use four absolute positions and velocities, RK4 of the port power, perfectly
//! inelastic common velocities and a search in outgoing ray energy. The
//! analytic solver is used only for the comparison record.

use aether_keel::{
    bench::{dark, expose, inquire, launch, stroke, twin, Road, Route},
    mechanics::Stop,
    Result,
};

const H: usize = 0; // hammer
const S: usize = 1; // seat
const D: usize = 2; // die
const R: usize = 3; // distant end

#[derive(Clone, Copy, Default)]
struct State {
    x: [f64; 4],
    v: [f64; 4],
    net_out: f64,
}
impl State {
    fn plus(mut self, rhs: Self, dt: f64) -> Self {
        for i in 0..4 {
            self.x[i] += dt * rhs.x[i];
            self.v[i] += dt * rhs.v[i];
        }
        self.net_out += dt * rhs.net_out;
        self
    }
}

#[derive(Default)]
struct Trace {
    // Contact times run from preparation. Optical times start at emission.
    events: Vec<(usize, f64, f64)>,
    turn: f64,
    arrival: f64,
    returned: f64,
    exit: f64,
    cost: f64,
    heat: f64,
    dark: Option<State>,
    final_state: State,
}

fn crossing(mut right: f64, reached: impl Fn(f64) -> bool) -> f64 {
    let mut left = 0.;
    for _ in 0..64 {
        let mid = (left + right) * 0.5;
        if reached(mid) {
            right = mid;
        } else {
            left = mid;
        }
    }
    right
}

struct Replay {
    s: State,
    mass: [f64; 4],
    side: f64,
    c: f64,
    dt: f64,
    time: f64,
    // Signed energy. Keep even the escaped packet on the balance sheet.
    light: f64,
    losses: f64,
    initial_energy: f64,
    energy_error: f64,
    momentum_error: f64,
    trace: Trace,
}
impl Replay {
    fn new(case: &str, l: usize, n: usize) -> Self {
        let (x, v, mass, side, c) = if l == 0 {
            let sign = if case == "toward" { 1. } else { -1. };
            (
                [3. / 512., 0., 1. / 128., -1.],
                [3. * sign, -sign, 0., 0.],
                [1. / 48., 1. / 16., 0.125, 0.5],
                2.,
                8.,
            )
        } else {
            (
                [0., 0., 1. / 16., -(l as f64) / 64.],
                [0.; 4],
                [0.125, 2., 0.5, 1.],
                0.,
                4.,
            )
        };
        let mut world = Self {
            s: State { x, v, net_out: 0. },
            mass,
            side,
            c,
            dt: 1. / n as f64,
            time: 0.,
            light: 0.,
            losses: 0.,
            initial_energy: 0.,
            energy_error: 0.,
            momentum_error: 0.,
            trace: Trace::default(),
        };
        world.initial_energy = world.energy();
        world
    }
    fn energy(&self) -> f64 {
        let q = self.s.x[H] - self.s.x[S];
        let kinetic: f64 = (0..4)
            .map(|i| 0.5 * self.mass[i] * self.s.v[i].powi(2))
            .sum();
        kinetic
            + q / 8.
            + q * q / 2.
            + self.light.abs()
            + self.s.net_out
            + self.losses
            + self.trace.heat
            - self.trace.cost
    }
    fn audit(&mut self) {
        let momentum =
            (0..4).map(|i| self.mass[i] * self.s.v[i]).sum::<f64>() + self.light / self.c;
        let error = self.energy() - self.initial_energy;
        assert!(error.is_finite() && momentum.is_finite());
        self.energy_error = self.energy_error.max(error.abs());
        self.momentum_error = self.momentum_error.max(momentum.abs());
    }
    fn step(&self, dt: f64, drive: f64) -> State {
        let s = self.s;
        let seated = s.x[H] == s.x[S] && s.v[H] == s.v[S];
        let rate = |p: State| {
            let u = p.v[H] - p.v[S];
            let outgoing = (u - drive).powi(2) + (self.side * u).powi(2);
            let f = if seated {
                0.
            } else {
                drive - (u - drive) - self.side * (self.side * u) - 0.125 - (p.x[H] - p.x[S])
            };
            State {
                x: p.v,
                v: [f / self.mass[H], -f / self.mass[S], 0., 0.],
                net_out: outgoing - drive.powi(2),
            }
        };
        let a = rate(s);
        let b = rate(s.plus(a, dt / 2.));
        let c = rate(s.plus(b, dt / 2.));
        let d = rate(s.plus(c, dt));
        s.plus(a.plus(b, 2.).plus(c, 2.).plus(d, 1.), dt / 6.)
    }
    fn strike(&mut self, i: usize) {
        let (m, b) = (self.mass[H], self.mass[i]);
        let (u, v) = (self.s.v[H], self.s.v[i]);
        assert!(if i == S { u < v } else { u > v });
        let common = (m * u + b * v) / (m + b);
        let loss = (m * u * u + b * v * v - (m + b) * common * common) / 2.;
        assert!(loss > 0.);
        self.trace.events.push((i, self.time, loss));
        self.losses += loss;
        self.s.x[H] = self.s.x[i];
        self.s.v[H] = common;
        self.s.v[i] = common;
    }

    // Follow a plateau or a ray. Reintegrate to each trial time inside
    // the step. After an impact the next step starts at that contact.
    fn run(&mut self, limit: f64, drive: f64, target: Option<usize>) {
        let start = self.time;
        let origin = self.s.x[if target == Some(H) { R } else { H }];
        while self.time < start + limit {
            let dt = self.dt.min(start + limit - self.time);
            let end = self.step(dt, drive);
            let mut span = dt;
            let mut event = None;
            for (i, sign) in [(S, 1.), (D, -1.)] {
                let gap = |s: State| sign * (s.x[H] - s.x[i]);
                let rate = |s: State| sign * (s.v[H] - s.v[i]);
                if gap(self.s) == 0. && rate(self.s) == 0. {
                    continue;
                }
                // A closing gap can turn inside this step.
                let stop = if rate(self.s) < 0. && rate(end) > 0. {
                    crossing(dt, |t| rate(self.step(t, drive)) >= 0.)
                } else {
                    dt
                };
                let test = if stop == dt {
                    end
                } else {
                    self.step(stop, drive)
                };
                if gap(test) <= 0. {
                    let hit = crossing(stop, |t| gap(self.step(t, drive)) <= 0.);
                    if hit <= span {
                        span = hit;
                        event = Some(i);
                    }
                }
            }
            if let Some(i) = target {
                let reached = |p: State, h: f64| {
                    self.light.signum() * (p.x[i] - origin) <= self.c * ((self.time - start) + h)
                };
                if reached(end, dt) {
                    let hit = crossing(dt, |t| reached(self.step(t, drive), t));
                    if hit <= span {
                        self.s = self.step(hit, drive);
                        self.time += hit;
                        self.audit();
                        return;
                    }
                }
            }
            assert!(self.time + span > self.time);
            self.s = if span == dt {
                end
            } else {
                self.step(span, drive)
            };
            self.time += span;
            if let Some(i) = event {
                self.strike(i)
            }
            self.audit();
        }
        assert!(target.is_none(), "unreached ray");
    }

    // Momentum fixes the body's velocity for each trial return energy.
    fn exchange(&mut self, i: usize, outgoing: f64) {
        let m = self.mass[i];
        let before = self.s.v[i];
        let after = before + (self.light - outgoing) / (m * self.c);
        let delta = m * (after * after - before * before) / 2. + outgoing.abs() - self.light.abs();
        if self.light == 0. {
            self.trace.cost = delta;
        } else if outgoing == 0. {
            self.trace.heat = -delta;
        } else {
            assert!(delta.abs() < 1e-14);
        }
        self.light = outgoing;
        self.s.v[i] = after;
        self.audit();
    }
    fn reflect(&mut self, i: usize) {
        let m = self.mass[i];
        let sign = self.light.signum();
        let u = self.s.v[i];
        let budget = self.light.abs() + m * u * u / 2.;
        let energy = crossing(budget, |trial| {
            let v = u + (self.light + sign * trial) / (m * self.c);
            trial + m * v * v / 2. >= budget
        });
        self.exchange(i, -sign * energy);
    }
    fn shoot(&mut self, scheduled: bool, probe: bool) {
        let (source, target, pulse) = if probe {
            self.run(1. / 64., -8., None);
            self.run(0.5, 0., None);
            self.trace.dark = Some(self.s);
            (R, H, 1. / 4096.)
        } else {
            (H, R, -0.72)
        };
        let t = self.time;
        let fixed = (self.s.x[H] - self.s.x[R]) / self.c;
        self.exchange(source, pulse);
        for i in [target, source] {
            if scheduled {
                self.run(fixed, 0., None);
            } else {
                self.run(2., 0., Some(i));
            }
            if i == target {
                self.reflect(i);
                self.trace.turn = self.time - t;
                self.trace.returned = self.light.abs();
            } else {
                self.trace.arrival = self.time - t;
                if probe {
                    self.exchange(i, 0.);
                } else {
                    self.reflect(i);
                    self.trace.exit = self.light.abs();
                    self.run(1.5, 0., None);
                    // No pending return, the striker rests against the seat
                    // and the die recedes. A missed second contact is final.
                    assert_eq!(self.s.x[H], self.s.x[S]);
                    assert_eq!(self.s.v[H], self.s.v[S]);
                    assert!(self.s.x[D] > self.s.x[H] && self.s.v[D] > self.s.v[H]);
                }
            }
        }
        self.trace.final_state = self.s;
    }
}

fn snapshot(r: Road, net_out: f64) -> State {
    let bodies = [r.rig.hammer(), r.rig.pedestal(), r.rig.die, r.end];
    State {
        x: bodies.map(|b| b.x),
        v: bodies.map(|b| b.v),
        net_out,
    }
}

fn reference(case: &str, l: usize) -> Result<Trace> {
    let mut trace = Trace::default();
    let mut record = |report: &aether_keel::bench::Record, offset: f64| {
        for event in &report.contacts {
            let i = match event.kind {
                Stop::Seat => S,
                Stop::Die => D,
            };
            trace.events.push((i, offset + event.at, event.loss));
        }
        report.mean_out + report.spread - report.incident
    };
    if l == 0 {
        let toward = case == "toward";
        let (_, prep) = expose(twin(toward), 128, |_| {})?;
        let net = record(&prep, 0.);
        let start = dark(toward, 128, 0.5)?;
        trace.dark = Some(snapshot(start, net));
        let read = inquire(start)?;
        trace.turn = read.outbound;
        trace.arrival = read.outbound + read.inbound;
        trace.returned = read.turn.outgoing.ok_or("absent probe")?.energy;
        trace.cost = read.send.cost;
        trace.heat = read.catch.heat;
        trace.final_state = snapshot(read.after, net + record(&read.record, prep.duration + 0.5));
    } else {
        let road = stroke(l as f64 / 64.);
        let route = if case == "free" {
            Route::Free
        } else {
            Route::Scheduled
        };
        let trip = launch(road, route, 1.5)?;
        trace.turn = trip.outbound;
        trace.arrival = trip.outbound + trip.inbound;
        trace.returned = trip.reflected.energy;
        trace.exit = trip.escaped.ok_or("absent exit")?.energy;
        trace.cost = trip.send.cost;
        trace.final_state = snapshot(trip.after, record(&trip.record, 0.));
    }
    Ok(trace)
}

fn gap(a: f64, b: f64) -> f64 {
    assert!(a.is_finite() && b.is_finite());
    (a - b).abs()
}
fn state_gap(a: State, b: State) -> f64 {
    let mut err = gap(a.net_out, b.net_out);
    for i in 0..4 {
        err = err.max(gap(a.x[i], b.x[i])).max(gap(a.v[i], b.v[i]));
    }
    err
}

fn compare(case: &str, l: usize, n: usize) -> Result<()> {
    let mut rk = Replay::new(case, l, n);
    rk.shoot(case == "scheduled", l == 0);
    let a = &rk.trace;
    let b = reference(case, l)?;
    assert_eq!(a.events.len(), b.events.len(), "{case} l={l} n={n}");
    let mut time = gap(a.turn, b.turn).max(gap(a.arrival, b.arrival));
    let mut loss: f64 = 0.;
    for ((i, t, w), (j, s, e)) in a.events.iter().zip(&b.events) {
        assert_eq!(i, j, "changed event order");
        let launch_at = if l == 0 { 1. / 64. + 0.5 } else { 0. };
        assert_eq!(*t < launch_at + a.turn, *s < launch_at + b.turn);
        assert_eq!(*t < launch_at + a.arrival, *s < launch_at + b.arrival);
        time = time.max(gap(*t, *s));
        loss = loss.max(gap(*w, *e));
    }
    let ray = gap(a.returned, b.returned)
        .max(gap(a.exit, b.exit))
        .max(gap(a.cost, b.cost))
        .max(gap(a.heat, b.heat));
    let mut state = state_gap(a.final_state, b.final_state);
    if let Some(dark) = a.dark {
        state = state.max(state_gap(dark, b.dark.ok_or("missing dark state")?));
    }
    let hits: Vec<_> = a.events.iter().filter(|e| e.0 == D).collect();
    let at = |k: usize| {
        hits.get(k)
            .map_or_else(|| "NA".to_string(), |e| format!("{:.15}", e.1))
    };
    let id = if l == 0 {
        "NA".to_string()
    } else {
        l.to_string()
    };
    println!("{case},{id},{n},{},{},{},{},{:.15},{:.15},{time:.10e},{loss:.10e},{ray:.10e},{state:.10e},{:.10e},{:.10e}",
        hits.len(), a.events.len() - hits.len(), at(0), at(1), a.arrival, a.returned, rk.energy_error, rk.momentum_error);
    // Allow fourth-order truncation of the fast twin transient and a
    // roundoff floor for the many small translations in the slower runs.
    let truncation = if l == 0 {
        (2048. / n as f64).powi(4)
    } else {
        0.
    };
    assert!(rk.momentum_error < 1e-11 && ray < 1e-9);
    assert!(time.max(loss) < 1e-10 + 1e-6 * truncation);
    assert!(state.max(rk.energy_error) < 1e-9 + 1e-5 * truncation);
    Ok(())
}

fn main() -> Result<()> {
    println!("case,l,n,strokes,seats,first,second,arrival,returned,max_time_error,max_loss_error,max_ray_error,max_state_error,max_energy_error,max_momentum_error");
    for n in [2048, 8192, 32768] {
        compare("toward", 0, n)?;
        compare("away", 0, n)?;
        for l in [96, 110, 111, 112, 114, 120] {
            compare("free", l, n)?;
            compare("scheduled", l, n)?;
        }
    }
    Ok(())
}
