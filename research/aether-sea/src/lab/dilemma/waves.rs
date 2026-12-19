use super::{law, material, num, Check, COLUMNS, FLOW, LINEAR};
use aether_sea::{Sea, Shear, Turn};
use std::f64::consts::{PI, TAU};

// Uniform in Y. The solver still advances all four bonds.
fn strip(nx: usize, h: f64, s: Shear, v: impl Fn(f64) -> f64) -> Check<Sea> {
    Ok(Sea::new([nx, 3], h, law(s), |i, _| {
        let x = (i as f64 - (nx / 2) as f64) * h;
        let mut c = Turn::default();
        c.p[3] = v(x);
        c
    })?)
}

// Linear velocity of the stress-free Fourier mode. No such solution,
// eigenvalue or clock enters Sea::step.
fn linear(t: f64, decay: f64, delta: f64) -> f64 {
    let q = delta.abs().sqrt();
    if q < 1e-10 {
        (1. + decay * t) * (-decay * t).exp()
    } else if delta > 0. {
        let (s, c) = (q * t).sin_cos();
        (-decay * t).exp() * (c + decay * s / q)
    } else {
        ((q + decay) * ((q - decay) * t).exp() + (q - decay) * (-(q + decay) * t).exp()) / (2. * q)
    }
}

fn mode(s: Shear, nx: usize, m: usize, ticks: usize) -> Check {
    let h = 32. / nx as f64;
    let dt = 1. / ticks as f64;
    let k = TAU * m as f64 / 32.;
    let discrete_k = (k * h * 0.5).sin() * 2. / h;
    let gamma = 0.5 / s.tau;
    let delta = (discrete_k * s.speed()).powi(2) - gamma * gamma;
    let expected = (delta > 0.).then(|| delta.sqrt());
    let mut w = strip(nx, h, s, |x| 1e-9 * (k * x).cos())?;
    let initial = w.budget().energy;
    let profile = w.samples()[..nx].iter().map(|c| c.p[3]).collect::<Vec<_>>();
    let scale = profile.iter().map(|x| x * x).sum::<f64>();
    let mut previous = 1.;
    let mut zeros = Vec::new();
    let mut error = 0f64;
    let mut released = 0.;
    for i in 1..=12 * ticks {
        released += w.step(dt)?;
        let v = w
            .samples()
            .iter()
            .zip(&profile)
            .map(|(p, a)| p.p[3] * a)
            .sum::<f64>()
            / scale;
        let t = i as f64 * dt;
        error = error.max((v - linear(t, gamma, delta)).abs());
        if (v < 0.) != (previous < 0.) && zeros.len() < 2 {
            zeros.push(t - dt * v / (v - previous));
        }
        previous = v;
    }
    let observed = (zeros.len() == 2).then(|| PI / (zeros[1] - zeros[0]));
    let residual = (w.budget().energy + released - initial) / initial;
    println!(
        "{},{nx},{ticks},{m},{discrete_k:.10e},{delta:.10e},{},{},{},{},\
         {error:.10e},{residual:.10e}",
        material(s),
        num(zeros.first().copied()),
        num(expected),
        num(observed),
        num(observed.map(|v| v / k))
    );
    Ok(())
}

pub(super) fn modes() -> Check {
    println!(
        "{COLUMNS},nx,ticks,m,k_grid,delta,first_zero,omega_linear,omega_read,\
         phase_speed,max_error,energy_error"
    );
    for tau in [0.25, 2.] {
        for m in [1, 2, 3, 4, 8, 16] {
            mode(Shear { tau, ..LINEAR }, 128, m, 64)?;
        }
    }
    for m in [3, 16] {
        mode(
            Shear {
                tau: 0.25,
                ..LINEAR
            },
            128,
            m,
            128,
        )?;
        mode(
            Shear {
                tau: 0.25,
                ..LINEAR
            },
            256,
            m,
            128,
        )?;
    }
    for s in [
        FLOW,
        Shear {
            density: 1.,
            ..LINEAR
        },
        Shear {
            rigidity: 1.,
            ..LINEAR
        },
        Shear {
            rigidity: 16.,
            density: 1.,
            ..LINEAR
        },
    ] {
        mode(s, 128, 8, 64)?;
    }
    Ok(())
}

#[derive(Default, Clone, Copy)]
struct Crest {
    height: f64,
    time: f64,
}

// Positive peak with local three-sample interpolation. Ignore an
// endpoint maximum and report no speed for unresolvable arrivals.
impl Crest {
    fn record(&mut self, row: [f64; 3], t: f64, dt: f64) {
        let [prev, mid, next] = row;
        if mid <= 0. || prev >= mid || next > mid {
            return;
        }
        let a = 0.5 * (prev + next) - mid;
        let b = 0.5 * (next - prev);
        if a >= 0. {
            return;
        }
        let offset = -0.5 * b / a;
        let height = mid + 0.5 * b * offset;
        if height > self.height {
            *self = Self {
                height,
                time: t + offset * dt,
            };
        }
    }
}

pub(super) struct Pulse {
    pub speed: Option<f64>,
    pub near: f64,
    pub far: f64,
    pub flux: f64,
    low: f64,
    high: f64,
    near_time: f64,
    far_time: f64,
    heat: f64,
    error: f64,
}

pub(super) fn packet(s: Shear, amplitude: f64, points: usize, steps: usize) -> Check<Pulse> {
    propagate(s, amplitude, points, steps, 16)
}

fn propagate(s: Shear, amplitude: f64, points: usize, steps: usize, travel: usize) -> Check<Pulse> {
    // The crest is launched by velocity alone, into both directions.
    // Enlarge the strip with the observation window to delay wraparound.
    let half = travel + 8;
    let mut w = strip(2 * half * points, 1. / points as f64, s, |x| {
        let u = x / 0.5;
        if u.abs() >= 6. {
            0.
        } else {
            amplitude * (1. - u * u) * (-0.5 * u * u).exp()
        }
    })?;
    let initial = w.budget().energy;
    let mut released = 0.;
    let dt = travel as f64 / (s.speed() * steps as f64);
    let (mut low, mut high) = (0f64, 0f64);
    let (mut flux, mut previous) = (0., 0.);
    let mut probes = [([0.; 3], Crest::default()); 2];
    for i in 1..=steps {
        released += w.step(dt)?;
        let far = w.samples()[(half + 10) * points].p[3];
        low = low.min(far);
        high = high.max(far);
        // Net energy entering cells |x| >= 10, both sides and all rows.
        let mut power = 0.;
        for j in 0..3 {
            power += w.outflow((half + 10) * points - 1, j).unwrap()[0]
                - w.outflow((half - 10) * points, j).unwrap()[0];
        }
        flux += 0.5 * dt * (previous + power);
        previous = power;
        for ((row, top), dist) in probes.iter_mut().zip([2, 10]) {
            row.rotate_left(1);
            row[2] = w.samples()[(half + dist) * points].p[3];
            if i >= 3 {
                top.record(*row, (i - 1) as f64 * dt, dt);
            }
        }
    }
    let [(_, a), (_, b)] = probes;
    let speed = (b.time > a.time && a.height > amplitude * 1e-10 && b.height > amplitude * 1e-10)
        .then(|| 8. / (b.time - a.time));
    Ok(Pulse {
        speed,
        low,
        high,
        flux: flux / initial,
        near: a.height,
        far: b.height,
        near_time: a.time,
        far_time: b.time,
        heat: released / initial,
        error: (w.budget().energy + released - initial) / initial,
    })
}

fn pulse(s: Shear, a: f64, points: usize, steps: usize) -> Check {
    window(s, a, points, steps, 16)
}

fn window(s: Shear, a: f64, points: usize, steps: usize, travel: usize) -> Check {
    let p = propagate(s, a, points, steps, travel)?;
    let time = |t| num((t > 0.).then_some(t));
    println!(
        "{},{a:.6e},{points},{steps},{travel},{},{},{},{},{},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e}",
        material(s),
        time(p.near_time),
        time(p.far_time),
        num((p.near_time > 0.).then_some(p.near)),
        num((p.far_time > 0.).then_some(p.far)),
        num(p.speed),
        p.low,
        p.high,
        p.high.max(-p.low) / a,
        p.flux,
        p.heat,
        p.error
    );
    Ok(())
}

pub(super) fn pulses() -> Check {
    println!(
        "{COLUMNS},amplitude,points,steps,travel,t_near,t_far,near,far,\
         crest_speed,min_far,max_far,amplitude_ratio,flux_fraction,heat_fraction,error"
    );
    for s in [LINEAR, FLOW] {
        for a in [1e-9, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2] {
            pulse(s, a, 10, 640)?;
        }
    }
    for s in [
        Shear {
            tau: 0.25,
            ..LINEAR
        },
        Shear { tau: 8., ..LINEAR },
        Shear {
            density: 1.,
            ..LINEAR
        },
        Shear {
            rigidity: 1.,
            ..LINEAR
        },
        Shear {
            density: 1.,
            rigidity: 16.,
            ..LINEAR
        },
        Shear {
            thinning: Some(2e-7),
            ..LINEAR
        },
    ] {
        pulse(s, 1e-9, 10, 640)?;
    }
    for a in [1e-9, 1e-4, 1e-3, 1e-2] {
        pulse(FLOW, a, 10, 1280)?;
        pulse(FLOW, a, 20, 1280)?;
    }
    for a in [1e-9, 1e-2] {
        window(FLOW, a, 10, 2560, 64)?;
    }
    Ok(())
}

// Spatial attenuation at a prescribed real frequency. In the strip
// experiment above the wave number is real and frequency is inferred.
const LIMIT_FIELDS: &str = "rho,g,c_inf,omega,distance,fraction,probe,tau_min,eta_min,nu_min,\
     phase_speed,amplitude_at_limit,min_modulus_ratio,storage_at_limit,loss_at_limit";

pub(super) fn limit(
    rho: f64,
    g: f64,
    omega: f64,
    distance: f64,
    fraction: f64,
    probe: f64,
) -> Check {
    println!("{LIMIT_FIELDS}");
    range(
        Shear {
            density: rho,
            rigidity: g,
            ..LINEAR
        },
        omega,
        distance,
        fraction,
        probe,
    )
}

fn range(s: Shear, omega: f64, distance: f64, fraction: f64, probe: f64) -> Check {
    let speed = s.speed();
    let tau = aether_sea::LinearResponse::minimum_tau(speed, omega, distance, fraction)?;
    let k = Shear { tau, ..s };
    let optical = k.linear_response(omega)?;
    let slow = k.linear_response(probe)?;
    println!(
        "{},{},{speed},{omega},{distance},{fraction},{probe},{tau:.10e},{:.10e},\
         {:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
        k.density,
        k.rigidity,
        k.rigidity * tau,
        speed * speed * tau,
        omega / optical.wavenumber,
        (-optical.attenuation * distance).exp(),
        slow.storage.hypot(slow.loss) / k.rigidity,
        slow.storage,
        slow.loss
    );
    Ok(())
}

pub(super) fn limits() -> Check {
    println!("{LIMIT_FIELDS}");
    for l in [10., 100., 1e4] {
        for w in [0.0002, 0.69] {
            range(LINEAR, 8., l, 0.5, w)?;
        }
    }
    // Reduce density alone, vary both coefficients at fixed impedance,
    // and finally reduce both by the same factor at fixed speed.
    for (rho, g) in [(0.015625, 4.), (0.0625, 16.), (0.0025, 0.04)] {
        let s = Shear {
            density: rho,
            rigidity: g,
            ..LINEAR
        };
        for w in [0.0002, 0.69] {
            range(s, 2. * s.speed(), 10., 0.5, w)?;
        }
    }
    Ok(())
}
