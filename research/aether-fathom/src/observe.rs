//! All of these operations work on the outside of a line.
use super::*;
use std::f64::consts::TAU;

pub fn well(q: f64) -> i32 {
    assert!(q.is_finite());
    ((q + PI) / TAU).floor() as i32
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Ridge {
    /// Signed maximum by absolute value, including when there is no island.
    pub peak: f64,
    pub place: f64,
    pub islands: usize,
    /// Width of the widest connected interval in a non-central well.
    pub width: f64,
}
pub fn ridge(a: &Line) -> Ridge {
    let mut r = Ridge::default();
    let mut prior = 0;
    let mut start = 0;
    for (i, v) in a.sites.iter().enumerate() {
        if v.q.abs() > r.peak.abs() {
            r.peak = v.q;
            r.place = a.x(i)
        }
        let region = well(v.q);
        if region != prior {
            if prior != 0 {
                r.width = r.width.max((i - start) as f64 * a.law().h)
            }
            if region != 0 {
                r.islands += 1;
                start = i
            }
            prior = region;
        }
    }
    r
}

#[derive(Clone, Copy, Debug)]
pub struct Episode {
    pub begin: usize,
    /// Exclusive. A trace that ends inside an episode right-censors this value.
    pub end: usize,
    pub crown: usize,
    pub r: Ridge,
    pub most: usize,
}
/// Call with consecutive steps starting at zero.
pub fn record(list: &mut Vec<Episode>, t: usize, r: Ridge) {
    if r.islands == 0 {
        return;
    }
    if let Some(e) = list.last_mut() {
        if e.end == t {
            e.end += 1;
            e.most = e.most.max(r.islands);
            if e.r.peak.abs() < r.peak.abs() {
                e.crown = t;
                e.r = r;
            }
            return;
        }
    }
    list.push(Episode {
        begin: t,
        end: t + 1,
        crown: t,
        r,
        most: r.islands,
    })
}
