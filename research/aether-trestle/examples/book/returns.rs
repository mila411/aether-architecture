use super::{save, MESHES};
use aether_trestle::{
    bench::{other, preset, sign, Reading, Trial, MARK, RETURNS},
    bound::compare,
    Trestle,
};
use std::path::Path;

fn record_first(t: &mut usize, i: usize, different: bool) {
    if *t == 0 && different {
        *t = i
    }
}

fn echo_dates(t: Trial, m: Trial) -> [usize; 5] {
    let mut a = t.world().unwrap();
    let mut b = m.world().unwrap();
    let mut dates = [0; 5];
    for i in 1..=t.duration * t.rate() {
        let f = t.advance(&mut a, i).unwrap();
        let g = m.advance(&mut b, i).unwrap();
        let [_, r, c] = a.sites();
        let [_, s, d] = b.sites();
        record_first(&mut dates[0], i, f.flow[2].out[2] != 0.);
        record_first(&mut dates[1], i, r != s);
        record_first(&mut dates[2], i, f.incoming[2][2] != g.incoming[2][2]);
        record_first(&mut dates[3], i, c.gap() != d.gap());
        record_first(&mut dates[4], i, sign(c.gap()) != sign(d.gap()));
        if dates[4] > 0 {
            break;
        }
    }
    dates
}

fn persistence(t: Trial, mut w: Trestle, name: &str, rows: &mut String, sample: bool) {
    let m = t.layout.mounts[2].pair;
    let [k, l] = m.spring;
    let g = (k + l) / (k * l + m.link * (k + l));
    let mut end = t.rate() * t.duration;
    loop {
        let d = compare(&w).unwrap();
        let c = w.sites()[2];
        let center = d.z[2][0] - d.z[2][1];
        let radius = (2. * g * (d.difference * (1. + 1e-8) + 1e-30)).sqrt() + 1e-14;
        let locks = d.c_margin.is_some_and(|x| x > 0.);
        let bound = if center.abs() + radius < MARK {
            0i8
        } else if center - radius >= MARK {
            1
        } else if center + radius <= -MARK {
            -1
        } else {
            9
        };
        let x = d.band(2, MARK).unwrap_or(9);
        let done = locks || (x != 9 && bound != 9);
        row!(
            rows,
            name,
            t.q,
            end,
            c.y[0],
            c.y[1],
            c.v[2],
            c.sliding(),
            d.u,
            d.difference,
            d.z[2][0],
            d.radius[2],
            x,
            center,
            radius,
            bound,
            d.c_margin,
            done
        );
        if sample || done || end >= 2048 * t.rate() {
            break;
        }
        for _ in 0..end {
            w.step().unwrap();
        }
        end *= 2;
    }
}

pub fn run(dir: &Path, sample: bool, v: f64) {
    let mut marks=String::from("case,q,first_B,blank_B,peak_B,B,arrival,return_C,B_changes,wave_changes,gap_changes,sign_changes,first_C,C,first_gap,blank_gap,entries,pre_low,pre_high,low,high,gap,dry,slip,numerical,removed,diverted,dE,dP\n");
    let mut traces =
        String::from("case,t,Bx,By,Bp,Cx,Cy,Cp,back,from_C,to_B,sent,to_C,from_direct\n");
    let mut proof = String::from(
        "case,q,end,x,y,v,sliding,u,D,z,radius_x,x_band,center,radius_g,g_band,margin_C,decided\n",
    );
    for &q in MESHES {
        if sample && q != 4 {
            continue;
        }
        let [reply, change, returning, gdiff, sdiff] = echo_dates(
            preset("round", q, v).unwrap(),
            preset("no_return", q, v).unwrap(),
        );
        assert_eq!((change, returning), (reply + 512 * q, reply + 1024 * q));
        for &name in RETURNS {
            let t = preset(name, q, v).unwrap();
            let mut g = Reading::default();
            let mut early = Reading::default();
            let (w, r) = t
                .record(|i, w, s| {
                    let [_, b, c] = w.sites();
                    g.see(i, other(c));
                    if i < returning {
                        early = g
                    }
                    if q == 4
                        && [
                            "round",
                            "no_return",
                            "two_lines",
                            "quiet_line",
                            "no_retreat",
                        ]
                        .contains(&name)
                        && (i % 64 == 0
                            || (2700..=2990).contains(&i)
                            || (4750..=4900).contains(&i)
                            || (6800..=7080).contains(&i))
                    {
                        let back = s.flow[2].out[2];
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
                            back,
                            back * t.feedback.gain(i),
                            s.incoming[1][2],
                            s.sent,
                            s.incoming[2][2],
                            s.incoming[2][0]
                        );
                    }
                })
                .unwrap();
            let [a, b, c, d, e] = if name == "round" {
                [reply, change, returning, gdiff, sdiff]
            } else {
                [0; 5]
            };
            let [dry, slip, num, removed, diverted] = r.bills;
            let [de, dp] = r.balance();
            row!(
                &mut marks,
                name,
                q,
                r.read[1].first,
                r.read[1].blank,
                r.win.peak,
                r.end[1].y[0],
                r.dates[3],
                a,
                b,
                c,
                d,
                e,
                r.read[2].first,
                r.end[2].y[0],
                g.first,
                g.blank,
                g.entries,
                early.low,
                early.high,
                g.low,
                g.high,
                r.end[2].gap(),
                dry,
                slip,
                num,
                removed,
                diverted,
                de,
                dp
            );
            persistence(t, w, name, &mut proof, sample);
        }
    }
    save(dir, "round", marks);
    save(dir, "loop", traces);
    save(dir, "bounds", proof);
}
