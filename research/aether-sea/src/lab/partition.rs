//! Dispatch experiments to actual independent processes. A serial
//! replay of the schedules is a separate numerical control.
use super::{radar, tank};
use aether_sea::{
    chronometer, prepare,
    tide::{self, Outcome, Plan},
    Sea,
};
use std::env;
type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn sample() -> Check<Sea> {
    // The optical path crosses an inter-process face. Each of the two
    // rotating clocks stays wholly within its own partition.
    Ok(prepare::pair(
        [128, 128],
        0.5,
        prepare::clear(),
        [0., 17.],
        [0., 0.30],
        0.2,
        true,
    )?)
}
fn watch(step: f64) -> Plan {
    Plan {
        aperture: tide::Aperture::Single,
        ..Plan::new(2, 36., step)
    }
}
pub fn dials() -> Check {
    let d = tide::distributed(&sample()?, watch(0.16), &env::current_exe()?)?;
    radar::dump(&d.logs[0].readings, &d.logs[1].readings, false);
    Ok(())
}

// RMS differences in the orientation, separately on seam-adjacent rows.
fn errors(w: &Sea, base: &Sea, p: Plan) -> [f64; 2] {
    let [nx, ny] = w.shape();
    let mut sum = 0.;
    let mut boundary = 0.;
    let mut count = 0;
    for (i, (x, y)) in w.samples().iter().zip(base.samples()).enumerate() {
        let err =
            x.n.into_iter()
                .zip(y.n)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>();
        sum += err;
        let j = i / nx;
        if (0..p.strips).any(|k| {
            let r = k * ny / p.strips;
            j == r || (j + 1) % ny == r
        }) {
            boundary += err;
            count += 1;
        }
    }
    [
        (sum / (nx * ny) as f64).sqrt(),
        (boundary / count as f64).sqrt(),
    ]
}

fn report(
    case: &str,
    w: &Sea,
    p: Plan,
    out: &Outcome,
    base: &Sea,
    prior: Option<&Outcome>,
) -> Check {
    let serial = tide::reference(w, p)?;
    if out.sea != serial.sea || out.logs != serial.logs || out.sea.freeze() != serial.sea.freeze() {
        return Err("peer state differs from sorted calculation".into());
    }
    let invariant = if let Some(other) = prior {
        if other.sea.freeze() != out.sea.freeze() || other.logs != out.logs {
            return Err("delivery delay changed the medium".into());
        }
        "true"
    } else {
        ""
    };
    let logs = &out.logs;
    let steps = logs
        .iter()
        .map(|s| s.bulk.to_string())
        .collect::<Vec<_>>()
        .join("/");
    let faces = logs.iter().map(|s| s.faces).sum::<usize>() / 2;
    let gap = logs.iter().map(|s| s.gap).max().unwrap();
    let short = logs.iter().map(|s| s.short).fold(f64::INFINITY, f64::min);
    let long = logs.iter().map(|s| s.long).fold(0., f64::max);
    let heat = logs.iter().map(|s| s.heat).sum::<f64>();
    let b = out.sea.budget();
    let initial = w.budget().energy;
    let err = (b.energy + heat - initial) / initial;
    let [rms, seam] = errors(&out.sea, base, p);
    let cores = out.sea.patches();
    let y = cores
        .iter()
        .map(|c| c.centre[1])
        .min_by(f64::total_cmp)
        .ok_or("no moving hole")?;
    let optical = if p.aperture == tide::Aperture::Single {
        let x = chronometer::read(&logs[0].readings, &logs[1].readings)?
            .complete()
            .ok_or("no echo")?;
        format!("{:.10e},{:.10e}", x.distance(), x.correction())
    } else {
        ",".to_owned()
    };
    println!("{case},{},{},{},{},{},{},{steps},{faces},{gap},{short:.8e},{long:.8e},true,{invariant},{rms:.8e},{seam:.8e},{err:.8e},{},{y:.8e},{:.8e},{optical},{}",
       p.strips,p.span,p.max_step,p.seed,p.variable,p.delay,cores.len(),b.wave,p.flight);
    Ok(())
}

fn trial(case: &str, w: &Sea, p: Plan, base: &Sea, delayed: bool) -> Check {
    let exe = env::current_exe()?;
    let d = tide::distributed(w, p, &exe)?;
    report(case, w, p, &d, base, None)?;
    if delayed {
        let slow = Plan { delay: true, ..p };
        let late = tide::distributed(w, slow, &exe)?;
        report(case, w, slow, &late, base, Some(&d))?;
    }
    Ok(())
}

pub fn compare() -> Check {
    println!("case,strips,span,max_step,seed,variable,delayed,bulk_steps,encounters,max_gap,min_dt,max_dt,serial_equal,delay_equal,rms,seam_rms,error,cores,y,light,radar_turns,add_to_b,flight");
    let seed = prepare::cloud(50, prepare::luminous(), 0.25, 0.85)?;
    let w = Sea::new([50, 50], seed.spacing(), seed.law(), |i, j| {
        *seed.at(j, i).unwrap()
    })?;
    let mut base = w.clone();
    base.advance(2560, 1. / 64.)?;
    let p = Plan::new(3, 40., 0.125);
    trial(
        "uniform",
        &w,
        Plan {
            variable: false,
            ..p
        },
        &base,
        false,
    )?;
    trial("midpoint", &w, Plan { flight: false, ..p }, &base, false)?;
    trial("crossing", &w, p, &base, true)?;
    trial(
        "fine",
        &w,
        Plan {
            max_step: 0.0625,
            ..p
        },
        &base,
        false,
    )?;
    trial(
        "finer",
        &w,
        Plan {
            max_step: 0.03125,
            ..p
        },
        &base,
        false,
    )?;
    trial("reschedule", &w, Plan { seed: 830, ..p }, &base, false)?;
    trial("four", &w, Plan { strips: 4, ..p }, &base, false)?;
    let pair = sample()?;
    let mut base = pair.clone();
    base.advance(432, 1. / 12.)?;
    trial(
        "optical_midpoint",
        &pair,
        Plan {
            flight: false,
            ..watch(0.16)
        },
        &base,
        false,
    )?;
    trial("optical", &pair, watch(0.16), &base, true)?;
    trial("optical_fine", &pair, watch(0.10), &base, false)?;
    Ok(())
}

fn run_birth(
    n: usize,
    ramp: f64,
    tilt: f64,
    law: aether_sea::Law,
    other: bool,
    p: Plan,
) -> Check<Outcome> {
    let w = prepare::embryos(n, law, ramp, tilt, other)?;
    if !w.patches().is_empty() || w.budget().wave != 0. {
        return Err("a prepared clock or optical wave was present at birth".into());
    }
    evolve_pair(&w, p)
}

fn evolve_pair(w: &Sea, p: Plan) -> Check<Outcome> {
    Ok(tide::distributed(w, p, &env::current_exe()?)?)
}

// Rotate the actual material of the second cloud, before either core
// exists. Its entire support is separated by exact vacuum. The phase
// and independent rate change are never given to a reader.
fn initial_clouds(ramp: f64, phase: f64, pace: f64) -> Check<Sea> {
    let n = 128;
    let k = prepare::clear();
    let w = prepare::embryos(n, k, ramp, 0.2, true)?;
    if !phase.is_finite() || phase.abs() > 1. {
        return Err("use an initial phase in [-1,1] turns".into());
    }
    let (s, c) = (phase * std::f64::consts::TAU).sin_cos();
    let rotated = Sea::new(w.shape(), w.spacing(), k, |x, y| {
        let mut site = *w.at(x, y).unwrap();
        if y >= n / 2 {
            for v in [&mut site.n, &mut site.p] {
                let [a, b, ..] = *v;
                v[0] = c * a - s * b;
                v[1] = s * a + c * b;
            }
            site.p = site.p.map(|v| v * pace);
        }
        site
    })?;
    Ok(rotated)
}

fn reset_origin(ramp: f64, phase: f64, pace: f64, plan: Plan) -> Check<Outcome> {
    evolve_pair(&initial_clouds(ramp, phase, pace)?, plan)
}

/// The two raw tracks do not include coordinates, schedules, law or
/// time stamps. A reader cannot assume that row i in one matches row
/// i in the other.
pub fn rise(ramp: f64, tilt: bool, phase: f64) -> Check {
    let out = reset_origin(ramp, phase, 1., watch(0.16))?;
    if out.logs.iter().any(|l| l.lost || l.readings.is_empty()) {
        return Err("no uninterrupted local tracks".into());
    }
    radar::dump(&out.logs[0].readings, &out.logs[1].readings, tilt);
    Ok(())
}

pub fn genesis() -> Check {
    println!("case,n,ramp,max_step,tilt,skew,coupling,axial_loss,partner,initial_cores,initial_light,final_cores,y_a,y_b,steps_a,steps_b,samples_a,samples_b,lost_a,lost_b,a_send,b_arrive,a_return,incident,echo,radar_turns,add_to_b,z_send,z_arrive,z_return,z_incident,z_echo,z_radar_turns,z_add_to_b,last_a,last_b,flight");
    let law = prepare::clear();
    for (case, n, g, step, tilt, k) in [
        ("still", 128, 0., 0.16, 0.2, law),
        ("midpoint", 128, 0.3, 0.16, 0.2, law),
        ("forward", 128, 0.3, 0.16, 0.2, law),
        ("reverse", 128, -0.3, 0.16, 0.2, law),
        ("coarse", 96, 0.3, 0.16, 0.2, law),
        ("time", 128, 0.3, 0.10, 0.2, law),
        ("fine", 192, 0.3, 0.10, 0.2, law),
        ("quiet", 128, 0.3, 0.16, 0., law),
        (
            "decoupled",
            128,
            0.3,
            0.16,
            0.2,
            aether_sea::Law {
                coupling: 0.,
                ..law
            },
        ),
        ("both_bright", 128, 0.3, 0.16, 0., prepare::luminous()),
        ("cross_cut", 128, 0.55, 0.16, 0.2, law),
    ] {
        // A control with no second cloud tests whether the supposed
        // echo can occur even in its absence. It never drives a dial.
        for partner in [true, false] {
            if !partner && matches!(case, "quiet" | "decoupled" | "cross_cut") {
                continue;
            }
            let p = Plan {
                flight: case != "midpoint",
                ..watch(step)
            };
            let d = run_birth(n, g, tilt, k, partner, p)?;
            let a = &d.logs[0];
            let b = &d.logs[1];
            let s = chronometer::read(&a.readings, &b.readings)?;
            let z = chronometer::read_tilt(&a.readings, &b.readings)?;
            let mut cores = d.sea.patches();
            cores.sort_by(|u, v| u.centre[1].total_cmp(&v.centre[1]));
            let y = |idx: usize| radar::value(cores.get(idx).map(|c| c.centre[1]));
            let fields = [s, z]
                .into_iter()
                .flat_map(|s| {
                    let e = s.complete();
                    [
                        s.emission.map(|m| m.turn),
                        s.reception.map(|m| m.turn),
                        s.reflection.map(|m| m.turn),
                        s.reception.map(|m| m.level),
                        s.reflection.map(|m| m.level),
                        e.map(|m| m.distance()),
                        e.map(|m| m.correction()),
                    ]
                })
                .map(radar::value)
                .collect::<Vec<_>>();
            println!(
                "{case},{n},{g},{step},{tilt},{},{},{},{partner},0,0,{},{},{},{},{},{},{},{},{},{},{},{},{}",
                k.skew,
                k.coupling,
                k.axial_loss,
                cores.len(),
                y(0),
                y(1),
                a.bulk,
                b.bulk,
                a.readings.len(),
                b.readings.len(),
                a.lost,
                b.lost,
                fields.join(","),radar::value(chronometer::turns(&a.readings)?.last().copied()),radar::value(chronometer::turns(&b.readings)?.last().copied()),p.flight
            );
        }
    }
    Ok(())
}

/// Rephase only one half before running. The lab compares recovered
/// offsets modulo one turn; a dial cannot count turns before its birth.
pub fn origins() -> Check {
    println!("ramp,initial_phase_b,initial_rate_factor_b,seed,channel,phase_a,phase_b,return_a,range,correction,adjusted,phase_residual,last_b");
    for (ramp, seed) in [(0.3, 211), (-0.3, 830)] {
        let mut reference = [0.; 2];
        for (initial, pace) in [
            (0., 1.),
            (0.20, 1.),
            (-0.20, 1.),
            (0.45, 1.),
            (0.20, 0.98),
            (0.20, 1.02),
        ] {
            let w = reset_origin(
                ramp,
                initial,
                pace,
                Plan {
                    seed,
                    ..watch(0.16)
                },
            )?;
            let a = &w.logs[0].readings;
            let b = &w.logs[1].readings;
            let last = chronometer::turns(b)?.last().copied();
            for (j, (name, marks)) in [
                ("light", chronometer::read(a, b)?),
                ("tilt", chronometer::read_tilt(a, b)?),
            ]
            .into_iter()
            .enumerate()
            {
                let m = marks.complete();
                let adjusted = m.map(|e| prepare::wrap(e.correction() + initial, 1.));
                if initial == 0. {
                    reference[j] = adjusted.ok_or("failed reference dial")?;
                }
                let cols = [
                    marks.emission.map(|x| x.turn),
                    marks.reception.map(|x| x.turn),
                    marks.reflection.map(|x| x.turn),
                    m.map(|x| x.distance()),
                    m.map(|x| x.correction()),
                    adjusted,
                    adjusted.map(|x| prepare::wrap(x - reference[j], 1.)),
                    last,
                ]
                .map(radar::value);
                println!("{ramp},{initial},{pace},{seed},{name},{}", cols.join(","));
            }
        }
    }
    Ok(())
}

pub fn clouds(dest: &str, ramp: f64, phase: f64) -> Check {
    tank::publish(&initial_clouds(ramp, phase, 1.)?, dest)
}
fn leg(w: &Sea, span: f64, seed: u64) -> Check<Outcome> {
    evolve_pair(
        w,
        Plan {
            seed,
            span,
            ..watch(0.16)
        },
    )
}

/// Only a newly opened state file crosses the process lifetime. The
/// output file has no connection to the observation stream on stdout.
pub fn pass(input: &str, dest: &str, span: f64, seed: u64) -> Check {
    let w = tank::load(input, true)?;
    let result = leg(&w, span, seed)?;
    tank::save(&result.sea, dest)?;
    if result.logs.iter().any(|l| l.lost) {
        eprintln!("sea: a local track was lost; the field has still advanced");
    }
    radar::dump(&result.logs[0].readings, &result.logs[1].readings, true);
    Ok(())
}

/// Compare a recorder that begins at restart with one that kept its
/// private notes. No worker receives those notes. Each leg launches
/// fresh workers, with a new integration schedule.
pub fn handoff() -> Check {
    println!("cut,second_seed,bytes,holes_at_cut,step_a1,step_b1,step_a2,step_b2,late_a,late_b,late_return,late_adjustment,joined_adjustment,joined_range,field_rms,b_same_mark");
    let w = initial_clouds(0.3, 0., 1.)?;
    let direct = leg(&w, 36., 211)?;
    for cut in [0.5, 2., 5., 12., 18., 24., 30.] {
        let first = leg(&w, cut, 211)?;
        let bytes = first.sea.freeze();
        let bare = Sea::thaw([128, 128], 0.5, prepare::clear(), &bytes)?;
        let mut second = leg(&bare, 36. - cut, 830)?;
        if first.logs.iter().chain(&second.logs).any(|l| l.lost) {
            return Err("ambiguous local clock".into());
        }
        let late = chronometer::read_tilt(&second.logs[0].readings, &second.logs[1].readings)?;
        let mut logs = first.logs;
        let before_b = logs[1].readings.len();
        for (a, b) in logs.iter_mut().zip(&mut second.logs) {
            a.readings.append(&mut b.readings);
        }
        let joined = chronometer::read_tilt(&logs[0].readings, &logs[1].readings)?.complete();
        let clocks = [
            late.emission.map(|m| m.turn),
            late.reception.map(|m| m.turn),
            late.reflection.map(|m| m.turn),
            late.complete().map(|m| m.correction()),
            joined.map(|m| m.correction()),
            joined.map(|m| m.distance()),
        ]
        .map(radar::value);
        let rms = errors(&second.sea, &direct.sea, watch(0.16))[0];
        // Audit only: locate the proposed post-restart peak within
        // the same continuous B record, never across A and B.
        let same = late
            .reception
            .zip(joined)
            .map_or_else(String::new, |(b, full)| {
                ((before_b as f64 + b.sample - full.reception.sample).abs() < 0.5).to_string()
            });
        println!(
            "{cut},830,{},{},{},{},{},{},{},{rms:.10e},{same}",
            bytes.len(),
            bare.patches().len(),
            logs[0].bulk,
            logs[1].bulk,
            second.logs[0].bulk,
            second.logs[1].bulk,
            clocks.join(",")
        );
    }
    Ok(())
}
