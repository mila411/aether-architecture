use aether_vigil::{lab::*, *};
use std::f64::consts::TAU;

fn phase(x: Ray, k: usize) -> Ray {
    // Handle the exactly representable quarter turns exactly.
    match k % 16 {
        0 => x,
        4 => x.turn(1.),
        8 => -x,
        12 => x.turn(-1.),
        k => x.turn((TAU * k as f64 / 32.).tan()),
    }
}

/// A second description with no local stepping of signed fields.
/// u[n] is the real tap response apart from exp(i n theta).
pub fn beats() {
    println!("gap,phase16,contacts,positive,negative,episodes,pressure_error,power_error");
    let m = Material {
        twist: 0.,
        ..Material::default()
    };
    let theta = 2. * m.turn.atan();
    let a = (1. - m.inlet).sqrt();
    let b = (1. - m.aperture).sqrt();
    let trace = (a + b) * (1. - m.exchange).sqrt();
    let mut u = [0.; END + 1];
    u[1] = (m.inlet * m.exchange * m.aperture).sqrt();
    for n in 2..=END {
        u[n] = trace * u[n - 1] - a * b * u[n - 2];
    }
    for gap in 0..=96 {
        for k in [0, 1, 4, 8, 12] {
            let mut pe = 0f64;
            let mut ee = 0f64;
            let (r, ..) = run(
                Witness {
                    material: m,
                    ..Witness::default()
                },
                |t| packet(t, 1, gap, H, phase(V, k)),
                END,
                |t, _, out, _, _| {
                    let pred = 2.
                        * u[t]
                        * u[t.saturating_sub(gap)]
                        * (gap as f64 * theta - TAU * (k as f64) / 16.).sin();
                    let Ray(Pair(x, y), Pair(v, w)) = out.tap;
                    pe = pe.max((2. * (v * y - x * w) - pred).abs());
                    ee = ee.max((out.report.energy() - (pred.abs() - FLOOR).max(0.)).abs());
                },
            );
            assert!(pe < 1e-12 && ee < 1e-12);
            println!(
                "{gap},{k},{END},{},{},{},{pe:.5e},{ee:.5e}",
                r.positive, r.negative, r.runs
            );
        }
    }
}

pub fn phase_scan() {
    println!(
        "mode,phase16,gap,case,verdict,first,positive,negative,episodes,plus,minus,peak,error"
    );
    for (mode, joint) in [("joint", true), ("relative", false)] {
        for k in 0..16 {
            for gap in 1..=96 {
                for (name, a, b) in both() {
                    let x = if joint { phase(a, k) } else { a };
                    let (r, b, ..) = run(
                        Witness::default(),
                        |t| packet(t, 1, gap, x, phase(b, k)),
                        END,
                        |_, _, _, _, _| {},
                    );
                    println!(
                        "{mode},{k},{gap},{name},{},{},{},{},{},{:.10e},{:.10e},{:.10e},{:.4e}",
                        r.label(),
                        r.first,
                        r.positive,
                        r.negative,
                        r.runs,
                        r.plus,
                        r.minus,
                        r.peak,
                        b.error
                    );
                }
            }
        }
    }
}

pub fn mechanics() {
    println!("turn_percent,floor_power,case,correct,opposite,both,quiet,multiple,after,on_arrival,max_error");
    // These clocks are material rotation rates in local contacts.
    // They never read a clock and have no common time unit.
    let m = Material::default();
    for speed in [0, 25, 50, 75, 90, 95, 100, 105, 110, 125, 150, 200] {
        for exponent in -5..=5 {
            let material = Material {
                turn: m.turn * speed as f64 / 100.,
                floor: FLOOR * 2f64.powi(exponent),
                ..m
            };
            for (name, x, y) in both() {
                let (
                    mut correct,
                    mut opposite,
                    mut contradictory,
                    mut quiet,
                    mut multiple,
                    mut after,
                    mut on,
                ) = (0, 0, 0, 0, 0, 0, 0);
                let mut e = 0f64;
                for gap in 1..=96 {
                    let (r, b, ..) = run(
                        Witness {
                            material,
                            ..Witness::default()
                        },
                        |t| packet(t, 1, gap, x, y),
                        END,
                        |_, _, _, _, _| {},
                    );
                    match r.label() {
                        "quiet" => quiet += 1,
                        "both" => contradictory += 1,
                        other if other == name => correct += 1,
                        _ => opposite += 1,
                    }
                    multiple += i32::from(r.runs > 1);
                    after += i32::from(r.first > 1 + gap);
                    on += i32::from(r.first == 1 + gap);
                    e = e.max(b.error);
                }
                println!("{speed},{exponent},{name},{correct},{opposite},{contradictory},{quiet},{multiple},{after},{on},{e:.5e}");
            }
        }
    }
}

/// Does a reply consume more energy than was incident at the second inlet
/// encounter? Compare both external and internal budgets from that encounter.
pub fn cost() {
    println!("gap,case,first_scale,second_scale,verdict,first,episodes,old,input2,admitted2,report,after2,left,error");
    for gap in [1, 4, 8, 12, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96] {
        for (name, x, y) in both() {
            for a in [0., 1., 2., 4., 8., 16.] {
                for d in [
                    0.,
                    1. / 64.,
                    1. / 32.,
                    1. / 16.,
                    1. / 8.,
                    1. / 4.,
                    1. / 2.,
                    1.,
                ] {
                    let mut old = 0.;
                    let mut after = 0.;
                    let (r, b, end) = run(
                        Witness::default(),
                        |t| packet(t, 1, gap, x * a, y * d),
                        END,
                        |t, _, out, m, _| {
                            if t == gap {
                                old = m.energy();
                            }
                            if t > gap + 1 {
                                after += out.report.energy();
                            }
                        },
                    );
                    let input = d * d;
                    let admitted = input * Material::default().inlet;
                    println!("{gap},{name},{a},{d},{},{},{},{old:.10e},{input:.10e},{admitted:.10e},{:.10e},{after:.10e},{:.10e},{:.5e}",r.label(),r.first,r.runs,b.report,end.energy(),b.error);
                }
            }
        }
    }
}
