//! Identify a collective motion from a recorded velocity trace and try
//! exciting that motion alone in a fresh chain. The solver has no transform.
use aether_undertone::{Chain, Light, Material, Order};
use std::f64::consts::TAU;

const STEPS: usize = 512;

fn trace(law: Material, heat: f64) -> Vec<Vec<f64>> {
    let n = law.sites;
    let mut v = vec![0.; n];
    v[0] = 1.;
    let mut chain = Chain::prepare(law, &v, &vec![0.; n - 1], &vec![heat; n]).unwrap();
    (0..STEPS)
        .map(|_| {
            let row = chain.velocity().to_vec();
            chain.step(Light::DARK).unwrap();
            row
        })
        .collect()
}

// A Hann window after subtracting the time average. Use the component
// aligned with the first site to prepare an independent velocity field.
fn project(rows: &[Vec<f64>], bin: usize, site: usize) -> (f64, f64) {
    let n = rows.len() as f64;
    let mean = rows.iter().map(|r| r[site]).sum::<f64>() / n;
    let (mut re, mut im) = (0., 0.);
    for (k, row) in rows.iter().enumerate() {
        let h = 1. - (TAU * k as f64 / (n - 1.)).cos();
        let u = h * (row[site] - mean);
        let (s, c) = (TAU * bin as f64 * k as f64 / n).sin_cos();
        re += c * u;
        im -= s * u;
    }
    (2. * re / n, 2. * im / n)
}
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn replay(law: Material, heat: f64, v: &[f64]) -> (f64, f64) {
    let n = v.len();
    let mut m = Chain::prepare(law, v, &vec![0.; n - 1], &vec![heat; n]).unwrap();
    m.step(Light::DARK).unwrap();
    let phase = dot(m.velocity(), v).clamp(-1., 1.).acos();
    let mut worst = 0_f64;
    for k in 1..=128 {
        let expected = (k as f64 * phase).cos();
        let distance = m
            .velocity()
            .iter()
            .zip(v)
            .map(|(x, a)| (x - a * expected).powi(2))
            .sum::<f64>()
            .sqrt();
        worst = worst.max(distance);
        m.step(Light::DARK).unwrap();
    }
    (phase / TAU, worst)
}

fn peaks(rows: &[Vec<f64>]) -> Vec<usize> {
    let sp: Vec<_> = (0..=STEPS / 2)
        .map(|k| {
            let (x, y) = project(rows, k, 0);
            x.hypot(y)
        })
        .collect();
    (2..STEPS / 2)
        .filter(|&k| sp[k] > sp[k - 1] && sp[k] > sp[k + 1] && sp[k] > 0.002)
        .collect()
}

fn shape(rows: &[Vec<f64>], bin: usize) -> Vec<f64> {
    let n = rows[0].len();
    let (x, y) = project(rows, bin, 0);
    let mut shape: Vec<_> = (0..n)
        .map(|j| {
            let (a, b) = project(rows, bin, j);
            a * x + b * y
        })
        .collect();
    let norm = dot(&shape, &shape).sqrt();
    for v in &mut shape {
        *v /= norm;
    }
    shape
}

pub fn run(kind: &str) {
    match kind{
        "modes"=>println!("case,sites,link,heat,cut,peaks,bin,measured,estimate,replay_error,second_error,far_first,far_max"),
        "profiles"=>println!("case,sites,site,basis"),
        "traces"=>println!("case,sites,contact,near,mid,far"),
        _=>unreachable!()
    }
    for (name, n, t, heat, cut) in [
        ("small", 6, 0.75, 0., None),
        ("base", 12, 0.75, 0., None),
        ("double", 24, 0.75, 0., None),
        ("long", 48, 0.75, 0., None),
        ("weak", 12, 0.5, 0., None),
        ("hot", 12, 0.75, 0.05, None),
        ("cut", 12, 0.75, 0., Some(6)),
        ("disconnected", 12, 0., 0., None),
        ("reverse", 12, 0.75, 0., None),
    ] {
        let law = Material {
            sites: n,
            link: t,
            loss: 0.,
            cooling: 0.,
            left: 0.,
            right: 0.,
            cut,
            order: if name == "reverse" {
                Order::RightFirst
            } else {
                Order::LeftFirst
            },
            ..Material::default()
        };
        let rows = trace(law, heat);
        if kind == "traces" {
            for (k, r) in rows.iter().enumerate() {
                println!(
                    "{name},{n},{k},{:.14e},{:.14e},{:.14e}",
                    r[0],
                    r[n / 2],
                    r[n - 1]
                );
            }
            continue;
        }
        let far = rows.iter().map(|r| r[n - 1].abs()).fold(0_f64, f64::max);
        let first = rows
            .iter()
            .position(|r| r[n - 1].abs() > 1e-11)
            .map(|i| i.to_string())
            .unwrap_or_default();
        let cut = cut.map(|n| n.to_string()).unwrap_or_default();
        let peaks = peaks(&rows);
        let Some(&bin) = peaks.first() else {
            if kind == "modes" {
                println!("{name},{n},{t},{heat},{cut},0,,,,,,{first},{far:.14e}");
            }
            continue;
        };
        let shape = shape(&rows, bin);
        if kind == "profiles" {
            for (j, v) in shape.iter().enumerate() {
                println!("{name},{n},{j},{v:.14e}");
            }
        } else {
            let (est, err) = replay(law, heat, &shape);
            let (_, control) = replay(law, heat, &rows[0]);
            println!("{name},{n},{t},{heat},{cut},{},{bin},{:.14e},{est:.14e},{err:.14e},{control:.14e},{first},{far:.14e}",peaks.len(),bin as f64/STEPS as f64);
        }
    }
}

// Freeze the measured heat, excite a different cold motion and observe
// the projection onto that motion. These are external interventions.
fn probe(law: Material, h: &[f64], v: &[f64]) -> Vec<f64> {
    let mut m = Chain::prepare(law, v, &[0.; 11], h).unwrap();
    (0..128)
        .map(|_| {
            m.step(Light::DARK).unwrap();
            dot(m.velocity(), v)
        })
        .collect()
}

pub fn cross() {
    println!("diffusion,softening,pump_bin,probe_bin,overlap,heat,removed,spread,cold_step,warm_step,max_departure");
    let closed = Material {
        sites: 12,
        left: 0.,
        cooling: 0.,
        loss: 0.,
        diffusion: 0.,
        ..Default::default()
    };
    let rows = trace(closed, 0.);
    let bins = peaks(&rows);
    let basis = bins[..2]
        .iter()
        .map(|&k| shape(&rows, k))
        .collect::<Vec<_>>();
    for diffusion in [0., 0.125] {
        for softening in [12., 0.] {
            let loss = Material {
                diffusion,
                softening,
                loss: 0.08,
                ..closed
            };
            let frozen = Material {
                softening,
                ..closed
            };
            for (i, pump) in basis.iter().enumerate() {
                let v: Vec<_> = pump.iter().map(|x| 0.6_f64.sqrt() * x).collect();
                let mut m = Chain::prepare(loss, &v, &[0.; 11], &[0.; 12]).unwrap();
                for _ in 0..128 {
                    m.step(Light::DARK).unwrap();
                }
                let stock = m.stock();
                let spread = m.heat().iter().copied().fold(0., f64::max)
                    - m.heat().iter().copied().fold(f64::INFINITY, f64::min);
                for (j, v) in basis.iter().enumerate() {
                    let cold = probe(frozen, &[0.; 12], v);
                    let warm = probe(frozen, m.heat(), v);
                    let departure = cold
                        .iter()
                        .zip(&warm)
                        .map(|(a, b)| (a - b).abs())
                        .fold(0., f64::max);
                    println!("{diffusion},{softening},{},{},{:.14e},{:.14e},{:.14e},{spread:.14e},{:.14e},{:.14e},{departure:.14e}",
                        bins[i],bins[j],dot(v,pump),stock.heat,stock.motion,cold[0],warm[0]);
                }
            }
        }
    }
}
