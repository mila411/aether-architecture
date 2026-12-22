use super::*;
use aether_fathom::lamp::*;

pub fn calibration() {
    near(false)
}
fn near(fit: bool) {
    if fit {
        println!("lane,work,offset,delay,changes,intercept,pitch,u,v,mean,max");
    } else {
        println!(
            "lane,work,offset,delay,site,count,step,sign,rate,gradient,second,second_sign,peak"
        );
    }
    let l = Law::new(0.1);
    let mut lane = 0;
    for budget in [7., 7.5] {
        for offset in [1.5, 2., 2.5] {
            for delay in [1., 1.5, 2.] {
                let src = Source::new(budget, offset, delay);
                let (mut a, start, _) = src.start(l, 1120);
                let mut all = vec![vec![]; 81];
                let mut peaks = vec![0_f64; 81];
                let mut prior = vec![Sample::default(); 81];
                for t in start..=ticks(l, 100.) {
                    for (i, events) in all.iter_mut().enumerate() {
                        let s = Sample::at(&a, a.origin() + i + 70);
                        peaks[i] = peaks[i].max(s.q.abs());
                        if s.entered(prior[i]) {
                            events.push((t, s.threshold(prior[i])))
                        }
                        prior[i] = s;
                    }
                    a.step();
                }
                if fit {
                    fit_lane(lane, src, &all);
                } else {
                    for (i, events) in all.iter().enumerate() {
                        let hit = |k: usize| {
                            events.get(k).map_or((-1, 0, 0., 0.), |(t, v)| {
                                (*t as i64, v.q.signum() as i32, v.rate, v.difference / l.h)
                            })
                        };
                        let (t, s, p, d) = hit(0);
                        let (b, r, _, _) = hit(1);
                        println!(
                            "{lane},{budget},{offset},{delay},{},{},{t},{s},{p},{d},{b},{r},{}",
                            i + 70,
                            events.len(),
                            peaks[i]
                        );
                    }
                }
                lane += 1;
            }
        }
    }
}

/// Four-column least-squares fit on the near observations only.
pub(super) fn regress(rows: &[[f64; 5]]) -> [f64; 4] {
    let mut m = [[0.; 5]; 4];
    for row in rows {
        for (i, line) in m.iter_mut().enumerate() {
            for (target, v) in line.iter_mut().zip(row) {
                *target += row[i] * v;
            }
        }
    }
    for k in 0..4 {
        let p = m[k][k];
        assert!(p.abs() > 1e-8);
        for v in &mut m[k] {
            *v /= p
        }
        let pivot = m[k];
        for (i, r) in m.iter_mut().enumerate() {
            if i != k {
                let z = r[k];
                for (a, b) in r.iter_mut().zip(pivot) {
                    *a -= z * b
                }
            }
        }
    }
    m.map(|r| r[4])
}
fn fit_lane(lane: usize, src: Source, events: &[Vec<(usize, Sample)>]) {
    let mut band = 0.;
    let mut last = 0.;
    let mut rows = vec![];
    for (i, trace) in events.iter().enumerate() {
        let s = trace[0].1;
        let face = s.q.signum();
        let angle = (-10. * face * s.difference).atan2(face * s.rate);
        if i > 0 && last != face {
            band += 1.;
        }
        last = face;
        rows.push([1., band, angle, angle * angle, (70 + i) as f64 / 10.]);
    }
    let [intercept, p, u, v] = regress(&rows);
    let (mut avg, mut worst) = (0., 0_f64);
    for [_, k, a, b, x] in rows {
        let err = (intercept + k * p + a * u + b * v - x).abs();
        avg += err;
        worst = worst.max(err);
    }
    println!(
        "{lane},{},{},{},{band},{intercept},{p},{u},{v},{},{worst}",
        src.work,
        src.offset,
        src.delay,
        avg / events.len() as f64
    );
}
pub fn fit() {
    near(true)
}
