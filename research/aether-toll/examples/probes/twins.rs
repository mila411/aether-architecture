//! Exploratory follow-up. Keep the optical aperture fixed when refining the
//! mechanical solver, then change the aperture in both complete circuits.
use super::{replay_from, timing, Point};
use aether_toll::{
    contact::Motion,
    instrument::{twins, TWIN_HORIZON},
    lab::prepared,
    loopback::End,
    Result,
};

pub(super) fn gather() -> Result<()> {
    println!("n,load,velocity,initial,input,early,seat,first_back,first_side,at_return,late,late_energy,peak,blows,front,die,base,far,spread,live,bound,residual,unequal,return_diff,light_distance,rk_count,rk_time,rk_die,rk_light");
    for n in [64, 128, 256, 512, 1024, 2048, 4096] {
        for (tag, load) in [
            ("matched", 1.),
            ("opposite", 1. / 31.),
            ("weak", 15.),
            ("strong", 31.),
        ] {
            let mut reference = vec![];
            for toward in [true, false] {
                let (mut spec, initial, pulse) = twins(toward);
                spec.end = End::Load(load);
                let mut rays = vec![];
                let mut peak = 0_f64;
                let t = prepared(
                    spec,
                    n,
                    initial,
                    TWIN_HORIZON as f64,
                    &[pulse],
                    |_| true,
                    |time, s| {
                        rays.push([s.incident[0], s.incident[1], s.step.out[0], s.step.out[1]]);
                        if time >= 4. {
                            peak = peak.max(s.step.peak);
                        }
                    },
                )?;
                let (body, road) = t.before_return.unwrap();
                assert_eq!(body, Motion::default());
                if toward {
                    reference = rays.clone();
                }
                let mut unequal = 0;
                let mut later = 0;
                let mut distance = 0.;
                for (j, (a, b)) in rays.iter().zip(&reference).enumerate() {
                    if a.map(f64::to_bits) != b.map(f64::to_bits) {
                        unequal += 1;
                        later += usize::from(j >= 4 * n);
                    }
                    distance +=
                        a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>() / n as f64;
                }
                let fine = replay_from(
                    spec,
                    &[pulse],
                    TWIN_HORIZON,
                    n,
                    Point {
                        x: initial.x,
                        v: initial.v,
                    },
                    65536,
                );
                let times: Vec<_> = t.strikes.iter().map(|e| e.time).collect();
                assert_eq!(times.len(), fine.times.len());
                let field_error = rays
                    .iter()
                    .zip(&fine.reflected)
                    .map(|(r, b)| (r[2] - b).powi(2))
                    .sum::<f64>()
                    / n as f64;
                let new = t.strikes.iter().find(|e| e.time >= 4.);
                let number = |t: Option<f64>| {
                    t.map(|x| format!("{x:.12}"))
                        .unwrap_or_else(|| "-".to_string())
                };
                let b = &t.book;
                println!("{n},{tag},{},{:.12},{:.12},{},{:.12},{:.12},{:.12},{road:.12},{},{:.12},{peak:.12},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{:.5e},{unequal},{later},{distance:.12e},{},{:.5e},{:.5e},{:.5e}",
                    initial.v,t.initial,b.input,number(times.first().copied().filter(|&a|a<4.)),
                    t.seats[0].time,rays[0][2],rays[0][3],number(new.map(|e|e.time)),
                    new.map_or(0.,|e|e.energy),times.len(),b.out,b.die,b.seat,b.far,b.spread,
                    t.live(),t.bounded(spec.law),t.residual(),fine.times.len(),
                    timing(&times,&fine.times),(fine.die-b.die).abs(),field_error.sqrt());
            }
        }
    }
    Ok(())
}
