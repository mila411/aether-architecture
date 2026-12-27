#![forbid(unsafe_code)]
//! Independent medium-time check of the shared soft rig. Uses Shuttle's
//! matched drive, with none of Yoke's propagation, contacts or joint code.
//! The mesh averages intercepted energy at each moving front. This loses
//! subcell structure, especially at the leading edge of a discharge.
use aether_shuttle::{
    bridge::Feed,
    shuttle::{rig, TURN},
    Pair, Result,
};

const LEG: [f64; 2] = [0.625, 0.375];
const G: f64 = 0.999;
const FEE: f64 = 0.0095;
const WORK: f64 = 0.375;

#[derive(Default, Clone, Copy)]
struct Launch {
    clock: [f64; 4],
    energy: f64,
    bill: f64,
    release: f64,
}
impl Launch {
    fn power_integral(self) -> f64 {
        self.energy + self.bill + self.release
    }
}
#[derive(Default, Clone, Copy)]
struct Front {
    u: f64,
    clock: [[f64; 4]; 2],
    meter: [[f64; 3]; 2],
}

#[derive(Default, Clone, Copy)]
struct End {
    arrival: [f64; 4],
    dials: [f64; 3],
    speed: f64,
    pitch: f64,
    lit: Option<f64>,
    closure: Option<f64>,
    stroke: Option<f64>,
    witness: Option<f64>,
    charge: f64,
    retained: f64,
    cursor: usize,
}

#[derive(Clone, Copy)]
struct Plan {
    sub: usize,
    feed: [f64; 2],
    travel: bool,
    inertia: f64,
    drag: f64,
    mute: bool,
}

/// Continuous equations for theta, its derivative, three sliding
/// displacements, six integrated readings and two energy accounts.
type State = [f64; 13];
type Incident = [[f64; 3]; 2];
fn slope(y: State, w: Incident, (inertia, drag): (f64, f64)) -> State {
    let mut dy = [0.; 13];
    let (s, c) = y[0].sin_cos();
    dy[0] = y[1];
    let mut torque = -drag * y[1];
    for j in 0..3 {
        let x = y[2 + j];
        let dx = 2. * (c * w[0][j] + s * w[1][j]);
        dy[2 + j] = dx;
        let left = c * dx - s * x * y[1] - w[0][j];
        let right = s * dx + c * x * y[1] - w[1][j];
        torque += x * (c * (w[1][j] - right) - s * (w[0][j] - left));
        if j == 2 {
            dy[7] = left * left;
            dy[10] = right * right;
            dy[12] = w[0][j].powi(2) + w[1][j].powi(2) - dy[7] - dy[10];
        } else {
            dy[5] += left * left;
            dy[8] += right * right;
            if j == 0 {
                dy[6] = left;
                dy[9] = right;
            }
        }
    }
    dy[1] = torque / inertia;
    dy[11] = drag * y[1] * y[1];
    dy
}
fn advance(s: State, w: Incident, h: f64, m: (f64, f64)) -> State {
    let step = |d: State, r: f64| std::array::from_fn(|i| s[i] + d[i] * r);
    let a = slope(s, w, m);
    let b = slope(step(a, 0.5 * h), w, m);
    let c = slope(step(b, 0.5 * h), w, m);
    let d = slope(step(c, h), w, m);
    step(
        std::array::from_fn(|i| a[i] + 2. * b[i] + 2. * c[i] + d[i]),
        h / 6.,
    )
}

fn locate(t: f64, h: f64, old: f64, new: f64, level: f64) -> Option<f64> {
    (old < level && new >= level).then(|| t - h * (new - level) / (new - old))
}

struct Medium {
    plan: Plan,
    n: usize,
    launches: Vec<[Launch; 2]>,
    fronts: Vec<Front>,
    previous: [Launch; 2],
    hands: [End; 2],
    angle: State,
    z: f64,
    energy: f64,
}
impl Medium {
    fn new(plan: Plan, n: usize) -> Self {
        let mut angle = [0.; 13];
        angle[0] = std::f64::consts::FRAC_PI_4;
        let mut hands = [End::default(); 2];
        if !plan.mute {
            hands[0].speed = 2.;
        }
        Self {
            plan,
            n,
            launches: vec![[Launch::default(); 2]],
            fronts: vec![Front::default()],
            previous: [Launch::default(); 2],
            hands,
            angle,
            z: 0.,
            energy: 0.,
        }
    }
    fn launch(&self, i: usize, t: f64) -> Launch {
        if t <= 0. {
            return Launch::default();
        }
        let p = t * self.n as f64;
        let k = p as usize;
        let a = self.launches[k][i];
        let b = self.launches[k + 1][i];
        let mix = |x: f64, y: f64| x + (y - x) * (p - k as f64);
        Launch {
            clock: std::array::from_fn(|j| mix(a.clock[j], b.clock[j])),
            energy: mix(a.energy, b.energy),
            bill: mix(a.bill, b.bill),
            release: mix(a.release, b.release),
        }
    }
    fn residual(&self) -> f64 {
        let a = self.angle;
        self.energy - a[5] - a[7] - a[8] - a[10] - a[11] - 0.5 * self.plan.inertia * a[1] * a[1]
    }
    fn turn(&mut self, t: f64, dt: f64) -> Result<()> {
        let a = LEG[0];
        let past = self.z;
        let mut z = past;
        let mut input = [Launch::default(); 2];
        let mut residual = f64::INFINITY;
        for _ in 0..32 {
            let dq = dt - a * (z - past);
            let mut intensity = 0.;
            for (i, ray) in input.iter_mut().enumerate() {
                *ray = self.launch(i, t - a * z - LEG[i]);
                intensity += (ray.power_integral() - self.previous[i].power_integral()) / dq;
            }
            // In the isolated replay, only the clock run uses a slide.
            if self.plan.mute {
                residual = 0.;
                break;
            }
            // Positive characteristic branch of the quadratic for dz/dt.
            let elastic = 0.125 * (z + past);
            let b = 0.75 + (1. - a) * elastic + a * intensity;
            let drive = intensity - elastic;
            let v = 2. * drive / (b + (b * b + 3. * (1. - a) * drive).sqrt());
            let trial = past + dt * v;
            residual = (trial - z).abs();
            z = trial;
            if residual < 3e-15 {
                break;
            }
        }
        if !(z >= 0. && residual < 2e-13) {
            return Err("unresolved translating interface");
        }
        let last = self.fronts.last().unwrap().u;
        if last < 16. {
            let u = t + (1. - a) * z;
            let dq = dt - a * (z - past);
            let gain = dq / (u - last);
            if !(gain > 0. && gain.is_finite()) {
                return Err("crossed fronts");
            }
            let mut w = [[0.; 3]; 2];
            for (i, p) in w.iter_mut().enumerate() {
                let bill = if self.plan.mute && i == 0 {
                    0.
                } else {
                    (input[i].bill - self.previous[i].bill) / dq
                };
                let charge = (input[i].release - self.previous[i].release) / dq;
                if !((0.0..=1.).contains(&bill) && charge >= 0.) {
                    return Err("nonphysical input in independent check");
                }
                *p = [
                    gain * bill,
                    gain * (bill * (1. - bill)).sqrt(),
                    gain * charge.sqrt(),
                ];
            }
            let width = u.min(16.) - last;
            self.energy += width * w.iter().flatten().map(|x| x * x).sum::<f64>();
            for _ in 0..self.plan.sub {
                self.angle = advance(
                    self.angle,
                    w,
                    width / self.plan.sub as f64,
                    (self.plan.inertia, self.plan.drag),
                );
            }
            let y = self.angle;
            self.fronts.push(Front {
                u: u.min(16.),
                clock: std::array::from_fn(|i| {
                    std::array::from_fn(|j| {
                        let begin = self.previous[1 - i].clock[j];
                        begin + (input[1 - i].clock[j] - begin) * (width / (u - last))
                    })
                }),
                meter: [[y[5], y[6], y[7]], [y[8], y[9], y[10]]],
            });
        }
        self.previous = input;
        self.z = z;
        Ok(())
    }

    fn arrive(&mut self, i: usize, t: f64) -> ([f64; 4], [f64; 3]) {
        let x = t - LEG[1 - i];
        if x <= 0. {
            return ([0.; 4], [0.; 3]);
        }
        let j = &mut self.hands[i].cursor;
        while self.fronts[*j + 1].u < x {
            *j += 1;
        }
        let a = self.fronts[*j];
        let b = self.fronts[*j + 1];
        let mix = |p: f64, q: f64| p + (q - p) * ((x - a.u) / (b.u - a.u));
        (
            std::array::from_fn(|k| mix(a.clock[i][k], b.clock[i][k])),
            std::array::from_fn(|k| mix(a.meter[i][k], b.meter[i][k])),
        )
    }
    fn solve(mut self, work: &[Pair]) -> Result<Self> {
        let h = 1. / self.n as f64;
        let tap = ((1. - G * G) / 3.).sqrt();
        for (j, loads) in work.iter().enumerate().skip(1) {
            let t = j as f64 * h;
            self.turn(t, h)?;
            let mut push = *self.launches.last().unwrap();
            for (i, v) in push.iter_mut().enumerate() {
                let (clock, meters) = self.arrive(i, t);
                let s = &mut self.hands[i];
                let m = [0.5, 1.25][i];
                let a = G * (clock[0] - s.arrival[0]) / h;
                let d = 0.5 * s.speed - a;
                let decay = (-0.5 * h / m).exp();
                let motion = a * h + 2. * m * d * (1. - decay);
                let next = s.pitch + a * h + motion;
                s.lit = s.lit.or_else(|| locate(t, h, s.pitch, next, 1.));
                s.pitch = next;
                s.speed = 2. * (a + d * decay);
                let third = (clock[2] - s.arrival[2]) / h;
                v.clock = [
                    v.clock[0] + motion,
                    tap * clock[0],
                    tap * clock[0],
                    clock[2],
                ];
                v.energy += a * a * h
                    + 4. * a * m * d * (1. - decay)
                    + d * d * m * (1. - decay * decay)
                    + h * (2. * (tap * a / G).powi(2) + third * third);
                let raw = [loads.0, loads.1][i] + self.plan.feed[i] * meters[2];
                v.bill = raw * FEE / (FEE + WORK);
                let kept = raw - v.bill;
                s.stroke = s.stroke.or_else(|| locate(t, h, s.retained, kept, WORK));
                s.witness = s
                    .witness
                    .or_else(|| locate(t, h, s.dials[2], meters[2], 1. / 128.));
                let k = usize::from(self.plan.travel);
                if s.closure.is_none() {
                    if let Some(date) = locate(t, h, s.dials[k], meters[k], FEE) {
                        s.closure = Some(date);
                        s.charge = (kept - (kept - s.retained) * (t - date) / h - WORK).max(0.);
                    }
                }
                if let Some(date) = s.closure {
                    v.release = s.charge * (1. - (-2. * (t - date)).exp());
                }
                s.arrival = clock;
                s.dials = meters;
                s.retained = kept;
            }
            self.launches.push(push);
        }
        Ok(self)
    }
}
fn trial(plan: Plan, n: usize) -> Result<Medium> {
    let early = Medium::new(
        Plan {
            mute: false,
            ..plan
        },
        n,
    )
    .solve(&vec![Pair::ZERO; 4 * n + 1])?
    .hands;
    let mut r = rig(0.25, WORK, 0.)?;
    r.origins = Pair(
        early[0].lit.ok_or("left trigger")?,
        early[1].lit.ok_or("right trigger")?,
    );
    let mut shaft = Vec::new();
    r.run(&Feed::oblique(TURN)?, n, 16., false, |s| {
        shaft.push(s.work())
    })?;
    let world = Medium::new(plan, n).solve(&shaft)?;
    if !plan.mute && early.map(|e| e.lit) != world.hands.map(|e| e.lit) {
        return Err("trigger depends on future");
    }
    Ok(world)
}
fn isolated(crossed: bool) -> Result<()> {
    let keys = if crossed { "inertia,drag" } else { "case" };
    println!("{keys},n,share,close_r,stroke_l,retained,dose_l,dose_r,back_l,back_r,brake,spring_work,residual");
    let fmt = |o: Option<f64>| o.map_or_else(|| "NA".to_string(), |x| format!("{x:.11}"));
    let mut pairs = Vec::new();
    for (name, inertia) in [("mute", 0.01), ("light", 0.001), ("lighter", 0.0001)] {
        if crossed {
            for drag in [0.01, 0.001, 0.0001] {
                pairs.push((format!("{inertia},{drag}"), inertia, drag));
            }
        } else {
            pairs.push((name.to_string(), inertia, inertia));
        }
    }
    for (name, inertia, drag) in pairs {
        for n in [512, 2048, 4096] {
            for share in [0., 1.] {
                if crossed && (n == 512 || share == 0.) {
                    continue;
                }
                let plan = Plan {
                    mute: true,
                    feed: [share, 0.],
                    inertia,
                    drag,
                    travel: false,
                    sub: if n == 512 { 24 } else { 8 },
                };
                let r = trial(plan, n)?;
                let [l, p] = r.hands;
                let err = r.residual();
                if !err.is_finite() || err.abs() > 1e-6 {
                    return Err("isolated joint balance failed");
                }
                println!("{name},{n},{share},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{err:.6e}",
                    fmt(p.closure),fmt(l.stroke),l.retained,l.dials[0],p.dials[0],l.dials[2],p.dials[2],r.angle[11],r.angle[12]);
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args == ["--isolated"] {
        return isolated(false);
    }
    if args == ["--bearings"] {
        return isolated(true);
    }
    if !args.is_empty() {
        return Err("expected no arguments, --isolated or --bearings");
    }
    println!("case,n,close_l,close_r,stroke_l,stroke_r,return_r,retained,back_l,back_r,angle,brake,spring_work,residual,coarse_residual");
    let fmt = |o: Option<f64>| o.map_or_else(|| String::from("NA"), |x| format!("{x:.11}"));
    for key in [
        "empty",
        "one-percent",
        "full",
        "loop",
        "travel",
        "heavier",
        "edge",
    ] {
        let plan = Plan {
            mute: false,
            sub: 4,
            feed: match key {
                "empty" => [0.; 2],
                "one-percent" => [0.01, 0.],
                "edge" => [0.00915, 0.],
                "full" => [1., 0.],
                _ => [1.; 2],
            },
            travel: key == "travel",
            drag: 0.01,
            inertia: if key == "heavier" { 0.03 } else { 0.01 },
        };
        for n in [128, 256, 512, 1024, 2048, 4096] {
            let r = trial(plan, n)?;
            let [l, p] = r.hands;
            let a = r.angle;
            let residual = r.residual();
            // Retain the failed one-step balance as a diagnostic only.
            let coarse = if n == 128 {
                format!("{:.6e}", trial(Plan { sub: 1, ..plan }, n)?.residual())
            } else {
                String::from("NA")
            };
            if !residual.is_finite() || residual.abs() > 1e-6 {
                return Err("independent joint balance failed");
            }
            println!(
                "{key},{n},{},{},{},{},{},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{residual:.6e},{coarse}",
                fmt(l.closure),
                fmt(p.closure),
                fmt(l.stroke),
                fmt(p.stroke),
                fmt(p.witness),
                l.retained,
                l.dials[2],
                p.dials[2],
                a[0],
                a[11],
                a[12]
            );
        }
    }
    Ok(())
}
