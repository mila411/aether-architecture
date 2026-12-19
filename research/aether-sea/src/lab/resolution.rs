//! An optical disturbance, a family of rotating holes and no external
//! drive after initialization. The observer data contain no time column.
use aether_sea::{
    chronometer::turns,
    measure::Reading,
    prepare::{self, Profile, Seed},
    Law, Result, Sea,
};
use std::f64::consts::TAU;

const RATES: [f64; 4] = [0.65, 0.68, 0.72, 0.75];
const POINTS: usize = 32;

#[derive(Clone, Copy)]
struct Trial {
    label: &'static str,
    seed: u64,
    law: Law,
    n: usize,
    per: usize,
    shift: usize,
    source: bool,
}
fn standard() -> Trial {
    Trial {
        label: "standard",
        seed: 93,
        law: Law {
            optical_loss: 0.10,
            axial_loss: 0.13,
            ..Law::default()
        },
        n: 80,
        per: 8,
        shift: 0,
        source: false,
    }
}

fn basin(t: Trial) -> Result<Sea> {
    let profiles = RATES
        .iter()
        .map(|&rate| Profile::rest(t.law, rate))
        .collect::<Result<Vec<_>>>()?;
    let origin = Profile::rest(t.law, 0.69)?;
    let h = 40. / t.n as f64;
    let sea = prepare::plane([t.n, t.n], h, t.law, |x, y| {
        let index = usize::from(x > 0.) + 2 * usize::from(y > 0.);
        let dx = x - 10. * x.signum();
        let dy = y - 10. * y.signum();
        let mut a = Seed::default();
        if dx.hypot(dy) < 9.0 {
            a.add(&profiles[(index + t.shift) % 4], [dx, dy], [0., 0.], 0.);
        }
        if t.source && x.hypot(y) < 6.5 {
            a.add(&origin, [x, y], [0., 0.], 0.);
        }
        a
    })?;
    // A compact, zero-mean irregular impulse. The two histories differ
    // by a sign. Energy and the preparation of all receivers coincide.
    let mut state = t.seed;
    let mut noise = vec![0.; t.n * t.n];
    let mut support = Vec::new();
    for (i, v) in noise.iter_mut().enumerate() {
        let x = (i % t.n).abs_diff(t.n / 2) as f64 * h;
        let y = (i / t.n).abs_diff(t.n / 2) as f64 * h;
        if x.hypot(y) < 3.25 {
            *v = prepare::draw(&mut state);
            support.push(i);
        }
    }
    let mean = support.iter().map(|&i| noise[i]).sum::<f64>() / support.len() as f64;
    for &i in &support {
        noise[i] -= mean;
    }
    let rms = (noise.iter().map(|v| v * v).sum::<f64>() * h * h).sqrt();
    if rms <= 0. {
        return Err("missing optical preparation");
    }
    Sea::new(sea.shape(), h, t.law, |i, j| {
        let mut a = *sea.at(i, j).unwrap();
        if t.label != "blank" {
            a.p[if t.source { 2 } else { 3 }] = 0.5 * noise[j * t.n + i] / rms;
        }
        a
    })
}

type Dials = [Vec<Reading>; 4];

fn observe(w: &Sea, dials: &mut Dials) -> Result {
    let mut visited = [false; 4];
    for c in w.patches() {
        let [x, y] = c.centre;
        if x.hypot(y) < 6. {
            continue;
        }
        let j = usize::from(x > 0.) + 2 * usize::from(y > 0.);
        if visited[j] {
            return Err("multiple cores in detector quadrant");
        }
        visited[j] = true;
        dials[j].push(c.reading);
    }
    if !visited.into_iter().all(|v| v) {
        return Err("a detector dissolved");
    }
    Ok(())
}

fn traces(t: Trial, end: usize) -> Result<Dials> {
    let mut w = basin(t)?;
    let mut dials = Dials::default();
    observe(&w, &mut dials)?;
    for _ in 0..end * t.per {
        w.step(1. / t.per as f64)?;
        observe(&w, &mut dials)?;
    }
    Ok(dials)
}

// Resolve by a local rotating hand. Do not fill in missing turns.
fn regular(signal: &[Reading]) -> Result<Vec<[f64; 2]>> {
    let phases = turns(signal)?;
    let mut out = Vec::new();
    for i in 1..phases.len() {
        loop {
            let next = phases[0] + (out.len() + 1) as f64 / POINTS as f64;
            if next > phases[i] {
                break;
            }
            let f = (next - phases[i - 1]) / (phases[i] - phases[i - 1]);
            let a = signal[i - 1];
            let b = signal[i];
            out.push([
                (1. - f) * a.light + f * b.light,
                (1. - f) * a.tilt + f * b.tilt,
            ]);
        }
    }
    Ok(out)
}

#[derive(Default)]
struct Spectrum {
    rms: f64,
    modes: f64,
    peak: f64,
    share: f64,
}

fn spectral(values: &[f64]) -> Spectrum {
    let n = values.len();
    let avg = values.iter().sum::<f64>() / n as f64;
    let rms = (values.iter().map(|v| (v - avg).powi(2)).sum::<f64>() / n as f64).sqrt();
    if rms == 0. {
        return Spectrum::default();
    }
    let window = values
        .iter()
        .enumerate()
        .map(|(j, v)| {
            let p = TAU * j as f64 / n as f64;
            (p, (v - avg) * (1. - p.cos()) / 2.)
        })
        .collect::<Vec<_>>();
    let power = (1..=n / 2)
        .map(|i| {
            let (mut a, mut b) = (0., 0.);
            for &(p, v) in &window {
                let (s, c) = (p * i as f64).sin_cos();
                a += v * s;
                b += v * c;
            }
            a * a + b * b
        })
        .collect::<Vec<_>>();
    let sum = power.iter().sum::<f64>();
    let squares = power.iter().map(|v| v * v).sum::<f64>();
    let i = power
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .unwrap()
        .0;
    let share = power[i.saturating_sub(1)..(i + 2).min(power.len())]
        .iter()
        .sum::<f64>()
        / sum;
    Spectrum {
        rms,
        modes: sum * sum / squares,
        peak: (i + 1) as f64 * POINTS as f64 / n as f64,
        share,
    }
}

fn measure(t: Trial) -> Result {
    let records = traces(t, 84)?;
    for (j, trace) in records.iter().enumerate() {
        let local = regular(trace)?;
        let data = local
            .get(POINTS..8 * POINTS)
            .ok_or("short detector trace")?;
        let [a, b] = [0, 1].map(|d| spectral(&data.iter().map(|r| r[d]).collect::<Vec<_>>()));
        println!(
            "{},{},{},{},{:.2},{},{},{},{:.8e},{:.8e},{:.8e},{:.8e},{:.8e},{:.8e},{:.8e},{:.8e}",
            t.label,
            t.seed,
            t.n,
            j,
            RATES[(j + t.shift) % 4],
            t.law.axial_loss,
            t.law.optical_loss,
            t.per,
            a.rms,
            a.modes,
            a.peak,
            a.share,
            b.rms,
            b.modes,
            b.peak,
            b.share
        );
    }
    Ok(())
}

pub fn white() -> Result {
    println!("case,seed,n,ear,omega,axial_loss,optical_loss,ticks,light_rms,light_modes,light_peak,light_share,tilt_rms,tilt_modes,tilt_peak,tilt_share");
    let t = standard();
    for trial in [
        t,
        Trial { seed: 831, ..t },
        Trial { seed: 642, ..t },
        Trial {
            label: "shifted",
            shift: 2,
            ..t
        },
        Trial {
            label: "slow_release",
            law: Law {
                axial_loss: 0.03,
                ..t.law
            },
            ..t
        },
        Trial {
            label: "fast_release",
            law: Law {
                axial_loss: 1.2,
                ..t.law
            },
            ..t
        },
        Trial {
            label: "uncoupled",
            law: Law {
                coupling: 0.,
                ..t.law
            },
            ..t
        },
        Trial {
            label: "blank",
            ..t
        },
        Trial {
            label: "tilted_source",
            source: true,
            ..t
        },
        Trial {
            label: "time",
            per: 16,
            ..t
        },
    ] {
        measure(trial)?;
    }
    Ok(())
}

const MEMORY_HEADER:&str="ear,turn,peak_tilt,peak_wave,tilt_diff_rms,intensity_diff,hand_diff,coarse,medium,fine,ticks,sparse_peak,raw_peak,light_intensity_diff";

/// The phase histories are distinguishable exactly while at least
/// one local sample resolves a different side of a symmetric dead band.
/// A later return revokes a premature declaration of extinction.
pub fn memory() -> Result {
    println!("{MEMORY_HEADER}");
    for per in [8, 16] {
        history(Trial { per, ..standard() })?;
    }
    Ok(())
}

fn twins(t: Trial) -> Result<[Sea; 2]> {
    let plus = basin(t)?;
    let minus = Sea::new(plus.shape(), plus.spacing(), plus.law(), |i, j| {
        let mut c = *plus.at(i, j).unwrap();
        c.p[3] = -c.p[3];
        c
    })?;
    Ok([plus, minus])
}

fn history(t: Trial) -> Result {
    let [mut plus, mut minus] = twins(t)?;
    let mut a = Dials::default();
    let mut b = Dials::default();
    // Discard all preparation and lab instruments after the first 24
    // units. Existing cores remain; only the analysis starts here.
    for w in [&mut plus, &mut minus] {
        w.advance(24 * t.per, 1. / t.per as f64)?;
        *w = Sea::thaw(w.shape(), w.spacing(), w.law(), &w.freeze())?;
    }
    for i in 0..=240 * t.per {
        if i > 0 {
            plus.step(1. / t.per as f64)?;
            minus.step(1. / t.per as f64)?;
        }
        observe(&plus, &mut a)?;
        observe(&minus, &mut b)?;
    }

    compare_histories(&a, &b, Some(t.per), true, |_, _| String::new())
}

fn compare_histories(
    a: &Dials,
    b: &Dials,
    ticks: Option<usize>,
    shared: bool,
    extra: impl Fn(usize, bool) -> String,
) -> Result {
    let cadence = ticks.map(|k| k.to_string()).unwrap_or_default();
    for q in 0..4 {
        let u = regular(&a[q])?;
        let v = regular(&b[q])?;
        let clock_a = turns(&a[q])?;
        let clock_b = turns(&b[q])?;
        if (shared && clock_a.len() != clock_b.len()) || clock_a.is_empty() || clock_b.is_empty() {
            return Err("unpaired schedules");
        }
        let hand = if shared {
            let error = clock_a
                .iter()
                .zip(clock_b)
                .map(|(a, b)| (a - b).abs())
                .fold(0., f64::max);
            format!("{error:.10e}")
        } else {
            String::new()
        };
        let pairs = u.chunks_exact(POINTS).zip(v.chunks_exact(POINTS));
        for (turn, (tr, b)) in pairs.enumerate() {
            let sparse = tr
                .iter()
                .skip(3)
                .step_by(4)
                .map(|v| v[1].abs())
                .fold(0., f64::max);
            let first = clock_a[0] + turn as f64;
            let raw = clock_a
                .iter()
                .zip(&a[q])
                .filter(|(t, _)| **t > first && **t <= first + 1.)
                .map(|(_, r)| r.tilt.abs())
                .fold(0., f64::max);
            let mut peak = [0f64; 2];
            let mut square = 0.;
            let mut intensity = 0f64;
            let mut light_intensity = 0f64;
            let mut seen = [false; 3];
            let mut opposed = false;
            for (x, y) in tr.iter().zip(b) {
                for d in [0, 1] {
                    peak[d] = peak[d].max(x[d].abs());
                }
                square += (x[1] - y[1]).powi(2);
                opposed |=
                    x[1].abs() >= 1e-6 && y[1].abs() >= 1e-6 && x[1].signum() != y[1].signum();
                light_intensity = light_intensity.max((x[0].powi(2) - y[0].powi(2)).abs());
                intensity = intensity.max((x[1].powi(2) - y[1].powi(2)).abs());
                for (j, level) in [1e-4, 1e-5, 1e-6].into_iter().enumerate() {
                    let symbol = |z: f64| if z.abs() < level { 0. } else { z.signum() };
                    seen[j] |= symbol(x[1]) != symbol(y[1]);
                }
            }
            let [coarse, medium, fine] = seen.map(u8::from);
            let suffix = extra(q, opposed);
            println!("{q},{},{:.10e},{:.10e},{:.10e},{intensity:.10e},{hand},{coarse},{medium},{fine},{cadence},{sparse:.10e},{raw:.10e},{light_intensity:.10e}{suffix}",turn+1,peak[1],peak[0],(square/POINTS as f64).sqrt());
        }
    }
    Ok(())
}

/// A laboratory comparison at the same integration horizon. Never use
/// an equality of local records as a substitute for state equality.
pub fn remains() -> Result {
    println!("case,skew,coupling,t,identical,rms_n,rms_p,energy_diff,wave_diff,max_hand,max_tilt,max_tilt_square,max_light_square,ticks");
    for (name, skew, coupling, per) in [
        ("mirror", 0., 0.4, 8),
        ("bright", 0.035, 0.4, 8),
        ("reverse", -0.035, 0.4, 8),
        ("isolated", 0., 0., 8),
        ("bright_isolated", 0.035, 0., 8),
        ("bright_time", 0.035, 0.4, 16),
    ] {
        let t = Trial { per, ..standard() };
        let [mut a, mut b] = twins(Trial {
            law: Law {
                skew,
                coupling,
                ..t.law
            },
            ..t
        })?;
        let mut prev = 0;
        for end in [0, 12, 24, 40, 64, 96, 144, 184, 224, 264] {
            for w in [&mut a, &mut b] {
                w.advance((end - prev) * t.per, 1. / t.per as f64)?;
                if end == 24 {
                    *w = Sea::thaw(w.shape(), w.spacing(), w.law(), &w.freeze())?;
                }
            }
            prev = end;
            let mut n = 0.;
            let mut p = 0.;
            for (u, v) in a.samples().iter().zip(b.samples()) {
                for j in 0..5 {
                    n += (u.n[j] - v.n[j]).powi(2);
                    p += (u.p[j] - v.p[j]).powi(2);
                }
            }
            let count = a.samples().len() as f64;
            let (nx, px) = ((n / count).sqrt(), (p / count).sqrt());
            let mut x = Dials::default();
            let mut y = Dials::default();
            observe(&a, &mut x)?;
            observe(&b, &mut y)?;
            let mut diff = [0f64; 4];
            for (u, v) in x.iter().zip(y) {
                let (u, v) = (u[0], v[0]);
                let [a, b] = u.clock;
                let [c, d] = v.clock;
                let hand = (a * d - b * c).atan2(a * c + b * d) / TAU;
                let delta = [
                    hand,
                    u.tilt - v.tilt,
                    u.tilt.powi(2) - v.tilt.powi(2),
                    u.light.powi(2) - v.light.powi(2),
                ];
                for (m, z) in diff.iter_mut().zip(delta) {
                    *m = m.max(z.abs());
                }
            }
            let [hand, tilt, square, wave] = diff;
            let (u, v) = (a.budget(), b.budget());
            println!("{name},{skew},{coupling},{end},{},{nx:.10e},{px:.10e},{:.10e},{:.10e},{hand:.10e},{tilt:.10e},{square:.10e},{wave:.10e},{per}",a.freeze()==b.freeze(),(u.energy-v.energy).abs(),(u.wave-v.wave).abs());
        }
    }
    Ok(())
}

/// Test the same symmetry without the simultaneous reference trajectory.
/// Reset both process lifetimes after 24. The two independent records
/// begin at their own first subsequent bulk interaction.
#[cfg(unix)]
pub fn wake() -> std::result::Result<(), Box<dyn std::error::Error>> {
    use aether_sea::tide::{self, Aperture, Plan};
    let exe = std::env::current_exe()?;
    println!("{MEMORY_HEADER},max_step,seed,samples,other_seed,other_samples,case,opposed");
    let [a, b] = twins(standard())?;
    for (step, seed) in [(0.16, 211), (0.10, 211)] {
        let run = |w: &Sea, seed: u64| -> std::result::Result<Dials, Box<dyn std::error::Error>> {
            let plan = Plan {
                seed,
                ..Plan::new(2, 24., step)
            };
            let bytes = tide::distributed(w, plan, &exe)?.sea.freeze();
            let state = Sea::thaw(w.shape(), w.spacing(), w.law(), &bytes)?;
            let output = tide::distributed(
                &state,
                Plan {
                    span: 240.,
                    aperture: Aperture::Pair,
                    ..plan
                },
                &exe,
            )?;
            let mut dials = Dials::default();
            for (i, log) in output.logs.into_iter().enumerate() {
                if log.lost || log.readings.len() != 2 * log.bulk {
                    return Err("incomplete paired local apertures".into());
                }
                for pair in log.readings.chunks_exact(2) {
                    dials[2 * i].push(pair[0]);
                    dials[2 * i + 1].push(pair[1]);
                }
            }
            Ok(dials)
        };
        let u = run(&a, seed)?;
        // Same schedules isolate phase reversal. Repeating the same
        // input on another schedule measures false positives due to
        // a change of quadrature and of local recording origin.
        for (case, world, other) in [
            ("paired", &b, seed),
            ("repeat", &a, 830),
            ("separate", &b, 830),
        ] {
            let v = run(world, other)?;
            compare_histories(&u, &v, None, seed == other, |j, opposed| {
                format!(
                    ",{step},{seed},{},{other},{},{case},{}",
                    u[j].len(),
                    v[j].len(),
                    u8::from(opposed)
                )
            })?;
        }
    }
    Ok(())
}
