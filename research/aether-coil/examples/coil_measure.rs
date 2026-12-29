#![forbid(unsafe_code)]
//! Work in the unilluminated strip, with and without returning light.
use aether_coil::{
    lab::{limit, narrow, Bench},
    *,
};
use std::{fmt::Write, fs, path::Path};

fn save(out: &Path, name: &str, v: String) {
    println!("{} {}", name, v.lines().count() - 1);
    fs::write(out.join(format!("{name}.csv")), v).unwrap();
}

fn short(n: usize) -> Setup {
    Setup {
        n,
        ..Setup::default()
    }
}
fn variants(n: usize) -> [(&'static str, Setup); 12] {
    let s = short(n);
    [
        ("loop", s),
        (
            "edge",
            Setup {
                opening: Some(narrow()),
                ..s
            },
        ),
        (
            "open_a",
            Setup {
                taps: [1., 0.],
                ..s
            },
        ),
        (
            "open_b",
            Setup {
                taps: [0., 1.],
                ..s
            },
        ),
        (
            "fixed",
            Setup {
                geometry: Geometry::Fixed,
                ..s
            },
        ),
        (
            "material",
            Setup {
                geometry: Geometry::Material,
                ..s
            },
        ),
        (
            "light",
            Setup {
                masses: [1.; 2],
                ..s
            },
        ),
        (
            "heavy",
            Setup {
                masses: [256.; 2],
                ..s
            },
        ),
        (
            "tapped",
            Setup {
                taps: [0.05; 2],
                ..s
            },
        ),
        ("early", Setup { arms: [9.; 2], ..s }),
        (
            "late",
            Setup {
                arms: [11.; 2],
                ..s
            },
        ),
        (
            "long",
            Setup {
                arms: [26.; 2],
                ..s
            },
        ),
    ]
}

fn cases(out: &Path, fine: bool) {
    let mut states=String::from("case,n,cut,visits,closed,open,mid_l,mid_r,work,first,second,centre_a,centre_b,flight,reading,light,skin,guide,escaped,transverse,limit,span,slip_a,slip_b,ended,energy_error,p_error,x_error,route_error\n");
    let mut faces = String::from("case,n,port,local_visit,start,end,energy,centroid,sd\n");
    let mut marks=String::from("case,n,number,start,end,sign,sites,work,impulse,absolute,centre,core,middle_l,middle_r,peak\n");
    for n in [16usize, 32, 64, 128] {
        if !fine && n > 32 {
            break;
        }
        for (name, s) in variants(n) {
            if n == 128 && !["loop", "edge", "material", "fixed"].contains(&name) {
                continue;
            }
            let mut b = Bench::new(s).unwrap();
            let nf = n as f64;
            for t in [11, 15, 19, 25, 35, 67, 99] {
                if n == 128 && t > 35 {
                    break;
                }
                while b.tick < t * n {
                    b.step().unwrap();
                    if n == 32 && t <= 35 {
                        b.audit().unwrap();
                    }
                }
                let v = b.audit().unwrap();
                let m = &b.marks;
                let first = m.whole.first();
                let other = m.whole.get(1);
                let [l, r] = m.closed_middle(b.tick);
                write!(
                    states,
                    "{name},{n},{t},{},{},{},{l},{r}",
                    b.visits(),
                    b.count(),
                    m.whole.len() - b.count()
                )
                .unwrap();
                let a = &b.balance;
                for x in [
                    a.work.get(),
                    first.map_or(0., |p| p.work.get()),
                    other.map_or(0., |p| p.work.get()),
                    first.map_or(-2., |p| p.centre()),
                    other.map_or(-2., |p| p.centre()),
                    s.rest_flight(),
                    m.estimate(b.tick).unwrap_or(-1.),
                    v.light(),
                    v.skin(),
                    v.guides(),
                    a.escape(),
                    a.crossing(),
                    limit(s).unwrap_or(-1.),
                    v.width,
                    v.slip[0],
                    v.slip[1],
                ] {
                    write!(states, ",{x:.16e}").unwrap();
                }
                writeln!(
                    states,
                    ",{},{:.6e},{:.6e},{:.6e},{:.6e}",
                    b.ended() as u8,
                    a.de,
                    a.dp,
                    a.dx,
                    a.route_error
                )
                .unwrap();
            }
            for (port, hits) in b.visits.iter().enumerate() {
                for (j, hit) in hits.iter().enumerate().filter(|(_, h)| h.end < b.tick) {
                    writeln!(
                        faces,
                        "{name},{n},{port},{},{},{},{:.16e},{:.16e},{:.16e}",
                        j + 1,
                        hit.start,
                        hit.end,
                        hit.energy(),
                        (hit.start as f64 + hit.mean()) / nf,
                        hit.variance().sqrt() / nf
                    )
                    .unwrap();
                }
            }
            for (j, m) in b.marks.whole.iter().take(b.count()).enumerate() {
                write!(
                    marks,
                    "{name},{n},{},{},{},{},{}",
                    j + 1,
                    m.start,
                    m.end,
                    m.sign(),
                    m.sites
                )
                .unwrap();
                for x in [
                    m.work.get(),
                    m.impulse.get(),
                    m.absolute.get(),
                    m.centre(),
                    m.core.get(),
                    m.middle[0].get(),
                    m.middle[1].get(),
                    m.peak_density,
                ] {
                    write!(marks, ",{x:.16e}").unwrap()
                }
                marks.push('\n');
            }
        }
    }
    save(out, "states", states);
    save(out, "visits", faces);
    save(out, "marks", marks);
}

fn interventions(out: &Path, fine: bool) {
    let mut cuts=String::from("n,collect,actual_tick,cut,visits,work,after,caught,px,pz,closed,mid_l,mid_r,positive,negative,seal,error,energy_error,p_error\n");
    let mut pairs =
        String::from("n,collect,slot,start,end,work,impulse,centre,core,middle_l,middle_r\n");
    for n in [16, 32, 64, 128] {
        if !fine && n > 16 {
            break;
        }
        let mut source = Bench::new(short(n)).unwrap();
        for t in [1, 5, 9, 13, 17, 21, 25, 29] {
            if n == 128 && t > 13 {
                break;
            }
            source.through(t * n).unwrap();
            // The late end of a dispersed pulse can still be in a face.
            // Keep its requested time and record the first available cut.
            while source.world().inventory().in_faces > 0. {
                assert!(source.tick < (t + 1) * n);
                source.step().unwrap();
            }
            let at = source.tick;
            let mut cut = source.clone();
            let before = cut.balance.work.get();
            cut.intercept().unwrap();
            for horizon in [35, 67, 131] {
                if n == 128 && horizon > 35 {
                    break;
                }
                let state = cut.through(horizon * n).unwrap();
                assert_eq!(state.light(), 0.);
                let m = &cut.marks;
                let a = &cut.balance;
                let [l, r] = m.closed_middle(cut.tick);
                let count = cut.count();
                let pos = m.whole.iter().take(count).filter(|p| p.sign() > 0).count();
                let neg = m.whole.iter().take(count).filter(|p| p.sign() < 0).count();
                writeln!(cuts,"{n},{t},{at},{horizon},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{count},{l},{r},{pos},{neg},{},{:.6e},{:.6e},{:.6e}",cut.visits(),a.work.get(),a.work.get()-before,a.caught,a.caught_p.x,a.caught_p.z,cut.ended() as u8,a.route_error,a.de,a.dp).unwrap();
                if horizon == 35 {
                    for (i, k) in m.whole.iter().take(count).enumerate() {
                        writeln!(
                            pairs,
                            "{n},{t},{},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
                            i + 1,
                            k.start,
                            k.end,
                            k.work.get(),
                            k.impulse.get(),
                            k.centre(),
                            k.core.get(),
                            k.middle[0].get(),
                            k.middle[1].get()
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
    save(out, "captures", cuts);
    save(out, "after", pairs);
}

type Band = Vec<(f64, f64)>;
fn compare(first: &[Band], second: &[Band]) -> (usize, usize, usize, f64) {
    let (mut direct, mut mirror, mut paired, mut worst) = (0, 0, 0, 0_f64);
    let same = |a: &(f64, f64), b: &(f64, f64)| {
        a.0.to_bits() == b.0.to_bits() && a.1.to_bits() == b.1.to_bits()
    };
    for (a, b) in first.iter().zip(second) {
        let last = a.len() - 1;
        for (i, u) in a.iter().enumerate() {
            direct += usize::from(!same(u, &b[i]));
            mirror += usize::from(!same(u, &b[last - i]));
            worst = worst
                .max((u.0 - b[last - i].0).abs())
                .max((u.1 - b[last - i].1).abs());
            if i < a.len() / 2 {
                let sum = |r: &Band| (r[i].0 + r[last - i].0, r[i].1 + r[last - i].1);
                paired += usize::from(!same(&sum(a), &sum(b)));
            }
        }
    }
    (direct, mirror, paired, worst)
}

const EDGE:&str="scan,n,cut,mass,energy,drag,yield_speed,flight,clearance,edge,visits,last_exit,rows,samples,first_difference,left,escaped,closed,first,second,spacing,sign_a,sign_b,work_a,work_b,work_total,centre_a,centre_b,length_a,length_b,direct_mismatch,mirror_mismatch,pair_mismatch,mirror_error,mirror,complete_same,mid_l,mid_r,energy_error,p_error\n";

/// Compare every sample at every external port, including the empty ticks.
/// Neither world can read the other or the arrays below.
fn edge(rows: &mut String, label: &str, s: Setup, end: usize) {
    let n = s.n;
    let mut a = Bench::new(s).unwrap();
    let mut b = Bench::new(Setup { drag: 0., ..s }).unwrap();
    let mut data: [Vec<Band>; 2] = Default::default();
    let (mut first_diff, mut escaped_rows, mut samples) = (None, 0, 0);
    let mut earliest = usize::MAX;
    for j in 0..end * n {
        let r = a.step().unwrap();
        let other = b.step().unwrap();
        if r.escaped != other.escaped || r.missed != other.missed {
            first_diff.get_or_insert(j);
        }
        for v in r.escaped.iter().chain(&r.missed) {
            if !v.is_empty() {
                escaped_rows += 1;
                samples += v.len()
            }
        }
        if a.last_active == j + 1 {
            for (i, &(p, _)) in r.band.iter().enumerate() {
                if p != 0. {
                    earliest = earliest.min(j + (11 * n / 4 + 1) + i.min(2 * n - 1 - i))
                }
            }
            if let Some(d) = data.get_mut(a.marks.whole.len() - 1) {
                d.push(r.band)
            }
        }
    }
    let v = a.audit().unwrap();
    let other = b.audit().unwrap();
    if let Some(j) = first_diff {
        assert!(j >= earliest);
    }
    let complete = first_diff.is_none() && v.light() == 0. && other.light() == 0.;
    let closed = a.count();
    let [l, r] = a.marks.closed_middle(a.tick);
    let [u, z] = data.each_ref().map(Vec::len);
    let (different, mirror, pair, error) = compare(&data[0], &data[1]);
    let exact = closed >= 2 && u == z && mirror == 0;
    let mut summary = [-1_i64; 2];
    let mut signs = [0; 2];
    let mut work = [0.; 2];
    let mut x = [-2.; 2];
    for (i, m) in a.marks.whole.iter().take(2).enumerate() {
        summary[i] = m.start as i64;
        signs[i] = m.sign();
        work[i] = m.work.get();
        x[i] = m.centre();
    }
    let aperture = s.opening.unwrap();
    let [first, second] = summary;
    let dt = if closed >= 2 { second - first } else { -1 };
    write!(rows,"{label},{n},{end},{},{},{},{},{},{},{},{},{},{escaped_rows},{samples},{},{:.16e},{:.16e},{closed},{first},{second},{dt},{},{},",s.masses[0],s.dose,s.drag,s.threshold,s.rest_flight(),aperture.clearance,aperture.edge,a.visits(),a.last_escape.map_or(-1,|j|j as i64),first_diff.map_or(-1,|j|j as i64),v.light(),a.balance.escape(),signs[0],signs[1]).unwrap();
    writeln!(rows,"{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{u},{z},{different},{mirror},{pair},{error:.16e},{},{},{l},{r},{:.6e},{:.6e}",work[0],work[1],a.balance.work.get(),x[0],x[1],exact as u8,complete as u8,a.balance.de,a.balance.dp).unwrap();
}

fn entrances(out: &Path, fine: bool) {
    let mut rows = String::from(EDGE);
    for n in [8, 16, 24, 32, 48, 64, 96, 128, 192, 256] {
        if !fine && n > 32 {
            break;
        }
        let s = Setup {
            opening: Some(narrow()),
            ..short(n)
        };
        edge(&mut rows, "mesh", s, 25);
    }
    let s = Setup {
        opening: Some(narrow()),
        ..short(if fine { 32 } else { 16 })
    };
    for i in 0..=80 {
        edge(
            &mut rows,
            "gap",
            Setup {
                opening: Some(Opening {
                    clearance: i as f64 / 2000.,
                    ..narrow()
                }),
                ..s
            },
            35,
        );
    }
    for i in 1..=16 {
        edge(
            &mut rows,
            "width",
            Setup {
                opening: Some(Opening {
                    edge: i as f64 / 1000.,
                    ..narrow()
                }),
                ..s
            },
            35,
        );
    }
    for i in 1..=32 {
        edge(
            &mut rows,
            "mass",
            Setup {
                masses: [i as f64; 2],
                ..s
            },
            35,
        );
        edge(
            &mut rows,
            "dose",
            Setup {
                dose: i as f64 / 64.,
                ..s
            },
            35,
        );
        edge(
            &mut rows,
            "yield",
            Setup {
                threshold: i as f64 / 128.,
                ..s
            },
            35,
        );
    }
    for i in (-24..=24).step_by(if fine { 1 } else { 2 }) {
        edge(
            &mut rows,
            "arm",
            Setup {
                arms: [10., 10. + i as f64 / 4.],
                ..s
            },
            35,
        );
    }
    for drag in [0.25, 0.5, 1., 2., 8., 16., 32., 64., 128.] {
        edge(&mut rows, "drag", Setup { drag, ..s }, 35);
    }
    save(out, "aperture", rows);
}

fn gauge(out: &Path, fine: bool) {
    let mut rows=String::from("study,path,n,offset,flight,mass,energy,tap,closed,first,second,sign_a,sign_b,work_a,work_b,x_a,x_b,estimate,error,closest_cell,work,escaped,light,energy_error,p_error\n");
    let mut one = |label: &str, s: Setup| {
        let n = s.n;
        let mut a = Bench::new(s).unwrap();
        let v = a.through(19 * n).unwrap();
        let mut x = [-2.; 2];
        let mut w = [0.; 2];
        let mut t = [-1_i64; 2];
        let mut sign = [0; 2];
        for (i, m) in a.marks.whole.iter().take(2).enumerate() {
            x[i] = m.centre();
            w[i] = m.work.get();
            t[i] = m.start as i64;
            sign[i] = m.sign();
        }
        let r = a.marks.estimate(a.tick);
        let error = r.map(|k| k - s.rest_flight());
        let ticks = ((s.rest_flight() - 4.) * n as f64).round() as i64;
        let nearest = r.is_some_and(|k| ((k - 4.) * n as f64).round() as i64 == ticks);
        write!(
            rows,
            "{label},{:?},{n},{ticks},{},{},{},{},{},{},{},{},{},",
            s.geometry,
            s.rest_flight(),
            s.masses[0],
            s.dose,
            s.taps[0],
            a.count(),
            t[0],
            t[1],
            sign[0],
            sign[1]
        )
        .unwrap();
        writeln!(rows,"{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{:.16e},{:.16e},{:.16e},{:.6e},{:.6e}",w[0],w[1],x[0],x[1],r.unwrap_or(-1.),error.unwrap_or(-2.),nearest as u8,a.balance.work.get(),a.balance.escape(),v.light(),a.balance.de,a.balance.dp).unwrap();
    };
    for n in [16, 32, 64, 128] {
        if !fine && n > 16 {
            break;
        }
        let low = if n >= 128 { -4 } else { -(n as i32) * 3 / 4 };
        for j in low..=-low {
            let base = Setup {
                arms: [10., 10. + (j as f64) * C / (n as f64)],
                ..short(n)
            };
            for geometry in [Geometry::Fixed, Geometry::Material, Geometry::Free] {
                one("offset", Setup { geometry, ..base });
            }
        }
    }
    let n = if fine { 32 } else { 16 };
    for i in (0..=32).step_by(if fine { 1 } else { 2 }) {
        let s = Setup {
            arms: [4. + i as f64 / 4.; 2],
            ..short(n)
        };
        one("road", s);
    }
    for taps in (0..=100).map(|k| [k as f64 / 100.; 2]) {
        one("tap", Setup { taps, ..short(n) });
    }
    for m in [0.5, 1., 2., 4., 8., 16., 32., 64.] {
        for j in [-4, -1, 0, 1, 4] {
            one(
                "mass",
                Setup {
                    masses: [m; 2],
                    arms: [10., 10. + (j as f64) / 2.],
                    ..short(n)
                },
            );
        }
    }
    for i in 1..=40 {
        one(
            "dose",
            Setup {
                dose: i as f64 / 64.,
                ..short(n)
            },
        );
    }
    save(out, "gauge", rows);
}

fn duration(out: &Path, fine: bool) {
    let mut rows=String::from("case,n,cut,visits,closed,open,mid_l,mid_r,positive,negative,last,work,light,skin,guide,escaped,span,transverse,limit,complete,px_floor,energy_error,p_error,route_error,ended\n");
    for n in [16, 32, 64] {
        if !fine && n > 16 {
            break;
        }
        for (name, s) in variants(n) {
            if n == 64 && !["loop", "edge", "long"].contains(&name) {
                continue;
            }
            let mut a = Bench::new(s).unwrap();
            for t in [16, 32, 64, 128, 256, 512, 1024, 2048] {
                if !fine && t > 64 {
                    break;
                }
                if n == 64 && t > 512 {
                    break;
                }
                let v = a.through(t * n).unwrap();
                let [l, r] = a.marks.closed_middle(a.tick);
                let k = a.count();
                let m = &a.marks.whole;
                let pos = m.iter().take(k).filter(|z| z.sign() > 0).count();
                let neg = m.iter().take(k).filter(|z| z.sign() < 0).count();
                let b = &a.balance;
                let u = b.crossing();
                let complete = v.in_bends == 0. && v.in_span == 0.;
                let cap = limit(s);
                let floor = if complete {
                    cap.map_or(0., |h| s.dose * (u / h).powi(2))
                } else {
                    -1.
                };
                if complete {
                    assert!(v.guides() + 1e-11 >= floor)
                }
                write!(
                    rows,
                    "{name},{n},{t},{},{k},{},{l},{r},{pos},{neg},{}",
                    a.visits(),
                    m.len() - k,
                    a.last_active
                )
                .unwrap();
                for x in [
                    b.work.get(),
                    v.light(),
                    v.skin(),
                    v.guides(),
                    b.escape(),
                    v.width,
                    u,
                    cap.unwrap_or(-1.),
                ] {
                    write!(rows, ",{x:.16e}").unwrap();
                }
                writeln!(
                    rows,
                    ",{},{floor:.16e},{:.6e},{:.6e},{:.6e},{}",
                    complete as u8,
                    b.de,
                    b.dp,
                    b.route_error,
                    a.ended() as u8
                )
                .unwrap();
            }
        }
    }
    save(out, "duration", rows);
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (dir, fine) = match args.as_slice() {
        [d] => (d, false),
        [d, flag] if flag == "--fine" => (d, true),
        _ => panic!("usage: coil_measure NEW_DIRECTORY [--fine]"),
    };
    let out = Path::new(dir);
    fs::create_dir(out).unwrap();
    cases(out, fine);
    interventions(out, fine);
    entrances(out, fine);
    gauge(out, fine);
    duration(out, fine);
}
