use super::*;
use aether_selvage::{
    arc::{trial, wind},
    experiment::CARRIAGE,
    law::dark_twin,
    solver::{coast, Curve, Sampling},
};

fn row(id: &str, target: f64, camera: Curve) {
    let movie = camera.expose(id, target).unwrap();
    let actual = if matches!(id, "twin" | "replay") {
        0.
    } else {
        target
    };
    let policy = match camera.sampling {
        Sampling::All => "all",
        Sampling::Gaps => "gaps",
        Sampling::Motion => "motion",
    };
    print!(
        "{id},{target},{actual},{policy},{},{},{},{}",
        camera.n,
        camera.decimals,
        camera.span,
        movie.len()
    );
    match trial(&movie) {
        None => println!(",unresolved,NA,NA,NA,NA,NA,NA"),
        Some(r) => {
            let (status, answer) = if r.accepted() {
                (
                    "read",
                    format!("{:.9},{:.9},{:.9}", r.drift, r.mobility.0, r.mobility.1),
                )
            } else {
                ("residual", "NA,NA,NA".to_owned())
            };
            println!(
                ",{status},{},{:.8e},{:.8e},{answer}",
                r.used, r.independence, r.residual
            );
        }
    }
}

pub fn arcs(old: bool) {
    println!("rig,target,actual,policy,n,digits,cut,samples,status,used,independence,residual,estimate,m_b,m_c");
    for sampling in [Sampling::All, Sampling::Gaps, Sampling::Motion] {
        let camera = Curve {
            sampling,
            ..Curve::default()
        };
        if old {
            for id in ["closed", "closed-minus", "level", "reversed", "clipped"] {
                for j in -3..=3 {
                    row(id, j as f64 / 8., Curve { span: 16, ..camera });
                }
            }
            continue;
        }
        for id in ["moving", "replay"] {
            for j in -3..=3_i32 {
                let u = j as f64 / 8.;
                row(id, u, camera);
                if j.abs() == 3 {
                    row(id, u, Curve { span: 8, ..camera })
                }
            }
            for decimals in [10, 12, 14] {
                row(id, 0.25, Curve { decimals, ..camera });
            }
        }
        for id in ["moving", "replay", "twin", "taper", "ramp", "crossed"] {
            for n in [128, 256, 512, 1024] {
                if n == 1024 && matches!(id, "moving" | "replay") {
                    continue;
                }
                row(id, 0.25, Curve { n, ..camera });
            }
        }
    }
}

// A separately prepared, equal-dose pulse. It is excluded from the
// dark reader and has its own measured longitudinal excursion.
fn calibration(m: Material) -> Pair {
    let l = Source::calibration(512, 1., 0., 0.).unwrap();
    let f = observe(&l, m, 8., 512, |_| {}).unwrap().end;
    let Pair(b, c) = f.launch(m);
    assert!(b > 1. && c > 1. && f.ledger.reflected.sum() < 1e-18);
    f.motion.stretch
}

const RULERS: [(f64, f64); 11] = [
    (0.36, 1.),
    (0.5, 1.),
    (0.6, 1.),
    (0.75, 1.),
    (1., 1.),
    (1.25, 1.),
    (5. / 3., 1.),
    (2., 1.),
    (0.5, 0.5),
    (2., 2.),
    (1., 5. / 3.),
];

pub fn rulers() {
    println!("rig,actual,scale_b,scale_c,predicted,estimate,m_b,m_c,residual,bright_b,bright_c,calibrated");
    for id in ["moving", "replay"] {
        let m = if id == "moving" {
            CARRIAGE
        } else {
            aether_selvage::solver::compose(CARRIAGE, 0.713, 1024)
                .unwrap()
                .0
        };
        let Pair(x, y) = calibration(m);
        for (b, c) in RULERS {
            let camera = Curve {
                scale: Pair(b, c),
                ..Curve::default()
            };
            let v = m.drift;
            let ratio = (1. + v) / (1. - v) * b / c;
            let predicted = (ratio - 1.) / (ratio + 1.);
            let q = wind(&camera.expose(id, 0.25).unwrap());
            let (bright_b, bright_c) = (x * b, y * c);
            let estimate = if let Some(w) = q {
                let r = (1. + w.drift) / (1. - w.drift);
                let corrected = (r * (bright_b / w.mobility.0) / (bright_c / w.mobility.1)).sqrt();
                let speed = (corrected - 1.) / (corrected + 1.);
                format!(
                    "{:.9},{:.9},{:.9},{:.8e},{bright_b:.9},{bright_c:.9},{speed:.9}",
                    w.drift, w.mobility.0, w.mobility.1, w.residual
                )
            } else {
                format!("NA,NA,NA,NA,{bright_b:.9},{bright_c:.9},NA")
            };
            println!("{id},{v},{b:.12},{c:.12},{predicted:.9},{estimate}");
        }
    }
}

// Two new initial value problems. After the initial states have been
// prepared neither can inspect the other's trajectory or light.
pub fn coasting() {
    println!("target,n,start,frames,pose_gap,work_rate_gap,light_gap,delay_gap,receiver_gap,stretch_gap,scaled_gap,top_speed,still_speed");
    for target in [-0.375, -0.25, -0.125, 0.125, 0.25, 0.375] {
        for n in [128, 256, 512, 1024] {
            let m = Material {
                drift: target,
                ..CARRIAGE
            };
            let l = Source::calibration(512, 1., 0., 0.713).unwrap();
            let mut initial = None;
            observe(&l, m, 6., n, |f| {
                let Pair(b, c) = f.launch(m);
                if initial.is_none() && b.min(c) > 1.01 {
                    initial = Some(f)
                }
            })
            .unwrap();
            let f = initial.unwrap();
            let (s, start) = dark_twin(m, f.motion).unwrap();
            let mut original = Vec::new();
            coast(m, f.motion, n, |x| original.push(x)).unwrap();
            let mut samples = original.into_iter();
            let mut maxima = [0f64; 9];
            coast(s, start, n, |b| {
                let a = samples.next().unwrap();
                let x = a.meet(m, [Pair::ZERO; 2]).unwrap();
                let y = b.meet(s, [Pair::ZERO; 2]).unwrap();
                let coord = |p: Pair, i| if i == 0 { p.0 } else { p.1 };
                let length = |p: Pair| p.norm2().sqrt();
                for (i, u) in [(0, m.drift), (1, -m.drift)] {
                    let g = 1. + u;
                    let d = coord(a.stretch, i);
                    let e = coord(b.stretch, i);
                    let differences = [
                        length(a.x[i] - b.x[i])
                            .max(length(a.angle - b.angle))
                            .max(length(a.rate - b.rate)),
                        (coord(x.flux.loads, i) - coord(y.flux.loads, i)).abs(),
                        length(x.return_wave[i] - y.return_wave[i]),
                        ((coord(m.length, i) + d) / g - (coord(s.length, i) + e)).abs(),
                        length(x.return_wave[i] * g - y.return_wave[i]),
                        (d - e).abs(),
                        (d / g - e).abs(),
                        (u + coord(x.change.stretch, i)).abs(),
                        coord(y.change.stretch, i).abs(),
                    ];
                    for (hi, val) in maxima.iter_mut().zip(differences) {
                        *hi = hi.max(val)
                    }
                    assert!(length(x.outgoing[i] - y.outgoing[i]) < 1e-10);
                }
            })
            .unwrap();
            assert!(samples.next().is_none());
            print!("{target},{n},{:.9},{}", f.time, n + 1);
            for x in maxima {
                print!(",{x:.8e}")
            }
            println!();
        }
    }
}

// The two uses of the ruler are separate preparations. A zero knee
// denotes a constant scale applied before rounding by the camera.
// For a positive knee only the first span of the recorded B ruler
// is regraduated, after rounding. Neither model sees the settings.
fn exposure(id: &str, target: f64, camera: Curve, gain: f64, knee: f64) {
    let policy = match camera.sampling {
        Sampling::All => "all",
        Sampling::Gaps => "gaps",
        Sampling::Motion => "motion",
    };
    let actual = if matches!(id, "replay" | "twin") {
        0.
    } else {
        target
    };
    let mut v = camera.expose(id, target).unwrap();
    if knee > 0. {
        for p in &mut v {
            *p = p.graduated(gain, knee).unwrap()
        }
    }
    let gain = if knee > 0. { gain } else { camera.scale.0 };
    let dark = wind(&v);
    print!(
        "{id},{target},{actual},{policy},{},{gain:.12},{:.12},{knee},{}",
        camera.span,
        camera.scale.1,
        num(dark.map(|w| w.drift))
    );
    match aether_selvage::arc::overlap(&v) {
        None => println!(
            ",NA,NA,NA,NA,NA,{}",
            if dark.is_some() { "unlit" } else { "no-fit" }
        ),
        Some(q) => println!(
            ",{},{:.10},{:.10},{:.10},{:.8e},{}",
            q.samples,
            q.low,
            q.median,
            q.high,
            q.high - q.low,
            if q.accepted() { "read" } else { "rejected" }
        ),
    }
}

pub fn overlap() {
    println!(
        "rig,target,actual,policy,cut,scale_b,scale_c,knee,dark,lit,low,median,high,spread,status"
    );
    let default = Curve::default();
    for id in ["moving", "replay"] {
        for (b, c) in RULERS {
            exposure(
                id,
                0.25,
                Curve {
                    scale: Pair(b, c),
                    ..default
                },
                1.,
                0.,
            );
        }
        let knees = if id == "moving" {
            [0.1, 0.5, 1., 1.4]
        } else {
            [0.0002, 0.001, 0.002, 0.004]
        };
        for knee in knees {
            for gain in [0.6, 0.95, 0.99, 1., 1.1, 5. / 3.] {
                exposure(id, 0.25, default, gain, knee);
            }
        }
        for j in -3..=3_i32 {
            if j != 2 {
                exposure(
                    id,
                    j as f64 / 8.,
                    Curve {
                        span: if j.abs() == 3 { 8 } else { 5 },
                        ..default
                    },
                    1.,
                    0.,
                )
            }
        }
    }
    for id in [
        "crossed",
        "twin",
        "ramp",
        "taper",
        "closed",
        "closed-minus",
        "clipped",
        "level",
        "reversed",
    ] {
        let span = if matches!(id, "crossed" | "twin" | "ramp" | "taper") {
            5
        } else {
            16
        };
        for b in [0.36, 1., 5. / 3.] {
            exposure(
                id,
                0.25,
                Curve {
                    sampling: Sampling::Gaps,
                    scale: Pair(b, 1.),
                    span,
                    ..default
                },
                1.,
                0.,
            );
        }
    }
}
