#![forbid(unsafe_code)]
//! All three stations run together. Compare two material displays,
//! their rates, the local force and what left for the next station.
#[path = "book/files.rs"]
mod files;
use aether_stylus::{
    bench::MESHES,
    circuit::grid,
    ring::{run, Launch, MODES},
};
use std::fmt::Write;

#[derive(Default)]
struct Book {
    summary: String,
    seats: String,
    trace: String,
}
impl Book {
    fn case(&mut self, v: Launch, id: usize, q: usize, mode: &str) {
        let trace = q == 4 && id == 3327 && matches!(mode, "mixed" | "opposite");
        let z = run(v, id, q, mode, 320, |i, s| {
            let sample = i % 32 == 0 || (2720..=2960).contains(&i) || (6816..=6960).contains(&i);
            if trace && sample && (2688..=8192).contains(&i) {
                write!(self.trace, "{mode},{i}").unwrap();
                for k in 0..2 {
                    let a = s.near[k];
                    let r = s.flows[k];
                    for x in [
                        a.y[0],
                        a.gap(),
                        a.y[2],
                        a.v[2] - a.v[3],
                        s.dry[k],
                        a.v[3],
                        r.answer,
                        r.incident,
                        r.c.touch,
                        r.c.sent[1],
                    ] {
                        write!(self.trace, ",{x:e}").unwrap()
                    }
                }
                self.trace.push('\n')
            }
        })
        .unwrap();
        if id == 3327 && mode == "mixed" {
            assert!(z.fixed() && z.equal_displays())
        }
        let d = &z.difference;
        let m = grid(id).unwrap();
        let s = &mut self.summary;
        write!(
            s,
            "{id},{q},{mode},{},{},{},{},{},{},{},{},{},{}",
            m.mass,
            m.spring,
            m.drag,
            if mode == "free" { 0. } else { m.stop },
            m.play,
            z.until,
            d.after,
            u8::from(z.equal_displays()),
            u8::from(z.test.is_some()),
            u8::from(z.fixed())
        )
        .unwrap();
        for n in d
            .first
            .into_iter()
            .chain(d.count)
            .chain(d.last_contact)
            .chain(d.last_motion)
        {
            write!(s, ",{n}").unwrap()
        }
        for v in d.peak.into_iter().chain([d.space, d.margin]) {
            write!(s, ",{v:e}").unwrap()
        }
        s.push('\n');
        for (k, l) in z.logs.iter().enumerate() {
            let w = l.c;
            let s = &mut self.seats;
            write!(s, "{id},{q},{mode},{k}").unwrap();
            for t in [
                l.first, w.first, w.open, w.next, w.x.first, w.x.loss, w.x.again, w.d.first,
                w.d.loss, w.d.again,
            ] {
                write!(s, ",{t}").unwrap()
            }
            let b = z.test.map(|r| r[k]);
            for x in [
                w.end.y[0],
                w.end.gap(),
                w.end.y[2],
                w.x.peak(),
                w.g.peak(),
                w.d.peak(),
                w.tip,
                w.heel,
                w.flux,
                w.dry[2],
            ]
            .into_iter()
            .chain(l.start)
            .chain(l.end)
            .chain(l.cost)
            .chain(l.errors)
            .chain(
                b.map(|a| {
                    [
                        a.u, a.diff, a.peak, a.acc, a.load[0], a.load[1], a.load[2], a.slack,
                    ]
                })
                .unwrap_or_default(),
            ) {
                write!(s, ",{x:e}").unwrap()
            }
            s.push('\n');
        }
    }
}
fn main() {
    let (dir, sample) = files::output();
    let mut book=Book{
 summary:concat!("id,q,mode,m,k,f,K,play,until,after,equal,test,fixed,",
 "B_in,C_in,x,g,d,g_rate,d_rate,dry,sent,",
 "n_B,n_C,n_x,n_g,n_d,n_g_rate,n_d_rate,n_dry,n_sent,touch0,touch1,move0,move1,",
 "max_B,max_C,max_x,max_g,max_d,max_g_rate,max_d_rate,max_dry,max_sent,space,margin\n").into(),
 seats:concat!("id,q,mode,seat,first,touch,open,next,x_first,x_loss,x_again,d_first,d_loss,d_again,",
 "x,g,d,x_peak,g_peak,d_peak,tip,foot,flux,dry_d,E0,P0,E,P,dry,slip,num,export_E,export_P,dE,dP,",
 "u,diff,peak,acc,h_load,r_load,d_load,slack\n").into(),
 trace:concat!("mode,t,x0,g0,d0,v0,f0,p0,B0,C0,j0,out0,",
 "x1,g1,d1,v1,f1,p1,B1,C1,j1,out1\n").into()
 };
    let light = Launch::prepare().unwrap();
    for q in MESHES {
        if sample && q != 4 {
            continue;
        }
        for mode in MODES {
            if q != 4 && mode != "mixed" {
                continue;
            }
            if sample && !matches!(mode, "mixed" | "opposite") {
                continue;
            }
            book.case(light, 3327, q, mode)
        }
    }
    // Same mass and spring, every drag, tip and clearance on the original grid.
    for id in 3137..=3360 {
        if id == 3327 || sample {
            continue;
        }
        book.case(light, id, 4, "mixed")
    }
    files::save(&dir, "ring", book.summary);
    files::save(&dir, "seats", book.seats);
    files::save(&dir, "pairing", book.trace);
}
