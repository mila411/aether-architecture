//! One old transfer with new light. The lamps are optically upstream.
//! Their record can be generated once for mutually exclusive trials.
use super::{rings::prepare, tune::law};
use aether_ember::{device::SPLIT, junction::Pair, transport::UNIT};
use aether_undertone::{apparatus::*, Cascade, Light, Pair as Arms};
use std::f64::consts::FRAC_1_SQRT_2 as B;

struct LightRecord {
    samples: Vec<[f64; 2]>,
    error: f64,
}
impl LightRecord {
    fn new(name: &str) -> Self {
        let mut samples = Vec::with_capacity(3 * SPAN);
        let mut balance = 0.;
        if name == "old" {
            let tape = lamp();
            for k in 0..3 * SPAN {
                let x = tape[k % PERIOD];
                samples.push([x; 2]);
            }
        } else {
            let mut d = law(if name == "original" { 1. } else { 1.056 }, 192.);
            if name == "apart" {
                d.transmission = 0.;
            }
            let mut p = Pair::new(d, [UNIT; 2]).unwrap();
            balance = p.stored();
            for _ in 0..3 * SPAN {
                let z = p.receive().unwrap();
                let a = B * (z.bright + z.dark);
                let b = B * (z.dark - z.bright);
                let y = match name {
                    "split" => {
                        let x = z.bright * SPLIT * (2_f64 / 3.).sqrt();
                        balance -=
                            z.dark * z.dark + (1. - SPLIT * SPLIT * 4. / 3.) * z.bright * z.bright;
                        [x, x]
                    }
                    "invert" => [a, -b],
                    _ => [a, b],
                };
                balance -= y[0].powi(2) + y[1].powi(2);
                samples.push(y);
            }
            assert!(p.spent == [None; 2]);
            balance -= p.stored() + p.exported;
        }
        Self {
            samples,
            error: balance.abs(),
        }
    }
    fn drive(&self, k: usize, lag: usize, f: f64) -> [f64; 2] {
        // Only the fields sent to operating lamps enter the relay ledger.
        // The remaining free light is discarded upstream, including any
        // sample that would arrive after disconnection or the readout.
        [f * self.samples[k][0], f * self.samples[k - lag][1]]
    }
}
#[derive(Default)]
struct ReadingPair {
    incident: [f64; 2],
    a: [f64; 2],
    b: [f64; 2],
}
impl ReadingPair {
    fn add(&mut self, k: usize, x: f64, a: f64, b: f64) {
        let i = if (SPAN - 5 * WINDOW..SPAN - 4 * WINDOW).contains(&k) {
            0
        } else if k >= SPAN - WINDOW {
            1
        } else {
            return;
        };
        self.incident[i] += x * x;
        self.a[i] += a * a;
        self.b[i] += b * b;
    }
    fn scores(&self, two: bool) -> [f64; 2] {
        std::array::from_fn(|i| {
            if two {
                (self.a[i] - self.b[i]) / (self.a[i] + self.b[i])
            } else {
                self.a[i] / self.incident[i]
            }
        })
    }
}
fn class(x: [f64; 2], two: bool, limit: f64) -> i32 {
    let (lo, hi) = if two { (-limit, limit) } else { (0.2, 0.6) };
    if x.iter().all(|&v| v < lo) {
        -1
    } else if x.iter().all(|&v| v > hi) {
        1
    } else {
        0
    }
}
fn arms(gap: usize) -> Arms {
    let mut m = Arms::cold(specimen(), 0.).unwrap();
    let mut balance = 0.;
    for k in 0..EXPOSURE {
        let l = Light {
            left: if k == 0 { FIELD } else { 0. },
            right: if k == gap { FIELD } else { 0. },
        };
        let y = m.reflect(l).unwrap();
        balance += l.energy() - y.light.energy() - y.cooled;
    }
    assert!((balance - m.stock().total()).abs() < 1e-10);
    m
}
fn two(tape: &LightRecord, gap: usize, lag: usize) -> (ReadingPair, ReadingPair, f64) {
    let mut parent = arms(gap);
    let mut balance = parent.stock().total();
    let mut p = ReadingPair::default();
    let mut q = ReadingPair::default();
    for k in 0..SPAN {
        let x = tape.samples[k][0];
        let y = parent.reflect(Light { left: x, right: 0. }).unwrap();
        p.add(k, x, y.light.left, y.light.right);
        balance += x * x - y.light.energy() - y.cooled;
    }
    let mut rig =
        Cascade::connect(vec![parent, Arms::cold(specimen(), 0.).unwrap()], 0.25, 13).unwrap();
    for k in SPAN..2 * SPAN {
        let y = rig.step(&tape.drive(k, lag, 1.)).unwrap();
        balance += y.incident - y.light.energy() - y.escaped - y.cooled;
    }
    let (mut bodies, away) = rig.disconnect();
    let mut child = bodies.pop().unwrap();
    balance -= away + bodies[0].stock().total();
    for k in 0..SPAN {
        let x = tape.drive(k + 2 * SPAN, lag, 1.)[1];
        let y = child.reflect(Light { left: x, right: 0. }).unwrap();
        q.add(k, x, y.light.left, y.light.right);
        balance += x * x - y.light.energy() - y.cooled;
    }
    (p, q, (balance - child.stock().total()).abs())
}
fn one(tape: &LightRecord, gap: usize, lag: usize) -> (ReadingPair, ReadingPair, f64) {
    let mut parent = prepare(gap);
    let mut balance = parent.stock().total();
    let mut p = ReadingPair::default();
    let mut q = ReadingPair::default();
    for k in 0..SPAN {
        let x = tape.samples[k][0] * B;
        let y = reflect(&mut parent, x).unwrap();
        p.add(k, x, y.light.left, 0.);
        balance += x * x - y.light.energy() - y.cooled;
    }
    let mut child = prepare(0);
    let mut path = Guide::new(12, 0.25).unwrap();
    for k in SPAN..2 * SPAN {
        let [x, v] = tape.drive(k, lag, B);
        let y = reflect(&mut parent, x).unwrap();
        let j = path.couple(y.light.left, v).unwrap();
        let z = reflect(&mut child, j.input).unwrap();
        balance += x * x + v * v - y.cooled - z.cooled - j.rejected.powi(2) - z.light.energy();
    }
    balance -= path.energy() + parent.stock().total();
    for k in 0..SPAN {
        let x = tape.drive(k + 2 * SPAN, lag, B)[1];
        let y = reflect(&mut child, x).unwrap();
        q.add(k, x, y.light.left, 0.);
        balance += x * x - y.light.energy() - y.cooled;
    }
    (p, q, (balance - child.stock().total()).abs())
}
pub fn run(paths: bool) {
    println!("case,arms,extra,gap,parent_early,parent_late,child_early,child_late,parent_class,child_class,original_parent,original_child,incident,source_error,error");
    for name in ["old", "original", "apart", "matched", "invert", "split"] {
        if paths && name != "matched" {
            continue;
        }
        let tape = LightRecord::new(name);
        for lag in 0..if paths { 30 } else { 1 } {
            for n in [1, 2] {
                for gap in [1, 2] {
                    let (p, q, error) = if n == 1 {
                        one(&tape, gap, lag)
                    } else {
                        two(&tape, gap, lag)
                    };
                    assert!(error < 1e-8 && tape.error < 1e-8);
                    let a = p.scores(n == 2);
                    let b = q.scores(n == 2);
                    println!("{name},{n},{lag},{gap},{:.14e},{:.14e},{:.14e},{:.14e},{},{},{},{},{:.14e},{:.5e},{error:.5e}",
                        a[0],a[1],b[0],b[1],class(a,n==2,0.8),class(b,n==2,0.8),
                        class(a,n==2,0.5),class(b,n==2,0.5),q.incident[1],tape.error);
                }
            }
        }
    }
}
