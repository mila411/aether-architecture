#![forbid(unsafe_code)]
//! A physically usable difference, a passive load, and the price
//! of sending the difference before a local crossing.
#[path = "book/files.rs"]
mod files;
use aether_stylus::{
    bench::{Fixture, MARK, MESHES},
    relay::{assembly, compare, Pair, MODES},
    wire::Load,
};
use std::fmt::Write;
fn summary(s: &mut String, name: &str, q: usize, l: Load, z: Pair) {
    for (side, a) in z.sides.iter().enumerate() {
        let w = a.near;
        let [u, v, p] = a.margin.unwrap_or_default();
        write!(
            s,
            "{name},{q},{side},{},{},{},{},{},{},{}",
            l.length,
            l.impedance,
            l.mu,
            l.spring,
            l.drag,
            u8::from(l.matched),
            z.last
        )
        .unwrap();
        for n in [
            w.first,
            w.open,
            w.next,
            w.x.loss,
            w.x.again,
            w.g.loss,
            w.g.again,
            w.d.first,
            w.d.loss,
            a.dates[0],
            a.dates[1],
            a.dates[2],
            a.dates[3],
            a.far.first,
            a.far.loss,
            a.far.again,
            a.far.entries,
            a.moved,
            usize::from(a.margin.is_some()),
            usize::from(a.fixed()),
        ] {
            write!(s, ",{n}").unwrap()
        }
        for k in [
            w.end.y[0],
            w.end.y[1],
            w.end.gap(),
            w.end.y[2],
            w.d.peak(),
            a.last,
            a.far.low,
            a.far.high,
            u,
            v,
            p,
            w.e0,
            a.energy[0],
            a.energy[1],
            a.energy[2],
            w.flux,
            w.dry[0],
            w.dry[1],
            w.dry[2],
            w.numerical,
            a.loss[0],
            a.loss[1],
            a.loss[2],
            a.residual,
            w.residual[1],
        ]
        .into_iter()
        .chain(z.errors)
        {
            write!(s, ",{k:e}").unwrap()
        }
        s.push('\n')
    }
}
fn margins(s: &mut String, q: usize, f: Fixture, l: Load, z: Pair) {
    let a = &z.sides[0];
    let b = &z.sides[1];
    let m = f.material;
    write!(
        s,
        "{q},{},{},{},{},{},{},{},{},{}",
        f.drive,
        m.play,
        m.stop,
        l.length,
        l.impedance,
        z.last,
        a.near.first,
        a.near.x.loss,
        a.near.g.loss
    )
    .unwrap();
    for v in [
        a.near.end.y[0],
        b.near.end.y[0],
        a.near.end.y[2],
        a.last,
        a.far.low,
        a.far.high,
        b.last,
        z.errors[0],
        z.errors[2],
    ] {
        write!(s, ",{v:e}").unwrap()
    }
    writeln!(
        s,
        ",{},{},{},{},{}",
        a.far.entries,
        a.far.first,
        a.far.loss,
        a.far.again,
        u8::from(a.fixed() && b.fixed())
    )
    .unwrap();
}
fn main() {
    let (path, sample) = files::output();
    let mut s=String::from("name,q,side,length,z,mu,k,f,matched,last,touch,open,next,x_loss,x_again,g_loss,g_again,d_first,d_loss,sent,arrived,moved,back,first,loss,again,entries,last_move,test,fixed,x,y,g,d,d_peak,far,low,high,near_slack,far_slack,peak,E0,near,line,remote,flux,h_dry,r_dry,d_dry,num,remote_dry,remote_num,slip,dE,dP,g_diff,d_sum,far_sum,out_sum,exchange\n");
    let mut steps=String::from("t,x,y,d,h,r,v,p,other_x,other_y,other_d,in_near,in_far,out_near,out_far,remote,speed,other_remote,impulse,slip,dry,numerical\n");
    let head="q,drive,play,K,length,z,last,touch,x_loss,g_loss,x,other_x,d,far,low,high,other_far,g_diff,far_sum,entries,first,loss,again,fixed\n";
    let mut lengths = head.to_owned();
    let mut grid = head.to_owned();
    for q in MESHES {
        if sample && q != 4 {
            continue;
        }
        for name in MODES {
            if sample && !matches!(name, "short" | "no_jaw" | "no_line") {
                continue;
            }
            let (f, l) = assembly(name).unwrap();
            let z = compare(f, l, q, 96, |i, w, p| {
                if name == "short" && q == 4 {
                    let a = w[0].near();
                    let b = w[1].near();
                    let v = p[0];
                    write!(steps, "{i}").unwrap();
                    for u in
                        a.y.into_iter()
                            .chain(a.v)
                            .chain(b.y)
                            .chain(v.incoming)
                            .chain(v.sent)
                            .chain([
                                w[0].far().y,
                                w[0].far().speed,
                                w[1].far().y,
                                v.pay.touch,
                                v.slip,
                                v.dry,
                                v.numerical,
                            ])
                    {
                        write!(steps, ",{u:e}").unwrap()
                    }
                    steps.push('\n')
                }
            })
            .unwrap();
            if name == "short" {
                assert!(z.errors.iter().all(|&a| a < MARK * 1e-9));
                assert!(
                    z.sides[0].fixed()
                        && z.sides[1].fixed()
                        && z.sides[0].last < -MARK
                        && z.sides[1].last > MARK
                )
            }
            summary(&mut s, name, q, l, z);
        }
        if [2, 4, 8, 16].contains(&q) {
            let (f, l) = assembly("short").unwrap();
            for length in (4..=384).step_by(4) {
                if sample && ![32, 128].contains(&length) {
                    continue;
                }
                let a = Load { length, ..l };
                margins(
                    &mut lengths,
                    q,
                    f,
                    a,
                    compare(f, a, q, 96, |_, _, _| {}).unwrap(),
                )
            }
        }
    }
    let (base, l) = assembly("short").unwrap();
    for i in 24..=40 {
        if sample && i != 32 {
            continue;
        }
        for j in 16..=26 {
            if sample && j != 21 {
                continue;
            }
            for z in [1., 2., 4., 8., 16., 32., 64.] {
                if sample && z != 4. {
                    continue;
                }
                let mut f = base;
                f.drive = i as f64 / 32.;
                f.material.play = j as f64 / 32.;
                let a = Load {
                    impedance: z / 512.,
                    ..l
                };
                margins(
                    &mut grid,
                    4,
                    f,
                    a,
                    compare(f, a, 4, 96, |_, _, _| {}).unwrap(),
                )
            }
        }
    }
    files::save(&path, "transmission", s);
    files::save(&path, "strand", steps);
    files::save(&path, "lengths", lengths);
    files::save(&path, "mounting", grid);
}
