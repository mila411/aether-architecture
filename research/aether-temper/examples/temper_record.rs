#![forbid(unsafe_code)]
//! Local trajectories for the room and dense states for an independent
//! step check. Neither set of observations can affect a later update.
mod common;
use aether_temper::{
    bench::{optical, Log},
    cases::{get, NAMES},
    Chamber, A, B,
};
use common::{at, Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let mut frame = out.file(
        "frames.csv",
        "id,name,q,held,step,ay,ap,ae,by,bp,be,cy,cp,ta,tb,ab,cb,work",
    )?;
    let mut events=out.file("events.csv","id,name,q,held,step,kind,from_a,departure_p,departure_flow,departure_slide,arriving_a,arriving_c,work,ay,ap,by,bp")?;
    let mut event = 0;
    let mut fid = 0;
    for name in NAMES {
        let c = get(name, kick)?;
        for held in [0, 1] {
            let q = 16;
            let mut w = Chamber::new(c.setup, q)?;
            let mut log = Log::new(&w);
            let delay = w.delay()[0];
            let mut departures = vec![[0.; 4]; delay];
            let mut work = 0.;
            for t in 0..=64 * q * c.time {
                if held == 1 && t == q * c.cut + 1 {
                    w = w.arrest_a()
                }
                let old = log.sites;
                let sent = departures[t % delay];
                let incoming = if t == 0 {
                    [0.; 4]
                } else {
                    let s = w.advance()?;
                    log.observe(&w, &s);
                    if t > q * c.cut + delay {
                        work += s.paid[B].work;
                    }
                    assert_eq!(sent[3], s.incoming[1]);
                    departures[t % delay] = [
                        w.heads()[A].offset(),
                        s.paid[A].creep,
                        s.paid[A].slide,
                        s.outgoing[0],
                    ];
                    s.incoming
                };
                let [a, b, z] = w.heads();
                let [ma, mb, _] = w.materials();
                let mut edge = t == q * c.cut || t == q * c.cut + delay + 1;
                for (site, i) in [("a", A), ("b", B)] {
                    let site_now = log.sites[i];
                    for (kind, m, p) in [
                        ("y", site_now.hand, old[i].hand),
                        ("p", site_now.offset, old[i].offset),
                    ] {
                        if m.now != p.now || (t == 0 && m.now != 0) {
                            edge = true;
                            event += 1;
                            let when = at(t.checked_sub(delay).filter(|n| *n > 0));
                            writeln!(events,"{event},{name},{q},{held},{t},{site}{kind}{},{when},{},{},{},{},{},{work},{},{},{},{}",m.now,sent[0],sent[1],sent[2],incoming[1],incoming[2],a.y,a.offset(),b.y,b.offset())?;
                        }
                    }
                }
                if (t % 32 == 0 || edge)
                    && (name != "warm"
                        || edge
                        || t <= 5 * 1024
                        || (63 * 1024..=76 * 1024).contains(&t)
                        || t % 512 == 0)
                {
                    fid += 1;
                    writeln!(
                        frame,
                        "{fid},{name},{q},{held},{t},{},{},{},{},{},{},{},{},{},{},{},{},{work}",
                        a.y,
                        a.offset(),
                        a.e,
                        b.y,
                        b.offset(),
                        b.e,
                        z.y,
                        z.offset(),
                        a.skin / ma.capacity,
                        b.skin / mb.capacity,
                        incoming[1],
                        incoming[2]
                    )?;
                }
            }
            log.check(&w)?;
        }
    }
    frame.flush()?;
    events.flush()?;
    for held in [0, 1] {
        let mut raw = out.file(
            if held == 0 { "live.csv" } else { "held.csv" },
            "id,name,q,step,ay,av,ae,as,ab,by,bv,be,bs,bb,cy,cv,ce,cs,cb",
        )?;
        let mut id = 0;
        for (name, time) in [("cross", 6), ("quiet", 12), ("yield", 6)] {
            let c = get(name, kick)?;
            let q = 4;
            let mut w = Chamber::new(c.setup, q)?;
            for t in 0..=64 * q * time {
                if t > 0 {
                    if held == 1 && t == q * c.cut + 1 {
                        w = w.arrest_a()
                    }
                    w.advance()?;
                }
                id += 1;
                if out.sample && t % 8 != 0 {
                    continue;
                }
                write!(raw, "{id},{name},{q},{t}")?;
                for x in w.heads() {
                    write!(raw, ",{},{},{},{},{}", x.y, x.v, x.e, x.skin, x.body)?
                }
                writeln!(raw)?;
            }
        }
        raw.flush()?;
    }
    Ok(())
}
