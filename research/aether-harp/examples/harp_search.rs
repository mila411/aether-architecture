#![forbid(unsafe_code)]
//! Exploratory map of the central pair. The propagation is restarted at
//! the launch for every sample. No extremum from this scan is a prediction.
use aether_harp::{lab::Lab, Setup, Spring};
use std::{env, fmt::Write, fs, path::PathBuf};
fn main() {
    let out = PathBuf::from(env::args_os().nth(1).expect("harp_search NEW_DIRECTORY"));
    fs::create_dir(&out).unwrap();
    let mut map=String::from("frequency_id,width_id,omega,d,n,first_q,first_p,first_energy,first_side,before_q,before_p,before_energy,before_side,second_q,second_p,second_energy,second_side,end_q,end_side,first_right,contacts,crossings,work,refund,energy_error,p_error,work_error\n");
    let n = 32;
    for freq in 4..=56 {
        let omega = freq as f64 / 16.;
        for width in 4..=56 {
            let d = width as f64 / (2000. * omega);
            let mut s = Setup {
                n,
                ..Setup::default()
            };
            s.load.spring = Spring::Wells { d, omega };
            let b = s.load.barrier().unwrap();
            let mut a = Lab::new(s);
            let i = n - 1;
            let mut first = -1;
            let mut cross = 0;
            let mut prev = false;
            let mut count = 0;
            let mut work = 0.;
            let mut refund = 0.;
            write!(map, "{freq},{width},{omega},{d:.16e},{n}").unwrap();
            for tick in 1..=28 * n {
                let r = a.step();
                let p = a.world().pairs()[i];
                if p.q > 0. && first < 0 {
                    first = tick as i32
                }
                if (p.q > 0.) != prev {
                    cross += 1;
                    prev = p.q > 0.
                }
                let w = r.cells[i].work / b;
                if w > 0. {
                    work += w
                } else {
                    refund -= w
                }
                if tick % n == 0 {
                    let v = a.audit();
                    if tick >= 12 * n {
                        assert_eq!(v.light(), 0.)
                    }
                }
                if [13 * n, 20 * n, 21 * n].contains(&tick) {
                    write!(
                        map,
                        ",{:.10e},{:.10e},{:.10e},{}",
                        p.q / d,
                        p.p / (omega * d),
                        s.load.density(p) / b,
                        s.load.confined(p)
                    )
                    .unwrap();
                }
                if r.cells[i].gain != 0. {
                    count += 1
                }
            }
            let l = a.world().pairs()[i];
            assert!(count > 0);
            writeln!(
                map,
                ",{:.10e},{},{first},{},{cross},{work:.10e},{refund:.10e},{:.6e},{:.6e},{:.6e}",
                l.q / d,
                s.load.confined(l),
                a.contacts.len(),
                a.balance_error,
                a.momentum_error,
                a.work_error
            )
            .unwrap();
        }
    }
    fs::write(out.join("well_map.csv"), map).unwrap();
}
