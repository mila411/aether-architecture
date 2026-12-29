#![forbid(unsafe_code)]
//! An outside bound on future readings without a test for silence.
//! Use the checked strike archive, including the twelve missing ones.
//! The running catches never see this calculation or its conclusion.
use aether_felt::{
    bench::{standard, MARK, SECTIONS},
    Layout, State,
};
use std::{env, fmt::Write, fs, path::Path};
const STRIKES: &str = include_str!("../../../docs/felt/roads.csv");
const SCALE: f64 = (1_u64 << 42) as f64;

fn label(z: f64, span: f64) -> &'static str {
    if z - span >= MARK {
        "plus"
    } else if z + span <= -MARK {
        "minus"
    } else if z.abs() + span < MARK {
        "blank"
    } else {
        "open"
    }
}

/// A feasible static reference at every site. Move radially inward
/// if necessary and round to a dyadic grid. The reference is a
/// comparison state, never a replacement of the measured one.
fn bound(out: &mut String, d: Layout, sites: [State; 3], field: f64) {
    let mut delta = field;
    let mut refs = [[0.; 2]; 3];
    for (i, y) in sites.iter().enumerate() {
        let shoe = d.sites[i];
        let load = shoe.strain(y.x);
        let mut s = 1_f64;
        for (f, p) in shoe.drag.into_iter().zip(load) {
            if p.abs() > f * 0.99999 {
                s = s.min(f * 0.99999 / p.abs())
            }
        }
        let z = y.x.map(|u| (u * s * SCALE).trunc() / SCALE);
        assert!(shoe.holds(State { x: z, v: [0.; 2] }));
        delta += shoe.energy(State {
            x: [y.x[0] - z[0], y.x[1] - z[1]],
            v: y.v,
        });
        refs[i] = z;
        for x in y.x.into_iter().chain(y.v).chain(z) {
            write!(out, ",{x:e}").unwrap()
        }
    }
    write!(out, ",{delta:e}").unwrap();
    for (d, z) in d.sites.into_iter().zip(refs) {
        let radius = (2. * delta / d.stiffness()).sqrt() * (1. + 1e-8) + 1e-14;
        write!(out, ",{radius:e},{}", label(z[0], radius)).unwrap()
    }
    out.push('\n');
}
fn initial(header: &str) -> String {
    let mut out = header.to_string();
    for site in ['A', 'B', 'C'] {
        for k in ["x", "y", "v", "u", "ref_x", "ref_y"] {
            write!(out, ",{site}_{k}").unwrap()
        }
    }
    out.push_str(",delta,rA,class_A,rB,class_B,rC,class_C\n");
    out
}
fn main() {
    let mut args = env::args().skip(1).peekable();
    let small = args.peek().is_some_and(|a| a == "--sample");
    if small {
        args.next();
    }
    let path = args.next().expect("felt_future [--sample] NEW_DIRECTORY");
    assert!(args.next().is_none());
    let dir = Path::new(&path);
    fs::create_dir(dir).unwrap();
    let mut atlas = initial("case,n,past,device,case_in,tick,fixed,field");
    let mut sequence = initial("device,case_in,tick,field");
    let q = 4;
    let mut count = 0;
    for line in STRIKES.lines().skip(1) {
        let row: Vec<_> = line.split(',').collect();
        let (road, n, past) = (row[0], row[1], row[2]);
        let base = road == "base" && n == "64";
        if row[7] != "step" || row[8] != "4" || small && !base {
            continue;
        }
        let v = row[6].parse().unwrap();
        for (device, case) in [
            ("hold", "main"),
            ("hold", "both"),
            ("echo", "main"),
            ("shed", "main"),
            ("pair", "main"),
            ("pair", "both"),
        ] {
            let t = standard(device, case, q, v).unwrap();
            let r = t
                .observe(
                    |_| 1.,
                    |j, f, _| {
                        if base && past == "bare" && j % SECTIONS == 0 {
                            let e = f.field_energy();
                            write!(sequence, "{device},{case},{j},{e:e}").unwrap();
                            bound(&mut sequence, t.layout, f.sites(), e)
                        }
                    },
                )
                .unwrap();
            let end = if r.fixed != 0 {
                r.fixed
            } else {
                aether_felt::bench::HORIZON * t.rate()
            };
            write!(
                atlas,
                "{road},{n},{past},{device},{case},{end},{},{:e}",
                r.fixed, r.field
            )
            .unwrap();
            bound(&mut atlas, t.layout, r.end, r.field);
            count += 1;
        }
    }
    assert_eq!(count, if small { 24 } else { 1992 });
    for (name, table) in [("future", atlas), ("approach", sequence)] {
        println!("{name} {} rows", table.lines().count() - 1);
        fs::write(dir.join(format!("{name}.csv")), table).unwrap();
    }
}
