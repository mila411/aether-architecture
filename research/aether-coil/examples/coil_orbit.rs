#![forbid(unsafe_code)]
//! After discovering the reflected pair, change the initial sampling,
//! break its symmetry and check for any possible third payment.
use aether_coil::{
    lab::{narrow, Bench},
    *,
};
use std::{fmt::Write, fs, path::Path};
fn save(out: &Path, name: &str, v: String) {
    println!("{} {}", name, v.lines().count() - 1);
    fs::write(out.join(format!("{name}.csv")), v).unwrap()
}
type Sample = (f64, f64);
fn equal(a: Sample, b: Sample) -> bool {
    a.0.to_bits() == b.0.to_bits() && a.1.to_bits() == b.1.to_bits()
}

const HEADER:&str="study,n,drag,sampling,bias,dose,clearance,threshold,flight,visits,exit,light,closed,positive,centre_l,centre_r,start_a,start_b,work_a,work_b,x_a,x_b,direct,flipped,paired,peak,total,quiet,next_peak,margin,closed40,extra,energy_error,p_error\n";
fn inspect(rows: &mut String, study: &str, s: Setup) {
    let n = s.n;
    let mut a = Bench::new(s).unwrap();
    let mut window = Vec::new();
    let (mut direct, mut flipped, mut paired, mut worst) = (0, 0, 0, 0_f64);
    for j in 0..24 * n {
        let b = a.step().unwrap().band;
        if (11 * n..15 * n).contains(&j) {
            window.push(b);
        } else if (19 * n..23 * n).contains(&j) {
            let r = &window[j - 19 * n];
            for (i, u) in r.iter().enumerate() {
                let k = 2 * n - 1 - i;
                let v = b[k];
                direct += usize::from(!equal(*u, b[i]));
                flipped += usize::from(!equal(*u, v));
                if i < n {
                    let sum = |p: &[Sample]| (p[i].0 + p[k].0, p[i].1 + p[k].1);
                    paired += usize::from(!equal(sum(r), sum(&b)));
                }
                worst = worst.max((u.0 - v.0).abs()).max((u.1 - v.1).abs());
            }
        }
    }
    let v = a.audit().unwrap();
    let visits = a.visits();
    let [l, r] = a.marks.closed_middle(a.tick);
    let mut t = [-1_i64; 2];
    let mut work = [0.; 2];
    let mut centres = [-2.; 2];
    for (i, m) in a.marks.whole.iter().take(2).enumerate() {
        t[i] = m.start as i64;
        work[i] = m.work.get();
        centres[i] = m.centre();
    }
    let closed = a.count();
    let pos = a
        .marks
        .whole
        .iter()
        .take(closed)
        .filter(|p| p.sign() > 0)
        .count();
    let (source, bias) = match s.footprint {
        Footprint::Sampled => ("sampled", 0.),
        Footprint::Paired { bias } => ("paired", bias),
    };
    let next = a.quiet_period().unwrap();
    let paid = a.balance.work.get();
    let last = a.last_escape.map_or(-1, |x| x as i64);
    a.through(40 * n).unwrap();
    if next.is_some() {
        assert!(a.ended() && paid == a.balance.work.get())
    }
    write!(rows,"{study},{n},{},{source},{bias},{},{},{},{},{visits},{last},{:.16e},{closed},{pos},{l},{r},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{direct},{flipped},{paired},{worst:.16e},",s.drag,s.dose,s.opening.unwrap().clearance,s.threshold,s.rest_flight(),v.light(),t[0],t[1],work[0],work[1],centres[0],centres[1]).unwrap();
    writeln!(
        rows,
        "{paid:.16e},{},{:.16e},{:.16e},{},{:.16e},{:.6e},{:.6e}",
        next.is_some() as u8,
        next.unwrap_or(-1.),
        next.map_or(-2., |x| s.threshold - x),
        a.count(),
        a.balance.work.get() - paid,
        a.balance.de,
        a.balance.dp
    )
    .unwrap();
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (dir, fine) = match args.as_slice() {
        [d] => (d, false),
        [d, flag] if flag == "--fine" => (d, true),
        _ => panic!("usage: coil_orbit NEW_DIRECTORY [--fine]"),
    };
    let out = Path::new(dir);
    fs::create_dir(out).unwrap();
    let mut tests = String::from(HEADER);
    let base = Setup {
        opening: Some(narrow()),
        ..Setup::default()
    };
    for n in [
        8, 16, 24, 32, 40, 48, 64, 80, 88, 96, 104, 120, 128, 160, 192, 224, 256,
    ] {
        if !fine && n > 32 {
            break;
        }
        for drag in [4., 64.] {
            for footprint in [
                Footprint::Sampled,
                Footprint::Paired { bias: 0. },
                Footprint::Paired { bias: 0.01 },
                Footprint::Paired { bias: -0.01 },
            ] {
                inspect(
                    &mut tests,
                    "symmetry",
                    Setup {
                        n,
                        drag,
                        footprint,
                        ..base
                    },
                );
            }
        }
    }
    save(out, "symmetry", tests);
    let mut grid = String::from(HEADER);
    for n in [16, 32, 64, 128, 256] {
        if !fine && n > 32 {
            break;
        }
        for drag in [
            4., 8., 12., 16., 24., 32., 40., 48., 56., 64., 72., 80., 96., 112., 128.,
        ] {
            inspect(&mut grid, "load", Setup { n, drag, ..base });
        }
    }
    let s = Setup {
        n: if fine { 64 } else { 16 },
        drag: 64.,
        ..base
    };
    for i in 0..=48 {
        inspect(
            &mut grid,
            "gap",
            Setup {
                opening: Some(Opening {
                    clearance: i as f64 / 2000.,
                    ..narrow()
                }),
                ..s
            },
        );
    }
    for i in -12..=12 {
        inspect(
            &mut grid,
            "dose",
            Setup {
                dose: 0.25 + i as f64 / 256.,
                ..s
            },
        );
        inspect(
            &mut grid,
            "yield",
            Setup {
                threshold: 0.125 + i as f64 / 512.,
                ..s
            },
        );
        inspect(
            &mut grid,
            "flight",
            Setup {
                arms: [10., 10. + i as f64 * C / (s.n as f64)],
                ..s
            },
        );
    }
    save(out, "quiet", grid);
}
