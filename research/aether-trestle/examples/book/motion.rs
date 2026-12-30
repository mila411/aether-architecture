use super::{save, MESHES};
use aether_trestle::{
    bench::{other, preset, Reading, CASES},
    bound::compare,
};
use std::path::Path;
pub fn run(dir: &Path, sample: bool, v: f64) {
    let mut runs=String::from("case,q,ticks,release,lift,peak,B_first,B_blank,B_last,B_entries,B_max,B_min,B_end,B_gap,B_gap_blank,C_first,C_blank,C_last,C_entries,C_low,C_high,C_end,C_gap,C_gap_first,C_gap_blank,C_gap_low,C_gap_high,C_slip,direct_sent,terminal,sent,arrival,received\n");
    let mut costs=String::from("case,q,mass,speed,field,initial_E,initial_P,end_E,end_P,dry,slip,numerical,removed,diverted,dE,dP,local,force\n");
    let mut traces =
        String::from("case,t,Bx,By,Bp,Cx,Cy,Cp,Cv,Cw,Cs,send,incident,terminal,received\n");
    let mut shifts=String::from("q,choice,u,delta_t,delta_hand,delta_foot,error_x,error_v,error_origin,error_dry,error_slip,error_numerical,dE,dP,disagreement\n");
    for &q in MESHES {
        if sample && q != 4 {
            continue;
        }
        for &name in CASES {
            let t = preset(name, q, v).unwrap();
            let mut gap = [Reading::default(); 3];
            let (w, r) = t
                .record(|i, w, x| {
                    let sites = w.sites();
                    for (m, s) in gap.iter_mut().zip(sites) {
                        m.see(i, other(s))
                    }
                    if q != 4 {
                        return;
                    }
                    let [_, b, c] = sites;
                    let detail = match name {
                        "cut" => {
                            (640..=1056).contains(&i)
                                || (2672..=3200).contains(&i)
                                || (6720..=7000).contains(&i)
                                || i % 64 == 0
                        }
                        "only" | "omit" | "absent" | "split" | "flip" | "attached" | "joined"
                        | "floating" | "separated" | "damped" | "blocked" => {
                            (2672..=3160).contains(&i) || (6744..=7072).contains(&i) || i % 256 == 0
                        }
                        _ => false,
                    };
                    if detail {
                        row!(
                            &mut traces,
                            name,
                            i,
                            b.y[0],
                            b.y[1],
                            b.origin,
                            c.y[0],
                            c.y[1],
                            c.origin,
                            c.v[0],
                            c.v[1],
                            c.v[2],
                            x.sent,
                            x.incoming[2][2],
                            x.terminal,
                            x.incoming[2][0]
                        );
                    }
                })
                .unwrap();
            let [_, b, c] = r.read;
            let g = gap[2];
            let [left, terminal, sent, arrival, received] = r.dates;
            let peak = if b.signed > 0. { r.win.peak } else { 0usize };
            row!(
                &mut runs,
                name,
                q,
                t.rate() * t.duration,
                t.release,
                t.lift,
                peak,
                b.first,
                b.blank,
                b.last,
                b.entries,
                b.high,
                b.low,
                r.end[1].y[0],
                r.end[1].gap(),
                gap[1].blank,
                c.first,
                c.blank,
                c.last,
                c.entries,
                c.low,
                c.high,
                r.end[2].y[0],
                r.end[2].gap(),
                g.first,
                g.blank,
                g.low,
                g.high,
                c.moved,
                left,
                terminal,
                sent,
                arrival,
                received
            );
            let [e, p] = r.balance();
            let [dry, slip, numerical, removed, diverted] = r.bills;
            row!(
                &mut costs,
                name,
                q,
                w.mass(),
                t.launch.speed,
                w.field(0.),
                r.initial[0],
                r.initial[1],
                r.final_totals[0],
                r.final_totals[1],
                dry,
                slip,
                numerical,
                removed,
                diverted,
                e,
                p,
                r.error,
                r.force
            );
            if name == "cut" {
                assert!(r.win.peak > t.lift && r.win.blank < arrival);
                let mut a = t.world().unwrap();
                let mut origin = 0.;
                let mut hand = 0.;
                for k in 1..=r.win.blank {
                    t.advance(&mut a, k).unwrap();
                    let b = a.sites()[1];
                    if k == r.win.peak {
                        origin = b.origin;
                        hand = b.origin + b.y[0]
                    }
                }
                let y = a.sites()[1];
                let dt = (r.win.blank - r.win.peak) as f64 / t.rate() as f64;
                for (choice, u) in [
                    ("hand", (hand - y.y[0] - y.origin) / dt),
                    ("foot", (origin - y.origin) / dt),
                    ("common", 1. / 4096.),
                ] {
                    let mut raw = t.world().unwrap();
                    let mut move_t = t;
                    move_t.launch.drift = u;
                    let mut err = [0_f64; 6];
                    let mut changed = 0usize;
                    let (mut x, mut p) = (0., 0.);
                    let (moved, report) = move_t
                        .record(|i, m, s| {
                            let old = t.advance(&mut raw, i).unwrap();
                            let at = m.sites()[1];
                            if i == r.win.peak {
                                x = at.y[0];
                                p = at.origin
                            }
                            if i == r.win.blank {
                                p = at.origin - p;
                                x = at.y[0] - x + p
                            }
                            for (b, a) in raw.sites().into_iter().zip(m.sites()) {
                                for j in 0..2 {
                                    err[0] = err[0].max((a.y[j] - b.y[j]).abs());
                                }
                                for j in 0..3 {
                                    err[1] = err[1].max((a.v[j] - u - b.v[j]).abs())
                                }
                                err[2] = err[2].max(
                                    (a.origin - u * i as f64 / t.rate() as f64 - b.origin).abs(),
                                );
                                for f in [
                                    |s: aether_trestle::Site| s.y[0],
                                    |s: aether_trestle::Site| s.gap(),
                                ] {
                                    if aether_trestle::bench::sign(f(a))
                                        != aether_trestle::bench::sign(f(b))
                                    {
                                        changed += 1
                                    }
                                }
                            }
                            err[3] = err[3].max((s.dry() - old.dry()).abs());
                            err[4] = err[4].max((s.slip() - old.slip()).abs());
                            err[5] = err[5].max((s.numerical() - old.numerical()).abs());
                        })
                        .unwrap();
                    let [de, dp] = [0, 1].map(|i| report.initial[i] - r.initial[i]);
                    let mass = moved.mass();
                    row!(
                        &mut shifts,
                        q,
                        choice,
                        u,
                        dt,
                        x,
                        p,
                        err[0],
                        err[1],
                        err[2],
                        err[3],
                        err[4],
                        err[5],
                        de - u * r.initial[1] - 0.5 * mass * u * u,
                        dp - mass * u,
                        changed
                    );
                    assert_eq!(changed, 0);
                    assert!(err[0] < 1e-14);
                    let a = compare(&w).unwrap();
                    let b = compare(&moved).unwrap();
                    assert!((a.u + u - b.u).abs() < 1e-14);
                }
            }
        }
    }
    save(dir, "runs", runs);
    save(dir, "costs", costs);
    save(dir, "traces", traces);
    save(dir, "boost", shifts)
}
