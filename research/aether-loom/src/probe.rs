//! A stronger check on the hiatus. During each drift both x and y
//! are linear. A bound on 4a³ + 27b² covers the whole drift, including
//! the negative stages. Neither slope changes during a kick.
use crate::{
    cross::{Pair, GAP},
    lab::{advance, Ring, READ},
    recoil::Source,
    Line, Motion,
};

fn lower_abs(a: f64, b: f64) -> f64 {
    if a * b <= 0. {
        0.
    } else {
        a.abs().min(b.abs())
    }
}
pub fn bound<const L: usize>(start: &Line<L>, end: &Line<L>) -> f64 {
    let mut lower = f64::INFINITY;
    for i in 0..L {
        let j = (i + L - 1) % L;
        let coords = |v: &Line<L>| {
            let (a, b) = (v.0[j], v.0[i]);
            (a.x + b.x, a.x - b.x, 0.5 * (a.y + b.y))
        };
        let ((s, u, d), (t, v, e)) = (coords(start), coords(end));
        let lo = lower_abs(d, e);
        let a = 2. + s.min(t) + 3. * lo * lo;
        let b = lo * lower_abs(u, v);
        lower = lower.min(4. * a.powi(3) + 27. * b * b);
    }
    lower
}
pub fn gap<const L: usize>(m: &Motion, w: &mut Line<L>, steps: usize) -> f64 {
    let mut low = f64::INFINITY;
    for _ in 0..steps {
        m.inspect(w, |a, b| low = low.min(bound(a, b)));
    }
    low
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Strength {
    pub bound: f64,
    pub previous: f64,
    pub after: f64,
    pub absent: bool,
    pub distinct: f64,
    pub receiver: f64,
}
pub fn margin<const L: usize>(w: &Line<L>, i: usize, side: i8) -> f64 {
    let Some(s) = w.bend(i).shape() else {
        return -1.;
    };
    if s.side != side {
        -1.
    } else {
        s.reserve
    }
}
fn interval(m: &Motion, w: &mut Ring, n: usize, i: usize, c: i8) -> f64 {
    let mut low = margin(w, i, c);
    for _ in 0..n {
        m.step(w);
        low = low.min(margin(w, i, c));
    }
    low
}
/// Refine both histories from the same settings. Test the first joint
/// hiatus and the two specified holding windows, without retiming.
pub fn check(s: Source<16>, p: Pair, speed: f64, rate: usize) -> Option<Strength> {
    let t = p.quiet?;
    let to = p.meet[1]?;
    if to.ties != 1 {
        return None;
    }
    let m = Motion::new(speed, rate).unwrap();
    let old = s.first;
    let mut x = s.state;
    let mut y = x.partner(old.i)?;
    let mut prior = f64::INFINITY;
    for mut copy in [x, y] {
        let sign = copy.bend(old.i).shape()?.side;
        copy.reverse();
        prior = prior.min(interval(&m, &mut copy, rate, old.i, sign));
    }
    let sub = rate / READ;
    let mut bottleneck = f64::INFINITY;
    for w in [&mut x, &mut y] {
        advance(&m, w, (t - GAP) * sub);
        bottleneck = bottleneck.min(gap(&m, w, GAP * sub));
    }
    let distinct = x.difference(&y);
    let receiver = (x.bend(to.i).z - y.bend(to.i).z).abs();
    for w in [&mut x, &mut y] {
        advance(&m, w, (to.t - READ - t) * sub);
    }
    let after = interval(&m, &mut x, rate, to.i, to.a).min(interval(&m, &mut y, rate, to.i, to.b));
    let absent = [x, y].iter().all(|w| w.bend(old.i).shape().is_none());
    Some(Strength {
        bound: bottleneck,
        previous: prior,
        after,
        absent,
        distinct,
        receiver,
    })
}
