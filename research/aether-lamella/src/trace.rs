//! Lossless step output for independent reconstruction.
use crate::bench::Sample;
use std::fmt::{self, Write};

pub fn header() -> String {
    let mut s = String::from("tick");
    for i in 0..2 {
        for field in [
            "x", "d", "s", "vx", "vd", "vs", "vp", "ex", "es", "f", "a", "g", "b", "fx", "fs",
            "px", "ps", "jaw",
        ] {
            write!(s, ",c{i}_{field}").unwrap();
        }
    }
    s.push_str(",u0,u1,r0,r1,y,v,e,plastic,work,heat,viscous,numerical\n");
    s
}
pub fn row(s: &mut String, m: Sample) -> fmt::Result {
    write!(s, "{}", m.tick)?;
    for i in 0..2 {
        let x = m.s[i];
        for n in x.y.into_iter().chain(x.v).chain(x.elastic) {
            write!(s, ",{n:e}")?
        }
        let f = m.p.stations[i];
        let c = f.c;
        for n in [
            f.incident, f.incoming, c.foot_out, c.pair_out, c.force[0], c.force[1], c.slip[0],
            c.slip[1], c.jaw,
        ] {
            write!(s, ",{n:e}")?
        }
    }
    let e = m.p.echo;
    for n in [
        e.from[0],
        e.from[1],
        e.to[0],
        e.to[1],
        m.r.y,
        m.r.v,
        m.r.elastic,
        e.slip,
        e.work,
        e.heat,
        e.viscous,
        e.loss,
    ] {
        write!(s, ",{n:e}")?
    }
    s.push('\n');
    Ok(())
}
