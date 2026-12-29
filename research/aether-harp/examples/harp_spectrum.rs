#![forbid(unsafe_code)]
//! Project Harp's two drive windows without stepping a second oscillator.
//! Predict once from the disconnected road and reconstruct from actual drives.

use aether_harp::{lab::Lab, Instrument, Setup, Spring, Sum};
use std::{env, f64::consts::TAU, fmt::Write, fs, ops, path::Path};

const Y: f64 = 0.125;
const METRICS: [&str; 17] = [
    "one",
    "two",
    "work",
    "ratio",
    "eta",
    "corr",
    "size",
    "shape",
    "phase",
    "momentum",
    "spring",
    "odd",
    "even_left",
    "odd_left",
    "defect",
    "cross",
    "closure",
];

fn header() -> String {
    let mut out = String::from(concat!(
        "n,mode,m,period,gear,omega,theta,phi,at16,at24,first_work,second_work,ratio,",
        "motion_error,work_error,unresolved,change,prior2,local2,feedback_cross,split_error",
    ));
    for prefix in ["bare", "drive"] {
        for metric in METRICS {
            write!(out, ",{prefix}_{metric}").unwrap();
        }
    }
    out.push('\n');
    out
}

#[derive(Clone, Copy, Default)]
struct Z(f64, f64);

impl ops::Add for Z {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }
}
impl ops::Sub for Z {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0, self.1 - other.1)
    }
}
impl ops::Mul<f64> for Z {
    type Output = Self;
    fn mul(self, scale: f64) -> Self {
        Self(self.0 * scale, self.1 * scale)
    }
}

impl Z {
    fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
    fn sq(self) -> f64 {
        self.dot(self)
    }
    fn peak(self) -> f64 {
        self.0.abs().max(self.1.abs())
    }
    fn unit(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self(c, s)
    }
    fn turn(self, phase: Self) -> Self {
        Self(
            self.0 * phase.0 - self.1 * phase.1,
            self.0 * phase.1 + self.1 * phase.0,
        )
    }
}

// Each site has an amplitude X at cut 16 and a fresh contribution Q at cut 24.
type Strip = Vec<[Z; 2]>;

fn total(strip: &Strip, term: impl Fn(Z, Z) -> f64) -> f64 {
    strip
        .iter()
        .map(|&[x, q]| term(x, q))
        .collect::<Sum>()
        .get()
}

fn metrics(strip: &Strip, phi: f64) -> [f64; METRICS.len()] {
    let rotation = Z::unit(phi);
    let xx = total(strip, |x, _| x.sq());
    let qq = total(strip, |_, q| q.sq());
    assert!(
        xx > 0. && qq > 0.,
        "both windows must have a drive projection"
    );
    let eta = (qq / xx).sqrt();
    let corr = total(strip, |x, q| x.turn(rotation).dot(q)) / (xx * qq).sqrt();
    let ratio = total(strip, |x, q| (x.turn(rotation) + q).sq()) / xx;
    let size = (1. - eta).powi(2);
    let shape = total(strip, |x, q| (eta * x.sq().sqrt() - q.sq().sqrt()).powi(2)) / (eta * xx);
    // The nonnegative angular remainder stays well conditioned near cancellation.
    let phase = total(strip, |x, q| {
        let a = x.sq().sqrt();
        let b = q.sq().sqrt();
        if a * b == 0. {
            0.
        } else {
            (x.turn(rotation) * b + q * a).sq() / (a * b)
        }
    }) / xx;
    let momentum = total(strip, |x, q| (x.turn(rotation) + q).0.powi(2)) / xx;
    let spring = total(strip, |x, q| (x.turn(rotation) + q).1.powi(2)) / xx;

    let mut even = Sum::default();
    let mut odd = Sum::default();
    let mut defect = Sum::default();
    let mut cross = Sum::default();
    for (&[x, q], &[rx, _]) in strip.iter().zip(strip.iter().rev()) {
        even.add((x + rx).sq() * 0.25);
        odd.add((x - rx).sq() * 0.25);
        let e = q - rx;
        defect.add(e.sq());
        cross.add(2. * (x.turn(rotation) + rx).dot(e));
    }
    let even_left = 4. * (phi * 0.5).cos().powi(2) * even.get() / xx;
    let odd_left = 4. * (phi * 0.5).sin().powi(2) * odd.get() / xx;
    let defect = defect.get() / xx;
    let cross = cross.get() / xx;
    let closure = [
        1. + eta * eta + 2. * eta * corr,
        size + shape + phase,
        momentum + spring,
        even_left + odd_left + defect + cross,
    ]
    .into_iter()
    .map(|r| (ratio - r).abs())
    .fold(0_f64, f64::max);
    assert!(closure < 1e-11);
    let one = xx / strip.len() as f64; // h/(2 mu) = 1/(2 n)
    let two = one * ratio;
    [
        one,
        two,
        two - one,
        ratio,
        eta,
        corr,
        size,
        shape,
        phase,
        momentum,
        spring,
        odd.get() / xx,
        even_left,
        odd_left,
        defect,
        cross,
        closure,
    ]
}

fn clipped(u: f64) -> f64 {
    u.signum() * (u.abs() - Y).max(0.)
}

// A separate trial per mesh. Its actual drive is zero. Project the incident
// speed above threshold to obtain the coefficient of the first power of gear.
fn disconnected(n: usize) -> Vec<Vec<f64>> {
    let mut lab = Lab::new(Setup {
        n,
        load: Instrument {
            gear: 0.,
            ..Instrument::default()
        },
        ..Setup::default()
    });
    let h = 1. / n as f64;
    let mut trace = Vec::with_capacity(24 * n);
    for _ in 0..24 * n {
        trace.push(
            (0..2 * n)
                .map(|i| h * clipped(lab.world().local_speed(i)))
                .collect(),
        );
        lab.step();
    }
    assert_eq!(lab.audit().receiver, 0.);
    trace
}

struct Prediction {
    omega: f64,
    theta: f64,
    phi: f64,
    weights: Vec<Z>,
    bare: Strip,
}

impl Prediction {
    fn new(n: usize, omega: f64, trace: &[Vec<f64>]) -> Self {
        let h = 1. / n as f64;
        let theta = 2. * (h * omega * 0.5).atan();
        let phi = (8 * n) as f64 * theta;
        let mut bare = vec![[Z::default(); 2]; 2 * n];
        let mut weights = Vec::with_capacity(24 * n);
        for (t, row) in trace.iter().enumerate() {
            let window = usize::from(t >= 16 * n);
            let end = [16 * n, 24 * n][window];
            let weight = Z::unit(((end - t) as f64 - 0.5) * theta) * (0.5 * theta).cos();
            weights.push(weight);
            for (pair, &f) in bare.iter_mut().zip(row) {
                pair[window] = pair[window] + weight * f;
            }
        }
        Self {
            omega,
            theta,
            phi,
            weights,
            bare,
        }
    }
}

// Separate changes already present in the incoming speeds from the recoil
// paid during this very step. Keep the signed cross term in the squared norm.
fn difference(bare: &Strip, drive: &Strip, gear: f64, prior: &Strip, local: &Strip) -> [f64; 5] {
    let scale = total(bare, |x, q| x.sq() + q.sq());
    let mut change = Sum::default();
    let mut cross = Sum::default();
    let mut err: f64 = 0.;
    for i in 0..bare.len() {
        for w in 0..2 {
            let delta = drive[i][w] * (1. / gear) - bare[i][w];
            let a = prior[i][w];
            let b = local[i][w];
            change.add(delta.sq());
            cross.add(2. * a.dot(b));
            err = err.max((delta - a - b).peak());
        }
    }
    let change = (change.get() / scale).sqrt();
    let prior2 = total(prior, |x, q| x.sq() + q.sq()) / scale;
    let local2 = total(local, |x, q| x.sq() + q.sq()) / scale;
    let cross = cross.get() / scale;
    assert!((change * change - prior2 - local2 - cross).abs() < 1e-11 && err < 1e-12);
    [change, prior2, local2, cross, err]
}

fn trial(rows: &mut String, mode: &str, trace: &[Vec<f64>], pred: &Prediction, gear: f64) {
    let n = pred.bare.len() / 2;
    let h = 1. / n as f64;
    let omega = pred.omega;
    let spring = if omega == 0. {
        Spring::Free
    } else {
        Spring::Harmonic { omega }
    };
    let load = Instrument {
        mu: 1.,
        gear,
        yield_speed: Y,
        spring,
    };
    let mut lab = Lab::new(Setup {
        n,
        load,
        ..Setup::default()
    });
    let mut speeds = vec![0.; 2 * n];
    let mut drive = vec![[Z::default(); 2]; 2 * n];
    let mut prior = drive.clone();
    let mut local = drive.clone();
    let mut work = [Sum::default(); 2];
    let mut stored = [0.; 2];
    let mut motion_error = 0_f64;
    let rotation = Z::unit(pred.phi);
    for (t, row) in trace.iter().enumerate() {
        let w = usize::from(t >= 16 * n);
        let weight = pred.weights[t];
        for (i, u) in speeds.iter_mut().enumerate() {
            *u = lab.world().local_speed(i);
        }
        let reading = lab.step();
        for (i, e) in reading.cells.iter().enumerate() {
            let u = speeds[i];
            work[w].add(h * e.work);
            if e.drive == 0. && row[i] == 0. && u.abs() <= Y {
                continue;
            }
            let alpha = if u.abs() > Y { 1. - Y / u.abs() } else { 0. };
            let before = h * clipped(u) - row[i];
            let now = -h * alpha * e.j;
            assert!((e.drive / gear - row[i] - before - now).abs() < 1e-13);
            drive[i][w] = drive[i][w] + weight * e.drive;
            prior[i][w] = prior[i][w] + weight * before;
            local[i][w] = local[i][w] + weight * now;
        }
        if lab.tick == [16 * n, 24 * n][w] {
            stored[w] = lab.audit().receiver;
            for (&[x, q], pair) in drive.iter().zip(lab.world().pairs()) {
                let z = if w == 0 { x } else { x.turn(rotation) + q };
                motion_error = motion_error.max((z - Z(pair.p, omega * pair.q)).peak());
            }
        }
    }
    let [first, second] = work.map(|s| s.get());
    let ratio = stored[1] / stored[0];
    let measured = metrics(&drive, pred.phi);
    let forecast = metrics(&pred.bare, pred.phi);
    let work_error = (stored[0] - first)
        .abs()
        .max((stored[1] - stored[0] - second).abs())
        .max((stored[0] - measured[0]).abs())
        .max((stored[1] - measured[1]).abs());
    assert!(motion_error < 1e-11 && work_error < 1e-9 * stored[0]);
    assert!((ratio - measured[3]).abs() < 1e-9);
    let delta = difference(&pred.bare, &drive, gear, &prior, &local);
    write!(rows, "{n},{mode}").unwrap();
    for value in [
        gear,
        omega,
        pred.theta,
        pred.phi,
        stored[0],
        stored[1],
        first,
        second,
        ratio,
        motion_error,
        work_error,
        lab.unresolved.get(),
    ]
    .into_iter()
    .chain(delta)
    .chain(forecast)
    .chain(measured)
    {
        assert!(value.is_finite());
        write!(rows, ",{value:.16e}").unwrap();
    }
    rows.push('\n');
}

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (dir, sample) = match args.as_slice() {
        [dir] => (dir, false),
        [dir, flag] if flag == "--sample" => (dir, true),
        _ => panic!("usage: harp_spectrum NEW_DIRECTORY [--sample]"),
    };
    let path = Path::new(dir);
    assert!(!path.exists(), "choose a fresh output directory");
    let mut spectrum = header();
    let mut weak = header();
    for n in [16, 24, 32, 48, 64, 96, 128, 192, 256] {
        if sample && n != 64 {
            continue;
        }
        let trace = disconnected(n);
        let tuned = |phi: f64| 2. * n as f64 * (phi / (16 * n) as f64).tan();
        if n == 64 {
            for m in 0..=512 {
                if sample && ![0, 128, 256].contains(&m) {
                    continue;
                }
                let omega = tuned(TAU * m as f64 / 256.);
                let pred = Prediction::new(n, omega, &trace);
                trial(&mut spectrum, &format!("scan,{m},"), &trace, &pred, 1.);
            }
        }
        for period in [8., 16.] {
            if sample && period != 16. {
                continue;
            }
            let fixed = TAU / period;
            for (name, omega) in [("physical", fixed), ("tuned", tuned(8. * fixed))] {
                let pred = Prediction::new(n, omega, &trace);
                for gear in [4., 1., 0.125, 0.03125] {
                    if sample
                        && ((name == "tuned" && gear >= 1.) || (name == "physical" && gear != 1.))
                    {
                        continue;
                    }
                    trial(&mut weak, &format!("{name},,{period}"), &trace, &pred, gear);
                }
            }
        }
    }
    fs::create_dir(path).unwrap();
    for (name, table, count) in [("spectrum.csv", spectrum, 513), ("weak.csv", weak, 144)] {
        assert_eq!(table.lines().count(), 1 + if sample { 3 } else { count });
        assert!(table.len() < 1_400_000);
        let width = header().split(',').count();
        assert!(table.lines().all(|row| row.split(',').count() == width));
        fs::write(path.join(name), table).unwrap();
    }
}
