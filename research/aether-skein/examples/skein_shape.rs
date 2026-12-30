#![forbid(unsafe_code)]
//! A large change under refinement need not show up in the energy
//! ledger. Inspect sample-to-sample changes of both incident strands.
mod common;
use aether_skein::{
    lab::{fibre, pair, Score},
    Chamber, Fibre, B,
};
use common::{Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let mut f=o.file("shape.csv","id,q,law,c,lag,peak_hand,peak_offset,hand,offset,mech,heat,change,roughness,energy_in,peak_input,stretch,profile,first_bound,error")?;
    let mut tail = o.file("ripple.csv", "id,n,ab,cb,hand,offset,left,right,tip")?;
    let mut id = 0;
    for q in [2, 4, 8, 16, 32] {
        for name in ["warm", "swell", "shrink", "flex", "quick", "lag", "long"] {
            for c in [-1, 1] {
                if q == 32 && c < 0 {
                    continue;
                }
                id += 1;
                if o.sample && !(q == 2 && c == 1) {
                    continue;
                }
                let m = match name {
                    "quick" => Fibre {
                        lag: 1. / 16.,
                        ..fibre("flex")?
                    },
                    "long" => Fibre {
                        lag: 1.,
                        ..fibre("flex")?
                    },
                    _ => fibre(name)?,
                };
                let mut w = Chamber::new(pair(-1, c, 0, 0., "near")?, q, [m; 2])?;
                let unit = 64 * q;
                let mut l = Score::new(&w);
                let mut change = 0.;
                let mut power = 0.;
                let mut peak = 0.0_f64;
                let mut prev = [0.; 2];
                let mut max_tip = 0.0_f64;
                for n in 1..=unit * 16 {
                    let p = w.advance()?;
                    l.observe(n, &w, &p);
                    if n % unit == 0 {
                        l.checkpoint(n, &w)?
                    }
                    let pair = [p.ports.incoming[1], p.ports.incoming[2]];
                    let tip = w.sections()[0].last().unwrap().response;
                    max_tip = max_tip.max(tip.abs());
                    for (old, v) in prev.iter_mut().zip(pair) {
                        change += (v - *old) * (v - *old);
                        *old = v;
                        power += v * v;
                        peak = peak.max(v.abs());
                    }
                    if c == 1
                        && matches!(q, 2 | 8 | 16 | 32)
                        && matches!(name, "lag" | "flex")
                        && n >= unit * 3
                        && n < unit * 5
                    {
                        let x = w.heads()[B];
                        writeln!(
                            tail,
                            "{id},{n},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{tip:.9}",
                            pair[0],
                            pair[1],
                            x.y,
                            x.offset(),
                            p.roads[0].extension,
                            p.roads[1].extension
                        )?;
                    }
                }
                let x = w.heads()[B];
                let e = w.total();
                let b = l.first_bound.map_or(-1, |x| x as i64);
                writeln!(f,"{id},{q},{name},{c},{:.5},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{peak:.11},{:.11},{max_tip:.11},{b},{:.3e}",
                m.lag,l.hand[B].peak,l.offset[B].peak,x.y,x.offset(),e.mechanical,e.path_heat.iter().sum::<f64>(),
                change*w.h(),change/(4.*power),4.*power*w.h(),l.max_change[0],l.max_error)?;
            }
        }
    }
    f.flush()?;
    tail.flush()?;
    Ok(())
}
