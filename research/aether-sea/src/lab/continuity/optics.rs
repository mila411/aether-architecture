//! Only three light values cross the reader's process boundary.
use super::*;
use std::io::{self, Read};

const COLUMNS: &str = "early,crest,late";

pub(super) fn trace(port: &str, args: &[&str]) -> Check {
    let history = History::parse(args.first().copied().unwrap_or("forward"))?;
    let parent = port == "parent";
    let mut t = if parent { PARENT } else { 12. };
    if let Some(time) = args.get(1) {
        t = time.parse()?;
    }
    let mut run = Setup {
        history,
        ..Setup::default()
    }
    .start()?;
    run.to(t)?;
    let eyes = run.eyes()?;
    let x = match (port, eyes.as_slice()) {
        ("parent", [p]) if t <= PARENT => p,
        ("a", [a, _]) if t > PARENT => a,
        ("b", [_, b]) if t > PARENT => b,
        _ => return Err("expected one resolved parent or a resolved pair at this time".into()),
    };
    emit(*x);
    Ok(())
}

pub(super) fn emit(x: Light) {
    println!("{COLUMNS}\n{},{},{}", x.early, x.crest, x.late);
}

pub(super) fn direction(s: f64, floor: f64) -> i8 {
    if s > floor {
        1
    } else if s < -floor {
        -1
    } else {
        0
    }
}

/// A single aperture follows the sign calibrated before division. With
/// two opposite wings the residual has the opposite sign in the calibration
/// runs. The reader must be given two separate tapes to apply this rule.
pub(super) fn joint(a: f64, b: f64) -> Option<f64> {
    (a * b < 0.).then_some(-(a + b) * 0.5)
}

pub(super) fn listen(arg: Option<&str>) -> Check {
    let floor = arg
        .map(str::parse::<f64>)
        .transpose()?
        .unwrap_or(RESOLUTION);
    if !(0. ..=1.).contains(&floor) {
        return Err("invalid contrast floor".into());
    }
    let signals = exposures()?;
    let (a, b, combined) = match signals.as_slice() {
        [x] => (x.contrast()?, None, None),
        [x, y] => {
            let (x, y) = (x.contrast()?, y.contrast()?);
            (x, Some(y), joint(x, y))
        }
        _ => return Err("empty exposure".into()),
    };
    write_readings(a, b, combined, floor);
    Ok(())
}

pub(super) fn exposures() -> Check<Vec<Light>> {
    let mut data = String::new();
    io::stdin().lock().take(1025).read_to_string(&mut data)?;
    if data.len() > 1024 {
        return Err("oversized light record".into());
    }
    let mut lines = data.lines();
    let mut signals = Vec::new();
    while let Some(header) = lines.next() {
        if header != COLUMNS || signals.len() >= 2 {
            return Err("expected one or two three-band exposures".into());
        }
        let mut row = lines.next().ok_or("missing exposure")?.split(',');
        let mut read = || -> Check<f64> { Ok(row.next().ok_or("missing band")?.parse()?) };
        let x = Light {
            early: read()?,
            crest: read()?,
            late: read()?,
        };
        if row.next().is_some() {
            return Err("extra optical field".into());
        }
        x.contrast()?;
        signals.push(x);
    }
    Ok(signals)
}

fn write_readings(a: f64, b: Option<f64>, combined: Option<f64>, floor: f64) {
    let label = |s: f64| match direction(s, floor) {
        1 => "forward",
        -1 => "reverse",
        _ => "unresolved",
    };
    println!("contrast_1,reading_1,contrast_2,reading_2,joint,reading_joint");
    println!(
        "{a},{},{},{},{},{}",
        label(a),
        b.map(|x| x.to_string()).unwrap_or_default(),
        b.map(label).unwrap_or_default(),
        combined.map(|x| x.to_string()).unwrap_or_default(),
        combined
            .map(label)
            .unwrap_or(if b.is_some() { "unresolved" } else { "" })
    );
}

pub(super) fn sight() -> Result {
    println!("history,t,arcs,peaks,port,early,crest,late,contrast,reading,joint,joint_reading");
    for history in History::ALL {
        let mut run = Setup {
            history,
            ..Setup::default()
        }
        .start()?;
        for t in [
            6., 7.25, 7.5, 8., 8.5, PARENT, 9., 9.25, 9.5, 10., 10.25, 10.5, 10.75, FIRST_PAIR,
            11.5, 12., 12.5, 13., 13.5, 14., 15., 16., 17., 18., 20., 24., END,
        ] {
            run.to(t)?;
            let arcs = run.arcs()?;
            let peaks = arcs.iter().flat_map(Island::peaks).count();
            let prefix = format!("{},{t},{},{peaks}", history.name(), arcs.len());
            if arcs.is_empty() || arcs.iter().any(|a| a.crest().is_none()) {
                println!("{prefix},unresolved,,,,,,,");
                continue;
            }
            let lights = run.eyes()?;
            let signal = match lights.as_slice() {
                [a, b] => joint(a.contrast()?, b.contrast()?),
                _ => None,
            };
            for (i, light) in lights.iter().enumerate() {
                let port = if lights.len() == 1 {
                    "single"
                } else if i == 0 {
                    "a"
                } else {
                    "b"
                };
                let s = light.contrast()?;
                println!(
                    "{prefix},{port},{:.12},{:.12},{:.12},{s:.12},{},{},{}",
                    light.early,
                    light.crest,
                    light.late,
                    direction(s, RESOLUTION),
                    signal.map(|x| format!("{x:.12e}")).unwrap_or_default(),
                    signal
                        .map(|x| direction(x, RESOLUTION).to_string())
                        .unwrap_or_default()
                );
            }
        }
    }
    Ok(())
}

pub(super) fn cuts() -> Result {
    println!("history,cut,t,arcs_after_cut,z1_after_cut,q_after_cut,arcs,crest_a,crest_b,contrast_a,contrast_b,joint,reading");
    let mut quiet = Setup::default().start()?;
    quiet.to(PARENT)?;
    let fresh = Setup::default().start()?.field;
    for history in History::ALL {
        let cfg = Setup {
            history,
            ..Setup::default()
        };
        let mut run = cfg.start()?;
        run.to(PARENT)?;
        let field = &run.field;
        let q = field.strain();
        let restore =
            |f: &Motion, strain: Option<f64>| Motion::from_moments(cfg.law, &f.moments(), strain);
        for (cut, state) in [
            ("intact", field.clone()),
            ("spectrum", restore(field, quiet.field.strain())?),
            ("strain", restore(&quiet.field, q)?),
            ("quiet", quiet.field.clone()),
            (
                "uniform",
                Motion::from_moments(
                    cfg.law,
                    &Motion::ripple(cfg.order, cfg.law, 0., 0.)?.moments(),
                    q,
                )?,
            ),
            ("reseed", restore(&fresh, q)?),
            ("restart", fresh.clone()),
        ] {
            let mut replay = Run {
                field: state,
                step: run.step,
                setup: cfg,
            };
            let initial = replay.arcs()?.len();
            let coherence = replay.field.coherence();
            let strain = replay.field.strain().ok_or("missing strain")?;
            for t in [FIRST_PAIR, 12., 13., 16., 20., 24., END] {
                replay.to(t)?;
                let arcs = replay.arcs()?;
                let prefix = format!(
                    "{},{cut},{t},{initial},{coherence:.12},{strain:.12},{}",
                    history.name(),
                    arcs.len()
                );
                if arcs.len() != 2 || arcs.iter().any(|a| a.crest().is_none()) {
                    println!("{prefix},,,,,,");
                    continue;
                }
                let a = replay.field.light(&arcs[0], APERTURE)?;
                let b = replay.field.light(&arcs[1], APERTURE)?;
                let (x, y) = (a.contrast()?, b.contrast()?);
                let s = joint(x, y).ok_or("expected opposite contrasts")?;
                println!(
                    "{prefix},{:.12},{:.12},{x:.12},{y:.12},{s:.12e},{}",
                    a.crest,
                    b.crest,
                    direction(s, RESOLUTION)
                );
            }
        }
    }
    Ok(())
}

/// The broad aperture receives an unlabelled integral of both bands.
/// Compare it to two equally weighted peaks without assuming agreement.
pub(super) fn radiation() -> Result {
    println!("history,t,floor,panels,arcs,early,late,ambient,local_a,local_b,imbalance,read_coarse,read_fine");
    for history in [Quiet, Forward, Reverse] {
        let mut run = Setup {
            history,
            ..Setup::default()
        }
        .start()?;
        for step in 28..=64 {
            let t = step as f64 * 0.25;
            run.to(t)?;
            for (floor, n) in [(FLOOR, 128), (FLOOR, 512), (2.5, 128), (2.9, 128)] {
                run.setup.floor = floor;
                let f = &run.field;
                let g = f.ambient(floor, APERTURE, run.setup.samples, n)?;
                let arcs = run.arcs()?;
                let local = arcs
                    .iter()
                    .map(|a| f.radiance(a, floor, APERTURE, n))
                    .collect::<Result<Vec<_>>>()?;
                let received = g.contrast().ok_or("missing collective radiation")?;
                let line = |k: usize| value(local.get(k).and_then(|x| x.contrast()));
                let imbalance = match local.as_slice() {
                    [a, b] => Some((a.early + a.late - b.early - b.late) / (g.early + g.late)),
                    _ => None,
                };
                println!(
                    "{},{t},{floor},{n},{},{:.12},{:.12},{received:.12e},{},{},{},{},{}",
                    history.name(),
                    arcs.len(),
                    g.early,
                    g.late,
                    line(0),
                    line(1),
                    value(imbalance),
                    direction(received, RESOLUTION),
                    direction(received, 1e-6)
                );
            }
        }
    }
    Ok(())
}

/// Shift the two exposures independently. No knowledge of the offset
/// is handed to the optical comparison. Both orders of arrival are kept.
pub(super) fn timing() -> Result {
    println!("history,t,offset_a,offset_b,contrast_a,contrast_b,joint,reading");
    for history in [Quiet, Forward, Reverse] {
        let mut run = Setup {
            history,
            ..Setup::default()
        }
        .start()?;
        for t in [FIRST_PAIR, 12., 13., 14.] {
            run.to(t)?;
            let [a, b]: [Light; 2] = run.eyes()?.try_into().map_err(|_| "missing pair")?;
            let (a, b) = (a.contrast()?, b.contrast()?);
            for delay in [0., 0.005, 0.01, 0.025, 0.05, 0.10, 0.25, 0.5] {
                run.to(t + delay)?;
                let [u, v]: [Light; 2] =
                    run.eyes()?.try_into().map_err(|_| "missing delayed pair")?;
                for (i, (da, db, x, y)) in
                    [(delay, 0., u.contrast()?, b), (0., delay, a, v.contrast()?)]
                        .into_iter()
                        .enumerate()
                {
                    if delay == 0. && i == 1 {
                        continue;
                    }
                    let s = joint(x, y).ok_or("delayed signals are not opposed")?;
                    println!(
                        "{},{t},{da},{db},{x:.12},{y:.12},{s:.12e},{}",
                        history.name(),
                        direction(s, RESOLUTION)
                    );
                }
            }
        }
    }
    Ok(())
}
