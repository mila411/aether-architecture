use super::{save, MESHES};
use aether_trestle::bench::{other, preset, Filter, Reading, Report, Trial, MARK};
use std::path::Path;

const STRIKES: &str = include_str!("../../../../docs/felt/roads.csv");

fn observe(t: Trial) -> (Report, Reading, Reading) {
    let (mut g, mut pre) = (Reading::default(), Reading::default());
    let third = t.layout.approach(t.rate()) + 3 * t.layout.flight(t.rate());
    let (_, r) = t
        .record(|i, w, _| {
            g.see(i, other(w.sites()[2]));
            if i == third {
                pre = g
            }
        })
        .unwrap();
    (r, g, pre)
}

fn prices(dir: &Path, sample: bool, v: f64) {
    let mut buf = String::from("q,drag,case,arrival,third,first,blank,pre_min,low,gap,x,dE,dP\n");
    for &q in MESHES {
        if sample && q != 4 {
            continue;
        }
        for f in [
            1., 1.5, 1.75, 1.8125, 1.875, 1.90625, 1.9375, 1.96875, 2., 2.03125, 2.125, 2.25, 2.5,
            2.75, 3., 3.5, 4., 5., 6., 7., 8., 9., 10., 12., 16., 20., 32.,
        ] {
            if q > 16 && !(1.875..=2.).contains(&f) {
                continue;
            }
            for case in ["round", "no_return", "two_lines"] {
                let mut t = preset(case, q, v).unwrap();
                t.layout.mounts[2].pair.drag[1] = MARK * f;
                let (r, g, pre) = observe(t);
                let [e, p] = r.balance();
                row!(
                    &mut buf,
                    q,
                    f,
                    case,
                    r.dates[3],
                    r.dates[3] + 2 * t.layout.flight(t.rate()),
                    g.first,
                    g.blank,
                    pre.low,
                    g.low,
                    r.end[2].gap(),
                    r.end[2].y[0],
                    e,
                    p
                )
            }
        }
    }
    save(dir, "friction", buf)
}

fn vary(dir: &Path, sample: bool, v: f64) {
    let mut buf=String::from("q,parameter,value,flight,release,lift,peak,blank,during,B,first_C,C,gap,omit_first,omit_low,omit_end,only_first,only_low,only_end,only_gap,eligible,contrast\n");
    for q in [2, 4, 8, 16] {
        if sample && q != 4 {
            continue;
        }
        let base = preset("cut", q, v).unwrap();
        let mut tests = vec![("base", 1., base)];
        for f in [0.5, 0.75, 0.9, 0.95, 0.99, 1.01, 1.05, 1.1, 1.25, 1.5, 2.] {
            if sample && f != 0.95 && f != 1.05 {
                continue;
            }
            for n in [
                "speed", "A_mass", "B_mass", "C_mass", "B_spring", "C_spring", "B_drag", "C_drag",
                "Z", "link", "ruler",
            ] {
                let mut t = base;
                let [a, b, c] = &mut t.layout.mounts;
                match n {
                    "speed" => t.launch.speed *= f,
                    "A_mass" => a.foot *= f,
                    "B_mass" => b.foot *= f,
                    "C_mass" => c.foot *= f,
                    "B_spring" => b.pair.spring[0] *= f,
                    "C_spring" => c.pair.spring[0] *= f,
                    "B_drag" => b.pair.drag[0] *= f,
                    "C_drag" => c.pair.drag[0] *= f,
                    "Z" => t.layout.half.z *= f,
                    "link" => b.pair.link *= f,
                    "ruler" => c.pair.mass[1] *= f,
                    _ => unreachable!(),
                }
                tests.push((n, f, t))
            }
        }
        for h in [
            4, 8, 12, 16, 24, 32, 48, 56, 60, 63, 65, 68, 72, 80, 96, 128, 192, 256,
        ] {
            let mut t = base;
            t.layout.half.units = h;
            tests.push(("length", h as f64 / 8., t));
        }
        for i in [
            1, 2, 4, 6, 8, 9, 10, 11, 13, 14, 15, 16, 20, 24, 32, 48, 64, 128, 192, 256, 384, 512,
        ] {
            let mut t = base;
            t.lift = t.layout.approach(t.rate()) + i * q;
            tests.push(("lift", i as f64 / 64., t));
        }
        // Sweep the free end across the arrival, including one tick
        // on either side. No scheduled observation for either site.
        for d in [
            -128, -64, -4, -1, 0, 1, 4, 8, 16, 32, 64, 128, 256, 512, 1024,
        ] {
            let mut t = base;
            let arr = t.layout.approach(t.rate()) + t.layout.direct.unwrap().cells(t.rate()) + 1;
            t.release = (arr as isize + d) as usize;
            tests.push(("release", d as f64, t))
        }
        for (n, f, mut t) in tests {
            let mut incoming = Vec::new();
            let rate = t.rate();
            let flight = t.layout.flight(rate);
            let (_, r) = t
                .record(|i, _, s| {
                    if i <= 10 * rate {
                        incoming.push(s.incoming[1].iter().any(|&x| x != 0.))
                    }
                })
                .unwrap();
            let w = r.win;
            let ok = w.valid()
                && r.read[1].signed >= MARK
                && w.blank <= incoming.len()
                && w.blank < t.layout.approach(rate) + 2 * flight;
            let mut active = 0usize;
            let mut a = Report::default();
            let mut b = Report::default();
            if ok {
                active = incoming[w.peak..w.blank].iter().filter(|&&x| x).count();
                t.filter = Filter::Omit(w);
                a = observe(t).0;
                t.filter = Filter::Only(w);
                b = observe(t).0;
            }
            let effect = ok
                && active == 0
                && t.release <= t.layout.approach(rate) + t.layout.direct.unwrap().cells(rate) + 1
                && r.end[1].y[0].abs() < MARK
                && r.end[2].y[0] <= -MARK
                && a.read[2].first == 0
                && b.end[2].y[0] <= -MARK;
            row!(
                &mut buf,
                q,
                n,
                f,
                flight,
                t.release,
                t.lift,
                w.peak,
                w.blank,
                active,
                r.end[1].y[0],
                r.read[2].first,
                r.end[2].y[0],
                r.end[2].gap(),
                a.read[2].first,
                ok.then_some(a.read[2].low),
                ok.then_some(a.end[2].y[0]),
                b.read[2].first,
                ok.then_some(b.read[2].low),
                ok.then_some(b.end[2].y[0]),
                ok.then_some(b.end[2].gap()),
                ok,
                effect
            )
        }
    }
    save(dir, "survey", buf)
}

fn histories(dir: &Path, sample: bool) {
    let mut buf=String::from("row,case,n,past,launch,speed,device,B_first,B_blank,B,C_first,C_blank,C,g_first,g_blank,g,low,high,pre_min,dE,dP\n");
    let mut count = 0;
    for (row, line) in STRIKES.lines().enumerate().skip(1) {
        let c = line.split(',').collect::<Vec<_>>();
        if c[7] != "step" || c[8] != "4" {
            continue;
        }
        count += 1;
        if sample && ![1, 4, 16, 90, 220, 332].contains(&count) {
            continue;
        }
        let v = c[6].parse().unwrap();
        for name in ["cut", "round", "no_return", "two_lines"] {
            let t = preset(name, 4, v).unwrap();
            let (r, g, pre) = observe(t);
            let [e, p] = r.balance();
            row!(
                &mut buf,
                row,
                c[0],
                c[1],
                c[2],
                c[5],
                v,
                name,
                r.read[1].first,
                r.read[1].blank,
                r.end[1].y[0],
                r.read[2].first,
                r.read[2].blank,
                r.end[2].y[0],
                g.first,
                g.blank,
                r.end[2].gap(),
                g.low,
                g.high,
                pre.low,
                e,
                p
            )
        }
    }
    assert_eq!(count, 332);
    save(dir, "roads", buf)
}

pub fn run(dir: &Path, sample: bool, v: f64) {
    prices(dir, sample, v);
    vary(dir, sample, v);
    histories(dir, sample)
}
