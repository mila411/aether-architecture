//! Two preparations for the interval after the crossed pulse has
//! finished. Only matter and actual motion in the lines survive.
//! New accounts for work start at the cut.
use super::{Bridge, Cargo, Feed, Frame, Installation, Pair, Place, Result, Side, Strip, World};
use aether_selvage::{
    experiment::CARRIAGE,
    law::{dark_twin, Motion},
};
use std::collections::VecDeque;

pub const CUT: f64 = 6.;
const DURATION: f64 = 12.;

#[derive(Clone, Copy, Debug)]
pub struct Comparison {
    pub time: f64,
    pub left: f64,
    pub right: f64,
    pub work: f64,
    pub slide: f64,
    pub returned: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Coast {
    pub initial: Pair,
    pub carried: Pair,
    pub moment: [Pair; 2],
    pub peak: f64,
    pub compatibility: f64,
    pub worst: Comparison,
    /// Earliest possible second arrivals using the initial lengths.
    pub earliest: Pair,
}
fn line(road: &VecDeque<Strip>, step: f64) -> Cargo {
    let mut sum = Cargo::default();
    for p in road {
        sum.update(p.sum(step), Cargo::default())
    }
    sum
}

fn restart(w: &mut World) {
    let f = &mut w.frame;
    let step = w.grid.step();
    let l = f.left.bearing;
    f.left = Place {
        bearing: l,
        ..Place::default()
    };
    f.right = Place {
        bearing: f.right.bearing,
        ..Place::default()
    };
    let (s, c) = l.angle.sin_cos();
    f.left.ledger.travel = [l.plane * c + l.near * s, l.near * c - l.plane * s];
    f.time = 0.;
    f.plus = line(&w.lines.plus, step);
    f.minus = line(&w.lines.minus, step);
    w.initial = f.room(w.rig.material);
    w.steps = 0;
    w.peak = 0.;
    w.compatibility = f.gap();
}
fn invert(road: &mut VecDeque<Strip>) {
    road.make_contiguous().reverse();
    for p in road {
        p.reverse()
    }
}

/// In a stationary copy, the right history starts one quarter later
/// on the target. Its incoming line ends at the earlier left cut.
/// The wave heading left must include the extra quarter from the right.
fn prepare(n: usize, reverse: bool) -> Result<(World, World)> {
    let m = CARRIAGE;
    let rig = Bridge::new(m, 1., Installation::SEPARATE);
    let mut target = World::new(rig, n)?;
    let light = Feed::oblique(0.713)?;
    for _ in 0..target.grid.cells(CUT)? {
        target.advance(&light, false)?;
    }
    if target.frame.left.part != 2 || target.frame.right.part != 2 {
        return Err("an incident front is still on the way");
    }
    let f = target.frame;
    let mut later = target.clone();
    let mut minus = later.lines.minus.clone();
    for _ in 0..n / 4 {
        later.advance(&light, false)?;
        minus.push_back(later.lines.minus.back().unwrap().clone());
    }
    let l = f.left.bearing;
    let r = later.frame.right.bearing;
    let (material, scaled) = dark_twin(
        m,
        Motion {
            stretch: Pair(l.slide, r.slide),
            ..Motion::default()
        },
    )?;
    let mut copy = World::new(Bridge::new(material, 1., rig.meter), n)?;
    copy.frame.left.bearing = l;
    copy.frame.left.bearing.slide = scaled.stretch.0;
    copy.frame.right.bearing = r;
    copy.frame.right.bearing.slide = scaled.stretch.1;
    copy.lines.plus = target.lines.plus.iter().skip(n / 4).cloned().collect();
    copy.lines.minus = minus;
    if copy.lines.plus.len() != n || copy.lines.minus.len() != n {
        return Err("wrong dark section");
    }
    if reverse {
        invert(&mut copy.lines.plus);
        invert(&mut copy.lines.minus);
    }
    restart(&mut target);
    restart(&mut copy);
    Ok((target, copy))
}

fn motion(x: Place, y: Place) -> f64 {
    let mut a = x.bearing;
    a.slide = y.bearing.slide;
    a.delta(y.bearing).sqrt()
}

pub fn coast(
    n: usize,
    reverse: bool,
    relight: bool,
    mut record: impl FnMut(Comparison),
) -> Result<Coast> {
    if !(32..=2048).contains(&n) {
        return Err("unsupported dark run");
    }
    let (mut a, mut b) = prepare(n, reverse)?;
    let mut feed = Feed::empty();
    if relight {
        feed = feed.then(Side::Left, 0.5, 0.5, Pair(0.6, -0.25))?
    }
    let mut history: VecDeque<Frame> = VecDeque::new();
    let initial = Pair(a.initial, b.initial);
    let carried = Pair(b.frame.plus.light, b.frame.minus.light);
    let moment = [b.frame.plus.travel, b.frame.minus.travel];
    let arrivals = |w: &World| {
        0.5 + (w.rig.material.length.0 + w.frame.left.bearing.slide) / (1. - w.rig.material.drift)
    };
    let earliest = Pair(arrivals(&a), arrivals(&b));
    let mut worst = Comparison {
        time: 0.,
        left: 0.,
        right: 0.,
        work: 0.,
        slide: 0.,
        returned: 0.,
    };
    for _ in 0..n / 4 {
        history.push_back(a.frame);
        a.advance(&feed, false)?;
    }
    let initial_right = a.frame.right;
    let steps = b.grid.cells(DURATION)?;
    for j in 0..=steps {
        let x = history.pop_front().unwrap();
        let right = a.frame.right;
        let y = b.frame;
        let u = CARRIAGE.drift;
        let d = Pair(
            x.left.shaft.work,
            right.shaft.work - initial_right.shaft.work,
        ) - y.work();
        let scale = Pair(
            x.left.bearing.slide / (1. + u),
            right.bearing.slide / (1. - u),
        );
        let ret = Pair(
            (1. + u) * x.left.ledger.reflected - y.left.ledger.reflected,
            (1. - u) * (right.ledger.reflected - initial_right.ledger.reflected)
                - y.right.ledger.reflected,
        );
        let v = Comparison {
            time: y.time,
            left: motion(x.left, y.left),
            right: motion(right, y.right),
            work: d.norm2().sqrt(),
            slide: (scale - Pair(y.left.bearing.slide, y.right.bearing.slide))
                .norm2()
                .sqrt(),
            returned: ret.norm2().sqrt(),
        };
        record(v);
        if v.left.max(v.right) > worst.left.max(worst.right) {
            worst.time = v.time;
        }
        worst.left = worst.left.max(v.left);
        worst.right = worst.right.max(v.right);
        worst.work = worst.work.max(v.work);
        worst.slide = worst.slide.max(v.slide);
        worst.returned = worst.returned.max(v.returned);
        if j < steps {
            history.push_back(a.frame);
            a.advance(&feed, false)?;
            b.advance(&feed, true)?;
        }
    }
    let t = a.finish(&feed)?;
    let y = b.finish(&feed)?;
    Ok(Coast {
        initial,
        carried,
        moment,
        peak: t.peak.max(y.peak),
        compatibility: t.compatibility.max(y.compatibility),
        worst,
        earliest,
    })
}
