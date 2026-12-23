use super::{date, load::clipped};
use aether_ebb::{mill, Arc, Field, Meter};

// Contact experiment without a component list in the medium. Supply
// only the graph that remains after constructing the launch.
fn train(widths: &[f64], heights: &[f64]) -> Field {
    assert_eq!(widths.len(), heights.len());
    let v = widths
        .iter()
        .zip(heights)
        .flat_map(|(&w, &a)| {
            [
                Arc {
                    width: w / 4.,
                    start: 0.,
                    finish: a,
                },
                Arc {
                    width: w / 2.,
                    start: a,
                    finish: -a,
                },
                Arc {
                    width: w / 4.,
                    start: -a,
                    finish: 0.,
                },
            ]
        })
        .collect();
    Field::new(v).unwrap()
}

pub fn order() {
    println!("drawing,parts,stress,energy,first_fold,clipped,work,heat,first_yield,last_yield,ticks,jobs");
    let mut inputs = vec![];
    for n in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024] {
        inputs.push(("equal", n, train(&vec![6. / n as f64; n], &vec![1.; n])));
    }
    let w = [0.5, 2., 1., 2.5];
    inputs.push(("unequal", 4, train(&w, &[1.; 4])));
    inputs.push(("mixed", 4, train(&w, &[0.5, 1.25, 1.5, 0.75])));
    inputs.push((
        "permuted",
        4,
        train(&[2.5, 2., 0.5, 1.], &[0.75, 1.25, 0.5, 1.5]),
    ));
    for (key, n, u) in inputs {
        let m = Meter::default().run(u.clone(), |_| Ok(())).unwrap();
        let jobs = Meter {
            clock_share: 0.,
            ..Meter::default()
        }
        .run(u.clone(), |_| Ok(()))
        .unwrap();
        for g in [0.5, 1., 1.5, 2., 2.25, 3.] {
            let z = mill(u.clone(), g, |_| {}).unwrap();
            println!(
                "{key},{n},{g},{},{},{},{},{},{},{},{},{}",
                u.energy(),
                u.flight().unwrap().duration().unwrap(),
                clipped(&u, g),
                z.work,
                z.heat,
                date(z.first),
                date(z.last),
                m.ticks,
                jobs.work
            );
        }
    }
}
pub fn ripple() {
    println!("repetitions,height,energy,first,shocks,power,first_yield,work");
    for k in 0..=5 {
        let n = 4usize.pow(k);
        let a = 2f64.powi(-(k as i32));
        let u = train(&vec![6. / n as f64; n], &vec![a; n]);
        let f = u.flight().unwrap();
        let v = f.next().unwrap().unwrap();
        let power = v
            .flight()
            .unwrap()
            .fluxes()
            .iter()
            .map(|p| p.power(0.))
            .sum::<f64>();
        let y = mill(u.clone(), 0.25, |_| {}).unwrap();
        println!(
            "{n},{a},{},{},{},{power},{},{}",
            u.energy(),
            f.duration().unwrap(),
            v.shocks(),
            date(y.first),
            y.work
        );
    }
}
pub fn controls() {
    println!("representation,cut,reflect,drift,knots,arcs,focus,first_receipt,ticks,jobs,work");
    let base = [1., -2., 0., 1., 3., -1., 0., -2.];
    for (rep, refine) in [("one", 1), ("split", 1), ("cancel", 1), ("knots", 8)] {
        for cut in 0..8 {
            for reflect in [false, true] {
                for drift in [-2., 0., 4.] {
                    let source = |i: usize| {
                        let mut x = if reflect {
                            -base[(cut + 8 - i % 8) % 8]
                        } else {
                            base[(cut + i) % 8]
                        };
                        x = match rep {
                            "split" => x / 2. + x / 4. + x / 4.,
                            "cancel" => (x + 16.) - 16.,
                            _ => x,
                        };
                        x + drift
                    };
                    let launch = (0..8 * refine)
                        .map(|j| {
                            let i = j / refine;
                            source(i)
                                + (source(i + 1) - source(i))
                                    * ((j % refine) as f64 / refine as f64)
                        })
                        .collect::<Vec<_>>();
                    let u = Field::through(6., &launch).unwrap();
                    let mut start = None;
                    let m = Meter::default()
                        .run(u.clone(), |p| {
                            start.get_or_insert(p.at);
                            Ok(())
                        })
                        .unwrap();
                    let y = mill(u.clone(), 1.5, |_| {}).unwrap();
                    println!(
                        "{rep},{cut},{},{drift},{},{},{},{},{},{},{}",
                        u8::from(reflect),
                        launch.len(),
                        u.parts().len(),
                        u.flight().unwrap().duration().unwrap(),
                        date(start),
                        m.ticks,
                        m.work,
                        y.work
                    );
                }
            }
        }
    }
}
pub fn visits() {
    println!("stage,time,arcs,shocks,energy,rate,next,loss");
    let mut u = Field::through(6., &[1., -2., 0., 1., 3., -1., 0., -2.]).unwrap();
    let (mut now, mut stage) = (0., 0);
    loop {
        let f = u.flight().unwrap();
        let power = f.fluxes().iter().map(|p| p.power(0.)).sum::<f64>();
        let loss = (0..f.fluxes().len()).map(|j| f.capacity(j)).sum::<f64>();
        println!(
            "{stage},{now},{},{},{},{power},{},{loss}",
            u.parts().len(),
            u.shocks(),
            u.energy(),
            date(f.duration().map(|dt| now + dt))
        );
        let Some(v) = f.next().unwrap() else { break };
        now += f.duration().unwrap();
        stage += 1;
        u = v;
    }
}
