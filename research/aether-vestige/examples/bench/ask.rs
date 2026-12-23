use super::*;
use aether_vestige::shutter::{Delay, Shutter};

fn code(c: &Meeting, gain: f64) -> Option<i64> {
    c.flash()
        .map(|f| i64::from(f.port) * (gain * f.work).round() as i64)
}

pub fn ask() {
    println!("rate,route,where,range,lag,first_shut,closures,first_in,first_work,first_4096,first_65536,first_1048576,versus_advance,advance_4096,advance_1048576,turn,late,late_work,work_44,absorbed,spent,flying,final,start,error");
    let m = mat(1. / 64.);
    for p in [-2., -1.999, -2.001] {
        let seed = Rotor { p, ..start() };
        let bare = watch(
            &mut World::uniform(
                Bonds {
                    width: WIDTH,
                    depth: 1,
                    wiring: Wiring::Ring,
                },
                m,
                seed,
            ),
            VIEW,
        );
        for where_ in ["one", "column", "everywhere"] {
            for (range, cap) in [("any", f64::INFINITY), ("small", 1. / 64.)] {
                for (lag, delay) in [(0, Delay::Now), (1, Delay::One)] {
                    let mut other = vec![];
                    for wire in [Wiring::Advance, Wiring::Ring, Wiring::Reciprocal] {
                        let mut w = World::uniform(Bonds::stack(wire), m, seed);
                        let initial = w.energy();
                        let mounts = (0..w.motion().len())
                            .map(|i| match where_ {
                                "one" => i == 0,
                                "column" => i % WIDTH == 0,
                                _ => true,
                            })
                            .collect();
                        let mut load = Shutter::new(mounts, delay, cap);
                        let mut record = vec![];
                        let mut spent = 0.;
                        let mut absorbed = 0.;
                        let mut closures = 0;
                        let mut first_shut = None;
                        let mut error = 0.0f64;
                        for t in 0..VIEW {
                            let a = load.step(&mut w, |i, h, shut| {
                                if i == 0 {
                                    record.push(h);
                                    if shut {
                                        first_shut.get_or_insert(t);
                                    }
                                }
                            });
                            absorbed += a.collected;
                            spent += a.spent;
                            closures += a.closures;
                            error = error.max(
                                (w.energy() + load.in_flight() + absorbed + spent - initial).abs(),
                            );
                        }
                        assert!(error < 2e-10);
                        if wire == Wiring::Advance {
                            other = record.clone();
                        }
                        if where_ != "one" {
                            assert_eq!(other, record);
                        }
                        let diff = |b: &[Meeting], gain: f64| {
                            first(&record, b, |x, y| {
                                if gain == 0. {
                                    x.flash() == y.flash()
                                } else {
                                    code(x, gain) == code(y, gain)
                                }
                            })
                        };
                        println!("{p},{},{where_},{range},{lag},{},{closures},{},{},{},{},{},{},{},{},{},{},{},{},{absorbed},{spent},{},{},{initial},{error}",
                            route(wire),index(first_shut),first(&record,&bare,|x,y|light(x.rays,y.rays)),
                            diff(&bare,0.),diff(&bare,4096.),diff(&bare,65536.),diff(&bare,1048576.),
                            diff(&other,0.),diff(&other,4096.),diff(&other,1048576.),
                            turn(m.law,&record,WIDTH),ready(&record,WIDTH),total(&record[WIDTH..]),record[44].paid,load.in_flight(),w.energy());
                    }
                }
            }
        }
    }
}
