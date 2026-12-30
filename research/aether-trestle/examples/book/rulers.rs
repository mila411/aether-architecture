use super::{save, MESHES};
use aether_trestle::{
    bench::{sign, MARK},
    scale::{Charge, Scales},
};
use std::{fmt::Write, path::Path};

pub fn run(dir: &Path, sample: bool) {
    let mut traces=String::from("charge,k,t,hand,scale,foot,gap,other_hand,other_scale,other_foot,other_gap,relative_speed,other_speed,dry,other_dry\n");
    let mut atlas=String::from("charge,k,q,ticks,mark_1,blank_1,stop_1,mark_2,blank_2,stop_2,peak_1,peak_2,end_1,end_2,hand_1,hand_2,scale_1,scale_2,max_gap,max_speed,max_dry,sign_conflicts,first_conflict,first_shift,paid,dry,dry_2,numerical,numerical_2,p_error,e_error,held\n");
    for &q in MESHES {
        if sample && q != 4 {
            continue;
        }
        let rate = 64 * q;
        for charge in [Charge::Empty, Charge::Loaded] {
            for k in [0.75, 0.95, 0.99, 0.999, 1., 1.001, 1.01, 1.05, 1.25] {
                let mut w = Scales::new(charge, k, rate).unwrap();
                assert_eq!(w.paid[0], w.paid[1]);
                assert!(w.initial.iter().all(|&y| w.mount.momentum(y) == 0.));
                let mut above = [None; 2];
                let mut blank = [None; 2];
                let mut last = [0; 2];
                let mut high = [0_f64; 2];
                let mut errors = [0_f64; 5];
                let (mut different, mut first, mut shifted) = (0, 0, 0);
                let n = 6 * rate;
                for t in 0..=n {
                    if t > 0 {
                        w.advance().unwrap()
                    }
                    for i in 0..2 {
                        let s = w.state[i];
                        let value = s.gap();
                        if s.sliding() {
                            last[i] = t
                        }
                        high[i] = high[i].max(value);
                        if sign(value) != 0 {
                            above[i].get_or_insert(t);
                        } else if above[i].is_some() {
                            blank[i].get_or_insert(t);
                        }
                        errors[3] = errors[3].max(w.mount.momentum(s).abs());
                        errors[4] = errors[4]
                            .max((w.mount.energy(s) + w.dry[i] + w.numerical[i] - w.paid[i]).abs());
                    }
                    let [a, b] = w.state;
                    let [dv, dw] = [a, b].map(|s| s.v[0] - s.v[1]);
                    errors[0] = errors[0].max((a.gap() - b.gap()).abs());
                    errors[1] = errors[1].max((dv - dw).abs());
                    errors[2] = errors[2].max((w.dry[0] - w.dry[1]).abs());
                    if sign(a.gap()) != sign(b.gap()) {
                        different += 1;
                        if first == 0 {
                            first = t
                        }
                    }
                    if shifted == 0 && a.gap() != b.gap() {
                        shifted = t
                    }
                    if q == 4 && (k == 1. || k == 1.05) {
                        writeln!(traces,"{},{k},{t},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{dv:e},{dw:e},{:e},{:e}",charge.name(),
                            a.y[0],a.y[1],a.origin,a.gap(), b.y[0],b.y[1],b.origin,b.gap(),w.dry[0],w.dry[1]).unwrap()
                    }
                }
                let [a, b] = w.state;
                let date = |x: Option<usize>| x.map_or(-1, |t| t as i64);
                if k == 1. {
                    assert!(w.held() && above[0].is_some() && blank[0].is_some());
                    assert_eq!(errors[..3], [0.; 3]);
                    assert!(a.y[0].abs() < MARK);
                    assert_eq!(b.y[0], w.initial[1].y[0]);
                }
                writeln!(atlas,"{},{k},{q},{n},{},{},{},{},{},{},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{different},{first},{shifted},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{}",charge.name(),
                  date(above[0]),date(blank[0]),last[0],date(above[1]),date(blank[1]),last[1],
                  high[0],high[1],a.gap(),b.gap(),a.y[0],b.y[0],a.y[1],b.y[1],
                  errors[0],errors[1],errors[2],w.paid[0],w.dry[0],w.dry[1],w.numerical[0],w.numerical[1],errors[3],errors[4],u8::from(w.held())).unwrap();
            }
        }
    }
    save(dir, "twins", atlas);
    save(dir, "scale", traces);
}
