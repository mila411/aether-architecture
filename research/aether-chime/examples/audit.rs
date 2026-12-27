#![forbid(unsafe_code)]
//! Independent medium-time integration. Reuse the clocked lamp input.
//! No Chime steps, delay lines, bearing, contacts or event readers steer the trajectory.
//! Send the mean velocity from each strip. Its lost variance is visible
//! as a flux defect, never silently returned to the device.
use aether_chime::{drive::Lamps, Result};
use std::array::from_fn;

fn advance<const N: usize>(
    mut x: [f64; N],
    h: f64,
    coarse: bool,
    f: impl Fn([f64; N]) -> [f64; N],
) -> [f64; N] {
    let count = if coarse {
        2
    } else {
        ((h * 4096.) as usize).max(2)
    };
    let dt = h / count as f64;
    for _ in 0..count {
        let at = |k: [f64; N], u: f64| from_fn(|i| x[i] + u * k[i]);
        let a = f(x);
        let b = f(at(a, dt / 2.));
        let c = f(at(b, dt / 2.));
        let d = f(at(c, dt));
        x = from_fn(|i| x[i] + dt * (a[i] + 2. * b[i] + 2. * c[i] + d[i]) / 6.);
    }
    x
}
fn lag<T: Copy + Default>(history: &[T], k: usize) -> T {
    history
        .len()
        .checked_sub(k)
        .map(|j| history[j])
        .unwrap_or_default()
}
fn norm<const N: usize>(v: [f64; N]) -> f64 {
    v.iter().map(|a| a * a).sum()
}
#[derive(Default, Clone, Copy)]
struct Spring([f64; 3]);
impl Spring {
    fn step(&mut self, h: f64, a: f64, [m, k, d]: [f64; 3], loss: &mut f64) -> (f64, f64) {
        if m == 0. {
            assert_eq!([k, d], [0., 1.]);
            return (0., h * a * a);
        }
        let last = self.0;
        self.0 = advance(last, h, false, |[x, v, _]| {
            [v, (2. * a - (1. + d) * v - k * x) / m, d * v * v]
        });
        let b = (self.0[0] - last[0]) / h - a;
        let energy = |[x, v, w]: [f64; 3]| 0.5 * (k * x * x + m * v * v) + w;
        *loss += (h * (a * a - b * b) + energy(last) - energy(self.0)).abs();
        (b, self.0[2] - last[2])
    }
}

type Port = [f64; 3];
#[derive(Clone, Copy)]
struct Bearing {
    mass: f64,
    drag: f64,
    cable: bool,
    coarse: bool,
    y: [f64; 6], // angle, angular velocity, heat and three displacements
}
impl Bearing {
    fn new(mass: f64, drag: f64, cable: bool) -> Self {
        Self {
            mass,
            drag,
            cable,
            coarse: false,
            y: [std::f64::consts::FRAC_PI_4, 0., 0., 0., 0., 0.],
        }
    }
    fn step(&mut self, h: f64, [l, r]: [Port; 2], back: f64, loss: &mut f64) -> ([Port; 2], f64) {
        let g = if self.cable { self.drag.sqrt() } else { 0. };
        let old = self.y;
        self.y = advance(old, h, self.coarse, |y| {
            let (s, c) = y[0].sin_cos();
            let w = y[1];
            let mut out = [0.; 6];
            let mut torque = 2. * g * back - self.drag * w;
            for j in 0..3 {
                let x = y[j + 3];
                out[j + 3] = 2. * (l[j] * c + r[j] * s);
                torque += x * (2. * (c * r[j] - s * l[j]) - w * x);
            }
            out[0] = w;
            out[1] = torque / self.mass;
            if !self.cable {
                out[2] = self.drag * w * w;
            }
            out
        });
        let ends =
            |y: [f64; 6]| [y[0].cos(), y[0].sin()].map(|v| from_fn::<_, 3, _>(|j| v * y[3 + j]));
        let (a, b) = (ends(old), ends(self.y));
        let out: [Port; 2] = from_fn(|i| from_fn(|j| (b[i][j] - a[i][j]) / h - [l, r][i][j]));
        let line = g * (self.y[0] - old[0]) / h - back;
        let flux = norm(l) + norm(r) + back * back - norm(out[0]) - norm(out[1]) - line * line;
        let energy = |y: [f64; 6]| 0.5 * self.mass * y[1] * y[1] + y[2];
        *loss += (h * flux + energy(old) - energy(self.y)).abs();
        (out, line)
    }
}

#[derive(Default)]
struct Row {
    first: Option<f64>,
    second: Option<f64>,
    total: f64,
    returned: f64,
    loss: f64,
}
impl Row {
    fn write(&self, n: usize, case: &str, mode: &str, signs: &str) {
        let date = |o: Option<f64>| o.map_or("-".into(), |x| format!("{x:.12}"));
        assert!(self.loss.is_finite() && self.total.is_finite() && self.returned.is_finite());
        println!(
            "{n},{case},{mode},{signs},{},{},{:.12},{:.12},{:.6e}",
            date(self.first),
            date(self.second),
            self.total,
            self.returned,
            self.loss
        );
    }
}
fn when(i: usize, h: f64, before: f64, inc: f64, goal: f64) -> Option<f64> {
    (before < goal && before + inc >= goal).then(|| h * (i as f64 + (goal - before) / inc))
}

fn bench(n: usize, case: &str, flight: f64, gap: f64, connected: bool, opposed: bool) -> Row {
    let h = 1. / n as f64;
    let dark = case == "dark";
    let load = if matches!(case, "flip" | "dark") {
        [0.0625, 1., 0.75]
    } else {
        [0.125, 0.25, 2.]
    };
    let mut body = Spring::default();
    let mut turns = Bearing::new(0.01, 0.01, true);
    let mut to = vec![];
    let mut from = vec![];
    let delay = (n as f64 * flight) as usize;
    let mut row = Row::default();
    for i in 0..12 * n {
        let t = i as f64 * h;
        let mut port = [[0.; 3]; 2];
        for (start, negative) in [(1., false), (1. + gap, opposed)] {
            if (start..start + 0.5).contains(&t) {
                port[0][0] = 0.5;
                port[1][0] = 0.5;
            }
            if (start + 0.75..start + 1.25).contains(&t) {
                port[0][0] = if negative { -0.5 } else { 0.5 };
                port[1][0] = -port[0][0];
            }
        }
        if dark && t >= 1. + gap {
            port[0][0] *= 1.28125;
            port[1][0] *= 1.28125;
        }
        let is_dark = |u: f64| dark && row.first.is_some_and(|v| u >= v) && u < 1. + gap + flight;
        let r = if connected && (!dark || is_dark(t - flight)) {
            lag(&from, delay)
        } else {
            0.
        };
        let (_, sent) = turns.step(h, port, r, &mut row.loss);
        let (answer, work) = body.step(
            h,
            if is_dark(t) { 0. } else { lag(&to, delay) },
            load,
            &mut row.loss,
        );
        to.push(sent);
        from.push(answer);
        row.first = row.first.or_else(|| when(i, h, row.total, work, 1. / 128.));
        row.second = row
            .second
            .or_else(|| when(i, h, row.total, work, 2. / 128.));
        row.total += work;
        row.returned += h * answer * answer;
    }
    row
}
fn post(
    lamps: &Lamps,
    case: &str,
    mode: &str,
    coarse: bool,
    mut record: impl FnMut(Port, Port),
) -> Row {
    let n = lamps.mesh();
    let h = 1. / n as f64;
    let load = [0.125, 0.25, 2.];
    let mut damper = load;
    let muffler = match case {
        "quiet" => [0., 0., 1.],
        "sounding" => load,
        _ => [0.125, 0.25, 12.],
    };
    let mut turns = if case == "tuned" {
        Bearing::new(0.002, 0.1, false)
    } else {
        Bearing::new(0.001, 0.001, false)
    };
    let mut body = Spring::default();
    turns.coarse = coarse;
    let mut stub = [Spring::default(); 2];
    let mut up: [Vec<Port>; 2] = [vec![], vec![]];
    let mut down: [Vec<Port>; 2] = [vec![], vec![]];
    let mut bills: Vec<[f64; 2]> = vec![];
    let mut answers: Vec<[f64; 2]> = vec![];
    let report = |w: f64| {
        let r = 0.0095 * w / 0.3845 / h;
        [r, (r - r * r).sqrt()]
    };
    let kept = 0.375 / 0.3845;
    let mut row = Row::default();
    let (mut dose, mut shaft, mut caught) = (0., 0., 0.);
    for (i, &[l, r]) in lamps.strips().iter().enumerate() {
        let input = [lag(&up[0], 5 * n / 8), lag(&up[1], 3 * n / 8)];
        let (pair, _) = turns.step(h, input, 0., &mut row.loss);
        if coarse && row.loss > 0.05 {
            let slider = [turns.y[3], turns.y[4], turns.y[5]];
            let stiffness = h * 0.5 * (norm(slider) + turns.drag) / turns.mass;
            println!(
                "{n},{case},{mode},{i},{:.10},{:.10},{:.10}",
                row.loss, turns.y[1], stiffness
            );
            return row;
        }
        let a = lag(&down[0], 3 * n / 8);
        let b = lag(&down[1], 5 * n / 8);
        let amount = h * (b[0] * b[0] + b[1] * b[1]);
        let mut discharge = 0.;
        if row.first.is_none() {
            row.first = when(i, h, dose, amount, 0.0095);
            let fraction = if amount > 0. {
                ((0.0095 - dose) / amount).min(1.)
            } else {
                1.
            };
            caught = (shaft + r * kept * fraction - 0.375).max(0.);
        } else if mode != "held" {
            let after = caught * (-2. * h).exp();
            discharge = ((caught - after) / h).sqrt();
            caught = after;
        }
        shaft += r * kept;
        dose += amount;
        let [x, y] = report(r);
        record([x, y, discharge], b);
        up[1].push([x, y, discharge]);
        let (out, paid) = body.step(h, a[2], damper, &mut row.loss);
        row.returned += h * out * out;
        let earned = if matches!(mode, "idle" | "heat") {
            l
        } else {
            l + paid
        };
        row.second = row
            .second
            .or_else(|| when(i, h, row.total, earned * kept, 0.375));
        row.total += kept * earned;
        if mode == "clutch" && row.second.is_some() {
            damper[2] = 0.;
        }
        let [p, q] = lag(&answers, n / 8);
        up[0].push([p, q, out]);
        let previous = lag(&bills, n / 8);
        answers.push(from_fn(|j| {
            stub[j].step(h, previous[j], muffler, &mut row.loss).0
        }));
        bills.push(report(if mode == "heat" { l } else { l + paid }));
        down[0].push(pair[0]);
        down[1].push(pair[1]);
    }
    row
}
// Send an independently computed trace to the *original* optical
// observer afterwards. This checks for dependence on the forward solver.
fn replay() -> Result<()> {
    use aether_chime::{
        arm::Light,
        listen::{Calibration, Reader},
    };
    println!("n,mode,read,paid,need,change,peak,mismatch,bill,loss,budget,discrepancy,base");
    for n in [256, 512, 1024, 2048, 4096] {
        let lamps = Lamps::new(n)?;
        for mode in ["shaft", "idle", "heat", "held", "clutch"] {
            let mut data = Vec::new();
            post(&lamps, "tuned", mode, false, |sent, received| {
                data.push(Light { sent, received })
            });
            let mut reader = Reader::new(n, Calibration::default())?;
            let (mut paid, mut need, mut change) = (0, 0, 0);
            let mut end = Default::default();
            let mut budget = 0;
            let mut base = None;
            for (i, sample) in data.iter().enumerate() {
                end = reader.hear(*sample)?;
                if paid == 0 && end.paid() {
                    paid = i + 1;
                }
                if need == 0 && end.necessary() {
                    need = i + 1;
                }
                if budget == 0 && end.budget() {
                    budget = i + 1;
                    base = end.without();
                }
                if change == 0 && end.change() {
                    change = i + 1;
                }
            }
            println!(
                "{n},{mode},{},{paid},{need},{change},{:.9e},{:.9e},{:.12},{:.12},{budget},{:.9e},{}",
                data.len(),
                end.peak_defect,
                end.mismatch,
                end.bill.unwrap(),
                end.removed,end.discrepancy,base.map_or("-".into(),|b|format!("{b:.12}"))
            );
        }
    }
    Ok(())
}
fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("replay") => return replay(),
        Some("stress") => {
            let lamps = Lamps::new(256)?;
            println!("n,case,mode,strip,defect,speed,decay");
            for mode in ["shaft", "idle", "heat", "clutch"] {
                let row = post(&lamps, "quiet", mode, true, |_, _| {});
                assert!(row.loss > 0.05);
            }
            return Ok(());
        }
        Some(_) => return Err("use no arguments, replay or stress"),
        None => {}
    }
    println!("n,case,mode,signs,first,second,total,returned,defect");
    for n in [256, 512, 1024, 2048, 4096] {
        let lamps = Lamps::new(n)?;
        for case in ["quiet", "sounding", "tuned"] {
            for mode in ["shaft", "idle", "heat", "held", "clutch"] {
                post(&lamps, case, mode, false, |_, _| {}).write(n, case, mode, "-");
            }
        }
        for (case, flight, gap) in [
            ("flip", 0.75, 2.125),
            ("dark", 0.75, 2.125),
            ("long", 1.125, 2.25),
            ("short", 0.375, 2.25),
        ] {
            for connected in [false, true] {
                for opposed in [false, true] {
                    bench(n, case, flight, gap, connected, opposed).write(
                        n,
                        case,
                        if connected { "back" } else { "dump" },
                        if opposed { "+-" } else { "++" },
                    );
                }
            }
        }
    }
    Ok(())
}
