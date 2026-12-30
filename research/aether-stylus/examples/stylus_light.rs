#![forbid(unsafe_code)]
//! Source replay, response exchange, and future bounds. Dates never
//! open a joint in the ordinary, free, or crossed circuit.
#[path = "book/files.rs"]
mod files;
use aether_stylus::{
    bench::{History, MESHES},
    circuit::{fresh, Road},
    optical::{Record, Trial, MODES, SELECTED},
};
use std::fmt::Write;
const STRIKES: &str = include_str!("../../../docs/felt/roads.csv");
fn summary(s: &mut String, t: Trial, h: History, mode: &str, z: Record) {
    let a = z.ledger;
    let w = a.c;
    let p = z.before;
    let b = z.other.as_ref();
    write!(
        s,
        "{},{},{},{},{},{:e}",
        t.road.name(),
        t.row,
        t.q,
        h.name(),
        mode,
        t.speed
    )
    .unwrap();
    for n in [
        z.until,
        a.first,
        z.first_answer,
        z.first_gap,
        z.different_emission,
        z.last_slide,
        w.first,
        w.open,
        w.next,
        w.contacts,
        w.x.first,
        w.x.loss,
        w.x.again,
        w.d.first,
        w.d.loss,
        w.d.again,
        w.g.first,
        w.g.loss,
        w.g.again,
        usize::from(z.bound.is_some()),
        usize::from(z.bound.is_some_and(|m| m.slack > 0.)),
    ] {
        write!(s, ",{n}").unwrap()
    }
    let u = b.map(|x| x.c.end).unwrap_or_default();
    for v in [
        p.end.y[0],
        p.end.gap(),
        p.end.y[2],
        w.end.y[0],
        w.end.y[1],
        w.end.gap(),
        w.end.y[2],
        w.x.peak(),
        w.g.peak(),
        w.d.peak(),
        z.gap_speed,
        w.tip,
        w.heel,
        w.peak_store,
        w.flux,
        w.dry[2],
        w.local,
        w.force,
    ]
    .into_iter()
    .chain(a.start)
    .chain(a.end)
    .chain(a.cost)
    .chain(a.errors)
    .chain([u.y[0], u.gap(), u.y[2]])
    .chain(b.map(|x| x.errors).unwrap_or_default())
    .chain(
        z.bound
            .map(|m| {
                [
                    m.u, m.diff, m.peak, m.acc, m.load[0], m.load[1], m.load[2], m.slack,
                ]
            })
            .unwrap_or_default(),
    ) {
        write!(s, ",{v:e}").unwrap()
    }
    s.push('\n')
}
fn replay(sample: bool) -> String {
    let mut s=String::from("row,case,n,past,launch,speed,road,id,mode,x_first,x_loss,x_again,g_first,d_first,x,g,d,x_peak,g_peak,d_peak,dE,dP\n");
    let mut count = 0;
    for (row, line) in STRIKES.lines().enumerate().skip(1) {
        let c = line.split(',').collect::<Vec<_>>();
        if c[7] != "step" || c[8] != "4" {
            continue;
        }
        count += 1;
        if sample && ![4, 90].contains(&count) {
            continue;
        }
        let speed = c[6].parse().unwrap();
        for (road, id) in [(Road::Level, 3327), (Road::Level, 78), (Road::Round, 99)] {
            let t = Trial {
                road,
                row: id,
                q: 4,
                speed,
                duration: 64,
            };
            for mode in ["normal", "free", "cut"] {
                let a = t.run(mode, |_, _, _| {}).unwrap().ledger;
                let w = a.c;
                write!(
                    s,
                    "{row},{},{},{},{},{speed:e},{},{id},{mode}",
                    c[0],
                    c[1],
                    c[2],
                    c[5],
                    road.name()
                )
                .unwrap();
                for n in [w.x.first, w.x.loss, w.x.again, w.g.first, w.d.first] {
                    write!(s, ",{n}").unwrap()
                }
                for x in [
                    w.end.y[0],
                    w.end.gap(),
                    w.end.y[2],
                    w.x.peak(),
                    w.g.peak(),
                    w.d.peak(),
                    a.errors[0],
                    a.errors[1],
                ] {
                    write!(s, ",{x:e}").unwrap()
                }
                s.push('\n')
            }
        }
    }
    assert_eq!(count, 332);
    s
}
fn main() {
    let (dir, sample) = files::output();
    let mut s=String::from("road,id,q,history,mode,speed,until,first,answer,g_motion,out_diff,last_slide,touch,open,next,contacts,x_first,x_loss,x_again,d_first,d_loss,d_again,g_first,g_loss,g_again,test,fixed,pre_x,pre_g,pre_d,x,y,g,d,x_peak,g_peak,d_peak,g_speed,tip,foot,store,flux,dry_d,local,force,E0,P0,E,P,dry,slip,num,export_E,export_P,dE,dP,other_x,other_g,other_d,other_dE,other_dP,u,diff,peak,acc,h_load,r_load,d_load,slack\n");
    let mut path = String::from("road,id,mode,t,x,g,d,vp,incoming,sent,answer,tip,foot\n");
    for h in [History::Bare, History::Late, History::Live, History::Once] {
        if sample && h != History::Bare {
            continue;
        }
        let v = fresh(h).unwrap().0.speed;
        for (road, id) in SELECTED {
            for q in MESHES {
                if (h != History::Bare || sample) && q != 4 {
                    continue;
                }
                for mode in MODES {
                    if sample && !matches!(mode, "normal" | "cut" | "cross") {
                        continue;
                    }
                    if q > 4 && matches!(mode, "reverse" | "apart" | "still") {
                        continue;
                    }
                    let duration = if h == History::Bare && mode != "cross" {
                        192
                    } else {
                        64
                    };
                    let t = Trial {
                        road,
                        row: id,
                        q,
                        speed: v,
                        duration,
                    };
                    let trace = q == 4
                        && h == History::Bare
                        && matches!(mode, "normal" | "cut" | "cross" | "free");
                    let z = t
                        .run(mode, |i, u, r| {
                            let selected = i % 32 == 0
                                || (2720..=2960).contains(&i)
                                || (6816..=6960).contains(&i);
                            if trace && (2720..=8192).contains(&i) && selected {
                                write!(path, "{},{id},{mode},{i}", road.name()).unwrap();
                                for a in [
                                    u.y[0],
                                    u.gap(),
                                    u.y[2],
                                    u.v[3],
                                    r.incident,
                                    r.c.sent[1],
                                    r.answer,
                                    r.c.tip,
                                    r.c.heel,
                                ] {
                                    write!(path, ",{a:e}").unwrap()
                                }
                                path.push('\n')
                            }
                        })
                        .unwrap();
                    summary(&mut s, t, h, mode, z);
                }
            }
        }
    }
    files::save(&dir, "support", s);
    files::save(&dir, "flights", path);
    files::save(&dir, "sources", replay(sample));
}
