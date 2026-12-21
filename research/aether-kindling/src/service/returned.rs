//! A worker can consume light that another line would otherwise receive.
//! This apparatus is distinct from the one-way accounting in services.
use super::*;

#[derive(Clone, Copy, Debug)]
enum Load {
    Quiet,
    Fresh,
    Repeated,
    Idle,
    Missing,
}
impl Load {
    fn name(self) -> &'static str {
        match self {
            Self::Quiet => "quiet",
            Self::Fresh => "fresh",
            Self::Repeated => "repeated",
            Self::Idle => "idle",
            Self::Missing => "missing",
        }
    }
}
#[derive(Default, PartialEq, Debug)]
struct Bin {
    input: [f64; 3],
    emitted: [f64; 3],
    launches: [f64; 3],
    granted: [usize; 3],
    work: [f64; 3],
    collector: [f64; 3],
    removed: f64,
    paid: f64,
    lost: f64,
    error: f64,
}

#[derive(Clone, Copy)]
struct TrialConfig {
    route: Route,
    load: Load,
    coupling: Coupling,
    period: usize,
}

fn exercise(cfg: TrialConfig, real: bool) -> io::Result<Vec<Bin>> {
    let TrialConfig {
        route,
        load,
        coupling,
        period,
    } = cfg;
    let pulse = if route == Route::Forward {
        flash()
    } else {
        twins()
    };
    let initial = sum(&pulse) + (N * 3) as f64 * AMBIENT;
    let mut path = Guides::new(route, FLIGHT, pulse);
    let mut workers = Vec::new();
    for _ in 0..3 {
        workers.push(if real {
            Site::Process(Pipe::configured(false, Some(coupling))?)
        } else {
            Site::Model(Box::new(Worker::coupled(coupling)))
        });
    }
    // The live comparison also pairs every optical word and application
    // reply with a local worker. These copies cannot touch the guides.
    let mut mirrors = real.then(|| std::array::from_fn::<_, 3, _>(|_| Worker::coupled(coupling)));
    let mut rows = Vec::new();
    let mut views = [View::default(); 3];
    let mut removed = 0.;
    let mut paid = 0.;
    let mut waste = 0.;
    for k in 0..DURATION / WIDTH {
        let mut row = Bin::default();
        for j in 0..WIDTH {
            let t = k * WIDTH + j;
            if t == 256 && matches!(load, Load::Missing) {
                workers[0].stop(true)?;
                removed += views[0].total();
                waste += views[0].heat_lost;
            }
            let incident = path.incident();
            let mut rays = NIGHT;
            for i in 0..3 {
                let supply = energy(&incident[i]);
                if matches!(workers[i], Site::Gone) {
                    waste += supply;
                    views[i] = View::default();
                    continue;
                }
                let v = workers[i].expose(&incident[i])?;
                if let Some(ref mut m) = mirrors {
                    assert_eq!(
                        m[i].expose(&incident[i]).words(),
                        v.words(),
                        "unequal live readings at {t} on {i}"
                    );
                }
                views[i] = v;
                rays[i] = v.field;
                row.input[i] += supply;
                row.emitted[i] += v.emitted;
                row.launches[i] += energy(&v.field);
                if (t + 1) % period != 0
                    || matches!(load, Load::Quiet)
                    || (i == 0 && matches!(load, Load::Idle))
                {
                    continue;
                }
                let key = if matches!(load, Load::Repeated) {
                    1
                } else {
                    (t + 1) as u32
                };
                let r = retry(&mut workers[i], key)?;
                if let Some(ref mut m) = mirrors {
                    assert_eq!(m[i].offer(key), r, "different live decision at {t} on {i}");
                }
                if r.state == Status::Insert {
                    assert_eq!(r.result, (key as u64) * (key as u64 + 1) / 2);
                    row.granted[i] += 1;
                    views[i].charge -= coupling.price;
                    paid += coupling.price;
                }
            }
            path.advance_paid(&rays);
        }
        row.work = views.map(|v| v.work);
        row.collector = views.map(|v| v.charge);
        row.removed = removed;
        row.paid = paid;
        row.lost = waste + views.iter().map(|v| v.heat_lost).sum::<f64>();
        let sum = path.contents()
            + views.iter().map(View::total).sum::<f64>()
            + row.lost
            + removed
            + paid;
        row.error = (initial - sum).abs();
        assert!(row.error < 1e-9);
        rows.push(row);
    }
    for w in &mut workers {
        w.stop(false)?;
    }
    Ok(rows)
}
const SCENES: [Load; 5] = [
    Load::Quiet,
    Load::Fresh,
    Load::Repeated,
    Load::Idle,
    Load::Missing,
];

pub fn survey() -> io::Result<()> {
    println!("path,return,fraction,price,period,load,line,grants,incident,radiated,forward,peak,first,last,runs,paid,removed,lost,error");
    for route in [Route::Forward, Route::Comb] {
        for recycle in [false, true] {
            for fraction in [0., 0.125, 0.25, 0.5, 0.75, 1.] {
                for price in [1e-5, 1e-4, 1e-3, 0.005] {
                    for period in [1, 8, 32] {
                        let coupling = Coupling {
                            fraction,
                            price,
                            recycle,
                        };
                        for load in SCENES {
                            let v = exercise(
                                TrialConfig {
                                    route,
                                    coupling,
                                    load,
                                    period,
                                },
                                false,
                            )?;
                            let last = v.last().unwrap();
                            let err = v.iter().map(|r| r.error).fold(0., f64::max);
                            for i in 0..3 {
                                let jobs: usize = v.iter().map(|x| x.granted[i]).sum();
                                let received: f64 = v.iter().map(|x| x.input[i]).sum();
                                let launched: f64 = v.iter().map(|x| x.launches[i]).sum();
                                let rad: f64 = v.iter().map(|x| x.emitted[i]).sum();
                                let mut profile = Episodes::default();
                                // Report raw light on the same scale as
                                // before, irrespective of the tap fraction.
                                for row in &v {
                                    profile.push(TAP * row.emitted[i], FLOOR);
                                }
                                println!("{},{recycle},{fraction},{price},{period},{},{i},{jobs},{received:.12e},{rad:.12e},{launched:.12e},{:.12e},{},{},{},{:.12e},{:.12e},{:.12e},{err:.5e}",route.name(),load.name(),profile.peak,profile.first,profile.last,profile.runs,last.paid,last.removed,last.lost);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn report(native: bool) -> io::Result<()> {
    println!("path,return,fraction,price,period,load,block,line,jobs,incident,radiated,forward,work,collector,paid,lost,removed,error");
    for (route, fraction, price, period) in [
        (Route::Comb, 0.5, 0.001, 1),
        (Route::Forward, 0.5, 0.001, 1),
        (Route::Comb, 0.5, 0.005, 1),
        (Route::Forward, 0.5, 0.005, 1),
    ] {
        for recycle in [false, true] {
            for load in SCENES {
                let coupling = Coupling {
                    fraction,
                    price,
                    recycle,
                };
                let trial = TrialConfig {
                    route,
                    coupling,
                    load,
                    period,
                };
                let v = exercise(trial, false)?;
                if native {
                    assert_eq!(v, exercise(trial, true)?);
                }
                for (k, b) in v.iter().enumerate() {
                    for i in 0..3 {
                        println!("{},{recycle},{fraction},{price},{period},{},{},{i},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",route.name(),load.name(),k+1,b.granted[i],b.input[i],b.emitted[i],b.launches[i],b.work[i],b.collector[i],b.paid,b.lost,b.removed,b.error);
                    }
                }
            }
        }
    }
    Ok(())
}
