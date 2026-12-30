#![forbid(unsafe_code)]
//! Pair each detector with its free copy and exchange their
//! C-to-B waves for the whole run. Record both signed transfers.
#[path = "book/files.rs"]
mod files;
use aether_stylus::{
    bench::History,
    circuit::{fresh, grid, Circuit, Log, Road},
};
use std::fmt::Write;
fn main() {
    let (dir, sample) = files::output();
    let v = fresh(History::Bare).unwrap().0.speed;
    let mut s = String::from(
        "road,id,sent,x,g,d,x_again,g_first,d_first,free_x,free_g,free_d,energy,impulse,dE,dP\n",
    );
    for road in [Road::Level, Road::Round] {
        for id in 1..=3584 {
            if sample && ![3327, 99].contains(&id) {
                continue;
            }
            let m = grid(id).unwrap();
            let mut w = [m, m.free()]
                .map(|a| Circuit::new(road, a.reader(road.tap(), 0.), 4, v, false).unwrap());
            let mut l = w.each_ref().map(Log::begin);
            let mut t = 0;
            for i in 1..=256 * 48 {
                let r = Circuit::cross(&mut w).unwrap();
                for k in 0..2 {
                    l[k].tick(i, &w[k], &r[k]);
                }
                if t == 0 && r[0].c.sent[1] != r[1].c.sent[1] {
                    t = i
                }
            }
            for (a, b) in l.iter_mut().zip(&w) {
                a.finish(b).unwrap()
            }
            let [a, b] = l;
            assert_eq!([a.cost[3], a.cost[4]], [-b.cost[3], -b.cost[4]]);
            let x = a.c.end;
            let y = b.c.end;
            writeln!(
                s,
                "{},{id},{t},{:e},{:e},{:e},{},{},{},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",
                road.name(),
                x.y[0],
                x.gap(),
                x.y[2],
                a.c.x.again,
                a.c.g.first,
                a.c.d.first,
                y.y[0],
                y.gap(),
                y.y[2],
                a.cost[3],
                a.cost[4],
                a.errors[0] + b.errors[0],
                a.errors[1] + b.errors[1]
            )
            .unwrap()
        }
    }
    files::save(&dir, "exchange", s)
}
