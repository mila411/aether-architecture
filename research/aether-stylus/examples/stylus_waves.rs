#![forbid(unsafe_code)]
//! Selection run. Both directions are present in every ordinary
//! trial. One comparison takes away only the first outbound wave.
#[path = "book/files.rs"]
mod files;
use aether_stylus::{
    bench::{History, Material, Watch},
    circuit::{Circuit, Log, Road},
    Tap,
};
use aether_trestle::bench::fresh;
use std::fmt::Write;
fn shot(road: Road, m: Material, v: f64, remove: bool) -> (Watch, Watch, [f64; 2]) {
    let tap = match road {
        Road::Level => Tap::Centre,
        Road::Round => Tap::Hand,
    };
    let mut w = Circuit::new(road, m.reader(tap, 0.), 4, v, false).unwrap();
    let mut l = Log::begin(&w);
    let mut pre = l.c;
    let third = w.approach() + 3 * w.flight();
    for i in 1..=48 * 256 {
        let r = w
            .with_return(if remove && i <= 16 * 256 { 0. } else { 1. })
            .unwrap();
        l.tick(i, &w, &r);
        if i == third {
            pre = l.c
        }
    }
    l.finish(&w).unwrap();
    (pre, l.c, l.errors)
}
fn main() {
    let (dir, sample) = files::output();
    let v = fresh(History::Bare).unwrap().0.speed;
    for road in [Road::Level, Road::Round] {
        let mut s=String::from("id,m,k,f,j,c,touch,open,next,contacts,x_first,x_loss,x_again,d_first,d_loss,d_again,g_first,g_loss,g_again,x,g,d,x_peak,g_peak,d_peak,pre_x,pre_g,pre_d,free_x,free_g,free_d,free_g_peak,free_d_peak,cut_x,cut_g,cut_d,cut_g_peak,cut_d_peak,tip,foot,energy_error,momentum_error\n");
        let mut id = 0;
        for mass in [1., 2., 4., 6.] {
            for k in [0.015625, 0.125, 0.5, 2.] {
                for f in [0.0625, 0.125, 0.25, 0.5, 0.75, 1., 1.5, 2.] {
                    let base = Material::new(mass / 256., k, f, 0., 0.);
                    if sample && (mass, k, f) != (2., 0.125, 0.25) {
                        id += 28;
                        continue;
                    }
                    let (_, free, _) = shot(road, base, v, false);
                    for j in [0.5, 2., 8., 32.] {
                        for c in [0.125, 0.25, 0.5, 0.875, 1.125, 1.375, 1.625] {
                            id += 1;
                            if sample && (j, c) != (8., 0.25) {
                                continue;
                            }
                            let m = Material {
                                stop: j,
                                play: c,
                                ..base
                            };
                            let (p, a, e) = shot(road, m, v, false);
                            let (b, r, _) = shot(road, m, v, true);
                            assert_eq!(p.end, b.end);
                            if road == Road::Level {
                                assert_eq!(a.g.peak().max(free.g.peak()).max(r.g.peak()), 0.)
                            }
                            write!(s, "{id},{},{k},{f},{j},{c}", m.mass).unwrap();
                            for n in [
                                a.first, a.open, a.next, a.contacts, a.x.first, a.x.loss,
                                a.x.again, a.d.first, a.d.loss, a.d.again, a.g.first, a.g.loss,
                                a.g.again,
                            ] {
                                write!(s, ",{n}").unwrap()
                            }
                            for z in [
                                a.end.y[0],
                                a.end.gap(),
                                a.end.y[2],
                                a.x.peak(),
                                a.g.peak(),
                                a.d.peak(),
                                p.end.y[0],
                                p.end.gap(),
                                p.end.y[2],
                                free.end.y[0],
                                free.end.gap(),
                                free.end.y[2],
                                free.g.peak(),
                                free.d.peak(),
                                r.end.y[0],
                                r.end.gap(),
                                r.end.y[2],
                                r.g.peak(),
                                r.d.peak(),
                                a.tip,
                                a.heel,
                                e[0],
                                e[1],
                            ] {
                                write!(s, ",{z:e}").unwrap()
                            }
                            s.push('\n');
                        }
                    }
                }
            }
        }
        files::save(&dir, road.name(), s);
    }
}
