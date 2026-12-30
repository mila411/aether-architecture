#![forbid(unsafe_code)]
//! Exploratory search for a write enabled by the heat of the road.
//! Inspect both the returned hand and the internal offset. A crossing
//! of the first sign cannot establish that it stays there.
mod common;
use aether_skein::{
    lab::{fibre, pair, Score},
    probe::Keep,
    Chamber, B,
};
use common::{Error, Output};
use std::io::Write;
fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let mut file=out.file("touch.csv","id,law,design,a,c,keep,speed,cost,heat,root,tip,hand,offset,max_hand,max_offset,first_hand,first_offset,work,end_motion,error")?;
    let mut id = 0;
    for law in ["cold", "warm", "swell", "flex"] {
        for design in ["near", "skew"] {
            let m = fibre(law)?;
            for (a, c) in [(-1, -1), (-1, 1), (1, -1), (1, 1), (0, 0)] {
                let mut base = Chamber::new(pair(a, c, 0, 0., design)?, 2, [m; 2])?;
                let skip = out.sample && !(design == "near" && a == -1 && law == "warm");
                if !skip {
                    let mut pre = Score::new(&base);
                    for n in 1..=128 * 64 {
                        let step = base.advance()?;
                        pre.observe(n, &base, &step);
                    }
                    pre.checkpoint(8192, &base)?;
                    assert!(pre.first_bound.is_some());
                }
                for keep in [Keep::Whole, Keep::PathHeat, Keep::Mixed, Keep::NoPathHeat] {
                    for scale in 40..=160 {
                        id += 1;
                        if skip || (out.sample && (scale % 10 != 0 || keep != Keep::PathHeat)) {
                            continue;
                        }
                        let speed = scale as f64 / 16.;
                        let (mut w, cost) = base.probe(keep, speed)?;
                        let heat = w.total().path_heat.iter().sum::<f64>();
                        let x = w.sections()[0];
                        let (root, tip) = (x[0].heat, x.last().unwrap().heat);
                        let mut s = Score::new(&w);
                        let mut hand = 0.0_f64;
                        let mut offset = 0.0_f64;
                        for n in 1..=128 * 8 {
                            let step = w.advance()?;
                            s.observe(n, &w, &step);
                            let x = w.heads()[B];
                            hand = hand.max(x.y);
                            offset = offset.max(x.offset());
                        }
                        s.checkpoint(1024, &w)?;
                        let at = |n: Option<usize>| n.map_or(-1, |x| x as i64);
                        let (u, p) = (s.hand[B], s.offset[B]);
                        writeln!(file,"{id},{law},{design},{a},{c},{keep:?},{speed:.5},{:.10},{heat:.8},{root:.8},{tip:.8},{hand:.9},{offset:.9},{:.9},{:.9},{},{},{:.9},{:.9},{:.3e}",cost.impulse,u.peak,p.peak,at(u.first),at(p.first),s.audit.work[B],w.total().mechanical,s.max_error)?;
                    }
                }
            }
        }
    }
    file.flush()?;
    Ok(())
}
