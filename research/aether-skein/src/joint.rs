//! Two different outputs. The laboratory can ask about displacement.
//! A loaded receiver also spends work when it slides. Neither test
//! modifies the state. A slide is part of the original contact law.
use crate::{
    lab::Score,
    press::Press,
    probe::{Cost, Keep},
    Chamber, Result, B,
};

pub fn prepare(
    a: i8,
    c: i8,
    q: usize,
    law: &str,
    limit: f64,
    time: usize,
) -> Result<(Chamber, Score)> {
    loaded(a, c, q, law, limit, 1., time)
}
pub fn loaded(
    a: i8,
    c: i8,
    q: usize,
    law: &str,
    limit: f64,
    mass: f64,
    time: usize,
) -> Result<(Chamber, Score)> {
    Press {
        mass,
        limit,
        faster: 15.,
        weaker: 3.,
    }
    .write(q, law, [a, c], time)
}
pub struct Read {
    pub cost: Cost,
    pub book: Score,
    pub slide: Option<usize>,
    pub slide_work: f64,
    pub peak: f64,
    pub after: Chamber,
}
pub fn read(w: &Chamber, keep: Keep, speed: f64, time: usize) -> Result<Read> {
    let (mut after, cost) = w.probe(keep, speed)?;
    let unit = after.h().recip() as usize;
    let mut book = Score::new(&after);
    let mut slide = None;
    let mut slide_work = 0.;
    let mut peak = 0.0_f64;
    for n in 1..=unit.checked_mul(time).ok_or("duration overflow")? {
        let step = after.advance()?;
        let p = step.ports.paid[B];
        if p.slide != 0. {
            slide.get_or_insert(n);
        }
        slide_work += p.dry_heat;
        peak = peak.max(p.force.abs() / p.limit);
        book.observe(n, &after, &step);
        if n % unit == 0 {
            book.checkpoint(n, &after)?
        }
    }
    Ok(Read {
        cost,
        book,
        slide,
        slide_work,
        peak,
        after,
    })
}
