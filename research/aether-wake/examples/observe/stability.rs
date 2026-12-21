use aether_wake::{lab::*, *};

/// Evolve one actual nearby pair and the local tangent equations. The latter
/// track a perturbation only in a laboratory frame co-rotating with the base.
pub fn modes() {
    println!("intensity,wavenumber,t,seed,alternating_radius,predicted,measured,relative_error");
    for intensity in [0.02f64, 0.125, 0.2183287491115, 0.25, 1., 4., 8.] {
        let mut l = Law::default();
        let (_, _, rho) = tangent(l, intensity);
        let shear = 4. * intensity / (1. + intensity * intensity);
        for k in 0..=N / 2 {
            let wave: Line = Ring(std::array::from_fn(|j| {
                let phi = std::f64::consts::TAU * ((k * j) % N) as f64 / N as f64;
                X * phi.cos()
            }));
            let mut tangent = wave;
            let mut frame = X;
            let epsilon = 2f64.powi(-22);
            let base = X * intensity.sqrt();
            let [mut pos, mut neg] =
                [epsilon, -epsilon].map(|e| Ring(wave.0.map(|x| base + x * e)));
            for t in 1..=12 {
                pos.step(l);
                neg.step(l);
                frame = frame.turn(intensity);
                for v in &mut tangent.0 {
                    v.1 += shear * v.0;
                }
                l.twist = 0.;
                tangent.step(l);
                l.twist = 1.;
                let mut measured = 0.;
                let mut error = 0.;
                for (i, &Pair(x, y)) in tangent.0.iter().enumerate() {
                    let laboratory = frame * x + Pair(-frame.1, frame.0) * y;
                    let observed = (pos.0[i] - neg.0[i]) * (0.5 / epsilon);
                    measured += observed.power();
                    error += (laboratory - observed).power();
                }
                let start = wave.energy();
                let prediction = tangent.energy();
                println!(
                    "{intensity},{k},{t},{epsilon:.10e},{rho:.12e},{:.12e},{:.12e},{:.10e}",
                    (prediction / start).sqrt(),
                    (measured / start).sqrt(),
                    (error / prediction).sqrt()
                );
            }
        }
    }
}

fn wake<const S: usize>(case: &str, law: Law, prepare: Law, initial: f64, eps: f64, period: usize) {
    let mut w: Ring<S> = stripe(1e-4);
    w.0[0] = w.0[0].turn(initial);
    let mut out = 0.;
    for _ in 0..AGE {
        out += w.step(prepare).energy();
    }
    let before = w;
    for v in w.0.iter_mut().step_by(period) {
        *v = v.turn(eps);
    }
    let mut err = (w.energy() - before.energy())
        .abs()
        .max((S as f64 - out - before.energy()).abs());
    let dose = before.energy();
    let mut displacement = 0.;
    for (a, b) in w.0.iter().zip(before.0) {
        displacement += (*a - b).power();
    }
    let (mut first, mut peak, mut at, mut light) = (0, 0., 0, 0.);
    let mut history = [0.; 5];
    for t in 1..=2048 {
        let r = w.step(law);
        let p = power(&r.bonds);
        light += r.energy();
        if p >= dose * 0.001 && first == 0 {
            first = t;
        }
        if p > peak {
            peak = p;
            at = t;
        }
        if let Some(j) = [32, 64, 128, 512, 2048].iter().position(|&i| t == i) {
            history[j] = light;
            err = err.max((w.energy() + light - dose).abs());
        }
    }
    assert!(err < 1e-9);
    print!("{case},{S},{initial},{period},{eps},{},{},{dose:.12e},{:.12e},{displacement:.12e},{first},{peak:.12e},{at}",prepare.leak,law.leak,before.common());
    for v in history {
        print!(",{v:.12e}");
    }
    println!(",{:.12e},{err:.5e}", w.energy());
}

fn sizes<const S: usize>() {
    let l = Law::default();
    for eps in [0., 1e-10, 1e-6, 0.01] {
        for period in [1, 2, S] {
            wake::<S>("size", l, l, 0., eps, period);
        }
    }
}

pub fn rest() {
    println!("case,size,initial,period,turn,early_leak,leak,motion,common,displacement,first,peak,peak_at,light32,light64,light128,light512,light2048,left,error");
    let l = Law::default();
    for eps in [
        0., 1e-18, 1e-16, 1e-14, 1e-12, 1e-10, 1e-8, 1e-6, 1e-4, 0.01, 0.1, 1.,
    ] {
        for period in [1, 2, 3, 4, 6, 12] {
            wake::<N>("phase", l, l, 0., eps, period);
        }
        wake::<N>("freeze", Law::linear(), l, 0., eps, N);
        wake::<N>("initial", l, l, eps, 0., N);
        let reverse = Law { reverse: true, ..l };
        wake::<N>("reverse", reverse, reverse, 0., eps, N);
    }
    for leak in [0., 1e-6, 1e-5, 1e-4, 0.001, 0.005, 0.01, 0.02] {
        let loose = Law { leak, ..l };
        for eps in [0., 1e-6] {
            wake::<N>("open", loose, loose, 0., eps, N);
            wake::<N>("late", loose, l, 0., eps, N);
        }
    }
    sizes::<4>();
    sizes::<6>();
    sizes::<8>();
    sizes::<12>();
    sizes::<16>();
    sizes::<24>();
    sizes::<32>();
}

/// Complete trajectories for the quiet-state forks. Small turning means a
/// change of direction, not a deposit of kinetic energy.
pub fn wakes() {
    println!("case,t,bonds,leak,motion,common,contrast,adjacent,peak,exported,error");
    let l = Law::default();
    for (name, law, period, turn) in [
        ("quiet", l, N, 0.),
        ("local", l, N, 1e-6),
        ("small", l, N, 1e-10),
        ("global", l, 1, 1e-6),
        ("stripe", l, 2, 1e-6),
        ("freeze", Law::linear(), N, 1e-6),
        ("late", Law { leak: 0.001, ..l }, N, 1e-6),
        ("open", Law { leak: 0.001, ..l }, N, 1e-6),
    ] {
        let mut w = aged(if name == "open" { law } else { l });
        let prior = w.energy();
        for v in w.0.iter_mut().step_by(period) {
            *v = v.turn(turn);
        }
        let mut emitted = 0.;
        for t in 0..=160 {
            let e = if t > 0 {
                w.step(law)
            } else {
                Emission {
                    bonds: [ZERO; N],
                    leak: [ZERO; N],
                }
            };
            emitted += e.energy();
            let err = (w.energy() + emitted - prior).abs();
            assert!(err < 1e-9);
            println!("{name},{t},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{emitted:.12e},{err:.5e}",power(&e.bonds),power(&e.leak),w.energy(),w.common(),w.contrast(),w.adjacent(),w.peak());
        }
    }
}
