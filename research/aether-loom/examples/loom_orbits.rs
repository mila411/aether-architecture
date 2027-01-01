#![forbid(unsafe_code)]
//! Resolve all three surviving single-launch pairs. Test their original
//! intervals, including a controlled fork at the first confirmation.
mod common;
use aether_loom::{
    flight::{Cord, N},
    lab::{date, Balance, RATE, READ},
    probe::{gap, margin},
    reader::{read, Reading},
    shuttle::{middle, selected, stock, Launch, WINDOW},
    Motion, Relief,
};
use common::Run;
use std::fmt::Write;
struct Rows {
    starts: String,
    series: String,
    summary: String,
}
impl Rows {
    fn track(&mut self, tag: &str, mut w: Cord, r: Reading, rate: usize, off: bool) {
        let (a, b) = (r.first.unwrap(), r.second.unwrap());
        let (i, j) = (a.i, b.i);
        let m = Motion::new(1., rate).unwrap();
        let sub = rate / READ;
        let (t, u, v) = (a.t * sub, r.quiet.unwrap() * sub, b.t * sub);
        assert!(t + rate / 4 <= u - rate / 2);
        let mut bal = Balance::new(&w);
        let mut cost = 0.;
        let mut bound = f64::INFINITY;
        let mut old = f64::INFINITY;
        let mut new = f64::INFINITY;
        let mut opposite = f64::INFINITY;
        let mut lost = None;
        let mut loose = None;
        let mut h = 0.;
        let mut gain = 0.;
        let mut absent = false;
        let mut run = 0;
        let mut longest = 0;
        let mut signed = 0;
        for k in 0..=2 * WINDOW * sub {
            if k > 0 {
                if off && (t + 1..=t + rate / 4).contains(&k) {
                    cost += m
                        .measure(
                            &mut w,
                            Some(Relief {
                                at: i,
                                fraction: 1.,
                            }),
                        )
                        .labour;
                } else if (u - rate / 2 + 1..=u).contains(&k) {
                    bound = bound.min(gap(&m, &mut w, 1));
                } else {
                    m.step(&mut w);
                }
            }
            if (t - rate..=t).contains(&k) {
                old = old.min(margin(&w, i, a.side));
            }
            if k >= t {
                let shape = w.bend(i).shape();
                if shape.is_none() {
                    lost.get_or_insert(k - t);
                }
                if shape.is_none_or(|s| s.side != a.side) {
                    loose.get_or_insert(k - t);
                }
            }
            if k == u {
                h = stock(&w, j);
            }
            if k >= u {
                let side = w.bend(j).shape().map_or(0, |s| s.side);
                if side == b.side {
                    run += 1;
                    longest = longest.max(run);
                } else {
                    run = 0;
                }
                if side != 0 {
                    signed += 1;
                }
            }
            if (v - rate..=v).contains(&k) {
                new = new.min(margin(&w, j, b.side));
                opposite = opposite.min(margin(&w, j, -b.side));
            }
            if k == v {
                gain = stock(&w, j) - h;
                absent = w.bend(i).shape().is_none();
            }
            bal.check(&w, cost);
            if rate == RATE && k % sub == 0 && !off {
                let map: String = (0..N)
                    .map(|l| match w.bend(l).shape().map(|z| z.side) {
                        Some(1) => 'p',
                        Some(-1) => 'm',
                        Some(_) => 'u',
                        None => 'o',
                    })
                    .collect();
                writeln!(
                    self.series,
                    "{tag},{},{map},{:.12},{:.12},{:.12},{:.12}",
                    k / sub,
                    w.bend(i).z,
                    w.bend(j).z,
                    stock(&w, i),
                    stock(&w, j)
                )
                .unwrap();
            }
        }
        writeln!(self.summary,"{tag},{rate},{off},{old:.12},{},{},{bound:.12},{new:.12},{opposite:.12},{gain:.12},{absent},{longest},{signed},{cost:.12},{:.6e}",date(loose),date(lost),bal.worst).unwrap();
    }
}
fn main() {
    let run = Run::start();
    let mut rows=Rows{starts:"seed,copy,site,x,y,a,b\n".into(),series:"seed,copy,t,map,old_z,new_z,old_energy,new_energy\n".into(),summary:"seed,copy,rate,off,old_min,loose,lost,bound,new_min,other,gain,absent,longest,signed,work,error\n".into()};
    for seed in [12331, 12393, 12402] {
        if run.small && seed != 12331 {
            continue;
        }
        for (copy, x) in middle::<N>(selected(), seed, 1. / 256., Launch::Both)
            .into_iter()
            .enumerate()
        {
            let w = x.rotated(seed as usize % N);
            let tag = format!("{seed},{copy}");
            for (i, p) in w.0.iter().enumerate() {
                writeln!(
                    rows.starts,
                    "{tag},{i},{:.17e},{:.17e},{:.17e},{:.17e}",
                    p.x, p.y, p.a, p.b
                )
                .unwrap();
            }
            let r = read(w, |_, _, _, _| {});
            for rate in [32, 64, 128, 256] {
                for off in [false, true] {
                    rows.track(&tag, w, r, rate, off);
                }
            }
        }
    }
    run.write("pulses", &rows.starts);
    run.write("orbits", &rows.series);
    run.write("receivers", &rows.summary);
}
