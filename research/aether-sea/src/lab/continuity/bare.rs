//! Remove the scalar memory, then remove the preferred initial waveform.
use super::*;
use aether_sea::prepare::draw;

const WINDOWS: [f64; 4] = [4.9, 4.95, 5., 5.05];

pub(super) fn setup(history: History) -> Setup {
    Setup {
        history,
        law: Law::default(),
        floor: 2.5,
        windows: WINDOWS,
        ..Setup::default()
    }
}

pub(super) fn bare() -> Result {
    println!("history,t,floor,order,z1,max,arcs,peaks,bright,contrast_a,contrast_b,joint,ambient,from_old_a,from_old_b");
    for history in [Quiet, Forward, Reverse] {
        let cfg = setup(history);
        let mut run = cfg.start()?;
        let mut audit = Vec::new();
        for i in 0..=200 {
            let t = i as f64 / 20.;
            run.advance(t, &mut audit)?;
            // Destroy the previous representation at every sample. No
            // saved clock, strain, tracer or other body state is restored.
            run.field = Motion::from_moments(cfg.law, &run.field.moments(), None)?;
            if t == WINDOWS[3] {
                let [one]: [Island; 1] =
                    run.arcs()?.try_into().map_err(|_| "missing bare parent")?;
                one.crest().ok_or("unresolved bare parent")?;
                audit.push(run.field.restrict(&one)?);
            }
            let f = &run.field;
            let high = (0..512)
                .map(|k| f.intensity(TAU * k as f64 / 512.))
                .fold(0., f64::max);
            for floor in [2.5, 2.7, 2.9] {
                let mut arcs = f.islands(floor, cfg.samples)?;
                arcs.sort_by(|a, b| {
                    run.offset(a.midpoint())
                        .total_cmp(&run.offset(b.midpoint()))
                });
                let peaks = arcs.iter().flat_map(Island::peaks).count();
                let bright = arcs.iter().map(|a| f.inside(a)).sum::<f64>();
                let seen = |k: usize| -> Result<Option<f64>> {
                    match arcs.get(k) {
                        Some(a) if a.crest().is_some() => {
                            Ok(Some(f.light(a, APERTURE)?.contrast()?))
                        }
                        _ => Ok(None),
                    }
                };
                let (a, b) = (seen(0)?, seen(1)?);
                let joint = a.zip(b).and_then(|(x, y)| optics::joint(x, y));
                let ambient = f.ambient(floor, APERTURE, cfg.samples, 128)?.contrast();
                let old = |k: usize| {
                    if t >= WINDOWS[3] + 0.5 {
                        value(arcs.get(k).map(|a| audit[0].inside(a) / f.inside(a)))
                    } else {
                        String::new()
                    }
                };
                println!(
                    "{},{t},{floor},{},{:.10},{high:.10},{},{peaks},{bright:.10},{},{},{},{},{},{}",
                    history.name(),
                    f.order(),
                    f.coherence(),
                    arcs.len(),
                    value(a),
                    value(b),
                    value(joint),
                    value(ambient),
                    old(0),
                    old(1)
                );
            }
        }
    }
    Ok(())
}

pub(super) fn mist_spectrum(mut rng: u64, order: usize) -> Vec<[f64; 2]> {
    let mut spectrum = vec![[0.; 2]; order + 1];
    spectrum[0] = [1., 0.];
    for z in &mut spectrum[1..=6] {
        let angle = draw(&mut rng) * TAU;
        let r = 0.01 * (1. + draw(&mut rng));
        *z = [r * angle.cos(), r * angle.sin()];
    }
    spectrum
}

pub(super) fn mist() -> Result {
    println!("trial,law,first,floor,initial_max,initial_z1,birth,last_one,split,dark,mixed,final_eyes,final_z1,final_phase");
    for trial in 1..=16 {
        let mut spectrum = mist_spectrum(trial, 48);
        for first in [true, false] {
            if !first {
                spectrum[1] = [0., 0.];
            }
            for (label, response, second) in [
                ("instant", Response::Instant, -16.),
                ("fixed", Response::Constant, -6.),
            ] {
                let mut cfg = setup(Quiet);
                cfg.law.response = response;
                cfg.law.second = second;
                let field = Motion::from_moments(cfg.law, &spectrum, None)?;
                let initial_max = (0..512)
                    .map(|k| field.intensity(k as f64 * TAU / 512.))
                    .fold(0., f64::max);
                let initial_z1 = field.coherence();
                let mut run = Run {
                    setup: cfg,
                    field,
                    step: 0,
                };
                let (mut birth, mut last, mut split) = (None, None, None);
                let (mut dark, mut mixed) = (0, 0);
                for k in 0..=320 {
                    let t = k as f64 / 20.;
                    run.to(t)?;
                    let arcs = run.arcs()?;
                    if arcs.is_empty() && birth.is_some() && split.is_none() {
                        dark += 1;
                    }
                    if arcs.iter().any(|a| a.crest().is_none()) {
                        mixed += 1;
                    } else if arcs.len() == 1 {
                        birth.get_or_insert(t);
                        last = Some(t);
                    } else if arcs.len() == 2 {
                        split.get_or_insert(t);
                    }
                }
                let eyes = run.arcs()?.iter().filter_map(Island::crest).count();
                let phase = (run.field.coherence() > 1e-9).then(|| run.field.mean_phase());
                println!("{trial},{label},{first},{},{initial_max:.10},{initial_z1:.12},{},{},{},{dark},{mixed},{eyes},{:.10},{}",
                    cfg.floor,value(birth),value(last),value(split),run.field.coherence(),value(phase));
            }
        }
    }
    Ok(())
}

/// A different past under exactly the same instantaneous law. Begin with
/// two separate positive trigonometric bumps. Their mean is one. For one
/// bump ∝ (1 + cos φ)^24, adjacent Fourier coefficients have the ratio
/// (25 - m)/(24 + m). No mould is imposed after preparation.
pub(super) fn born_two() -> Result<Run> {
    let cfg = setup(Quiet);
    let mut moments = vec![[0.; 2]; cfg.order + 1];
    moments[0] = [1., 0.];
    let mut coefficient = 1.;
    for (m, z) in moments.iter_mut().enumerate().take(25).skip(1) {
        let k = m as f64;
        coefficient *= (25. - k) / (24. + k);
        z[0] = coefficient * (0.76 * k).cos();
    }
    let field = Motion::from_moments(cfg.law, &moments, None)?;
    Ok(Run {
        field,
        setup: cfg,
        step: 0,
    })
}

fn bands(x: Light) -> [f64; 3] {
    [x.early, x.crest, x.late]
}

pub(super) fn record(past: &str, port: &str, t: Option<&str>) -> Check {
    let mut run = match past {
        "fork" => setup(Quiet).start()?,
        "pair" => born_two()?,
        _ => return Err("expected fork or pair".into()),
    };
    run.to(t.map(|x| x.parse::<f64>()).transpose()?.unwrap_or(16.))?;
    let eyes = run.eyes()?;
    let x = match (port, eyes.as_slice()) {
        ("a", [a, _]) => a,
        ("b", [_, b]) => b,
        _ => return Err("expected one eye of a resolved pair".into()),
    };
    let [a, b, c] = bands(*x).map(|v| (v * 1e5).round() / 1e5);
    println!("early,crest,late\n{a:.5},{b:.5},{c:.5}");
    Ok(())
}

pub(super) fn lineage() -> Result {
    let mut fork = setup(Quiet).start()?;
    let mut pair = born_two()?;
    println!("t,fork_arcs,fork_peaks,pair_arcs,pair_peaks,port,fork_early,fork_crest,fork_late,pair_early,pair_crest,pair_late,delta,same_3,same_5,same_7");
    for k in 0..=480 {
        let t = k as f64 / 20.;
        fork.to(t)?;
        pair.to(t)?;
        let (x, y) = (fork.arcs()?, pair.arcs()?);
        let prefix = format!(
            "{t},{},{},{},{}",
            x.len(),
            x.iter().flat_map(Island::peaks).count(),
            y.len(),
            y.iter().flat_map(Island::peaks).count()
        );
        if x.len() != 2 || y.len() != 2 || x.iter().chain(&y).any(|arc| arc.crest().is_none()) {
            println!("{prefix},unresolved,,,,,,,,,,");
            continue;
        }
        for (i, port) in ["a", "b"].into_iter().enumerate() {
            let a = bands(fork.field.light(&x[i], APERTURE)?);
            let b = bands(pair.field.light(&y[i], APERTURE)?);
            let delta = a
                .iter()
                .zip(b)
                .map(|(u, v)| (u - v).abs())
                .fold(0., f64::max);
            let same =
                |scale: f64| a.map(|v| (v * scale).round()) == b.map(|v| (v * scale).round());
            println!(
                "{prefix},{port},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{delta:.10e},{},{},{}",
                a[0],
                a[1],
                a[2],
                b[0],
                b[1],
                b[2],
                same(1e3),
                same(1e5),
                same(1e7)
            );
        }
    }
    Ok(())
}
