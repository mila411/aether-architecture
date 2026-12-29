#![forbid(unsafe_code)]
//! Post-sweep follow-up. A one-percent tap step moved the observed boundary
//! between n=32 and n=64. Bracket a switch, without assuming uniqueness.
use aether_coil::{lab::Bench, Geometry, Setup};
use std::{collections::BTreeMap, fmt::Write, fs, path::Path};

#[derive(Clone, Copy, Default)]
struct Report {
    peak: [f64; 2],
    time: [usize; 2],
    site: [usize; 2],
    work: [f64; 2],
    escaped: f64,
    error: f64,
}
fn test(n: usize, path: Geometry, tap: f64) -> Report {
    let s = Setup {
        n,
        geometry: path,
        taps: [tap; 2],
        ..Setup::default()
    };
    let mut a = Bench::new(s).unwrap();
    let mut out = Report::default();
    for j in 0..19 * n {
        let index = match j / n {
            11..=13 => Some(0),
            15..=17 => Some(1),
            _ => None,
        };
        if let Some(k) = index {
            let [f, b] = a.world().skins();
            for i in 7 * n..9 * n {
                let v = (f.speed(i) - b.speed(i)) * (1. - 2. * k as f64);
                if v > out.peak[k] {
                    out.peak[k] = v;
                    out.time[k] = j;
                    out.site[k] = i;
                }
            }
        }
        let r = a.step().unwrap();
        for &(p, w) in &r.band {
            if w > 0. {
                let k = index.expect("unanticipated work outside the two comparison windows");
                assert!(p * (1. - 2. * k as f64) > 0.);
                out.work[k] += w;
            }
        }
    }
    a.audit().unwrap();
    out.escaped = a.balance.escape();
    out.error = a.balance.de.max(a.balance.dp);
    for k in 0..2 {
        assert_eq!(out.work[k] > 0., out.peak[k] > s.threshold)
    }
    out
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (dir, fine) = match args.as_slice() {
        [d] => (d, false),
        [d, flag] if flag == "--fine" => (d, true),
        _ => panic!("usage: coil_bounds NEW_DIRECTORY [--fine]"),
    };
    let out = Path::new(dir);
    fs::create_dir(out).unwrap();
    let mut rates = String::from(
        "n,path,tap,first,second,peak_a,peak_b,t_a,t_b,i_a,i_b,w_a,w_b,escaped,error\n",
    );
    let mut bounds =
        String::from("n,path,mark,low,high,work_low,margin_low,margin_high,checks,reversals\n");
    const DEN: u32 = 100 * 32768;
    for n in [16, 32, 64, 128, 256] {
        if !fine && n > 32 {
            break;
        }
        for path in [Geometry::Free, Geometry::Fixed, Geometry::Material] {
            if path != Geometry::Free && n != 64 {
                continue;
            }
            let mut memo = BTreeMap::new();
            let fraction = |i: u32| i as f64 / DEN as f64;
            let mut point = |i: u32| *memo.entry(i).or_insert_with(|| test(n, path, fraction(i)));
            for percent in [
                0, 10, 12, 13, 14, 15, 16, 20, 30, 31, 32, 33, 34, 40, 50, 100,
            ] {
                point(percent * 32768);
            }
            let mut brackets = [(0, DEN); 2];
            for (k, (l, h)) in brackets.iter_mut().enumerate() {
                while *h > *l + 1 {
                    let m = (*l + *h) / 2;
                    if point(m).work[k] > 0. {
                        *l = m
                    } else {
                        *h = m
                    }
                }
            }
            for (k, (l, h)) in brackets.into_iter().enumerate() {
                let (a, b) = (memo[&l], memo[&h]);
                assert!(a.work[k] > 0. && b.work[k] == 0.);
                let mut off = false;
                let mut rises = 0;
                for r in memo.values() {
                    rises += usize::from(off && r.work[k] > 0.);
                    off = r.work[k] == 0.;
                }
                writeln!(
                    bounds,
                    "{n},{path:?},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{rises}",
                    k + 1,
                    fraction(l),
                    fraction(h),
                    a.work[k],
                    a.peak[k] - 0.125,
                    b.peak[k] - 0.125,
                    memo.len()
                )
                .unwrap();
            }
            for (i, r) in memo {
                writeln!(rates,"{n},{path:?},{:.16e},{},{},{:.16e},{:.16e},{},{},{},{},{:.16e},{:.16e},{:.16e},{:.6e}",fraction(i),(r.work[0]>0.)as u8,(r.work[1]>0.)as u8,r.peak[0],r.peak[1],r.time[0],r.time[1],r.site[0],r.site[1],r.work[0],r.work[1],r.escaped,r.error).unwrap();
            }
        }
    }
    fs::write(out.join("brackets.csv"), bounds).unwrap();
    fs::write(out.join("taps.csv"), rates).unwrap();
}
