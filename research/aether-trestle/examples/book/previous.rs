//! Compare the anchored apparatus with three mobile feet. The direct
//! line stays attached on both sides of this comparison.
use super::{save, MESHES};
use aether_felt::{bench::standard, Span};
use aether_trestle::{
    bench::{sign, Trial, MARK},
    bound::compare,
    materials::felt,
};
use std::{fmt::Write, path::Path};

const FEET: &[f64] = &[
    0.03125, 0.125, 0.5, 1., 2., 4., 8., 16., 32., 64., 128., 1024., 65536.,
];
pub fn run(dir: &Path, sample: bool, v: f64) {
    let mut rows=String::from("name,case,q,feet,shared,B,C,C_top,C_bottom,first,blank,B_band,C_band,B_lo,B_hi,C_lo,C_hi,energy_error,impulse_error\n");
    let mut forks=String::from("q,feet,shared,first_diff,sign_conflicts,earliest,peak_gap,B0,B1,C0,C1,settled_bands,opposite_fates\n");
    for &q in MESHES {
        if sample && q != 4 {
            continue;
        }
        for name in ["pair", "fork"] {
            let cases = if name == "pair" {
                &["main", "tail", "both"][..]
            } else {
                &["main", "both"][..]
            };
            for &case in cases {
                let old = standard(name, case, q, v).unwrap().run().unwrap();
                assert_ne!(old.fixed, 0);
                let [b, c] = [1, 2].map(|i| old.end[i].x[0]);
                let m = old.marks[2];
                writeln!(rows,"{name},{case},{q},fixed,0,{b:e},{c:e},{:e},{:e},{},{},{},{},{b:e},{b:e},{c:e},{c:e},{:e},{:e}",m.high,m.low,m.start,m.leave,sign(b),sign(c),old.residual,old.drift).unwrap();
            }
            for &m in FEET {
                if q > 16 && ![0.5, 1., 16., 32., 64.].contains(&m) {
                    continue;
                }
                for shared in [false, true] {
                    let mut d = felt(name, [m; 3], Span::new(64, 4.)).unwrap();
                    d.shared = shared;
                    let mut base = Vec::new();
                    let mut mismatch = 0;
                    let mut first = 0;
                    let mut onset = 0;
                    let mut gap = 0_f64;
                    let mut end = Vec::new();
                    let mut decided = true;
                    for &case in cases {
                        let old = standard(name, case, q, v).unwrap();
                        let mut t = Trial::closed(d, q, old.speed);
                        t.release = 0;
                        t.launch.packet = old.packet;
                        let (w, r) = t
                            .record(|i, w, _| {
                                if name == "fork" {
                                    let c = w.sites()[2].y[0];
                                    if case == "main" {
                                        base.push(c)
                                    } else {
                                        let x = base[i - 1];
                                        gap = gap.max((x - c).abs());
                                        if x != c && onset == 0 {
                                            onset = i
                                        }
                                        if sign(x) != sign(c) {
                                            mismatch += 1;
                                            if first == 0 {
                                                first = i
                                            }
                                        }
                                    }
                                }
                            })
                            .unwrap();
                        let u = compare(&w).unwrap();
                        let [b, c] = [1, 2].map(|i| r.end[i].y[0]);
                        let [x, y] = [1, 2].map(|i| u.band(i, MARK).unwrap_or(9));
                        if x == 9 || y == 9 {
                            decided = false
                        }
                        end.push((b, c));
                        let [lo, hi] = u.interval(1);
                        let [l, h] = u.interval(2);
                        let a = r.read[2];
                        let [e, p] = r.balance();
                        writeln!(rows,"{name},{case},{q},{m},{},{b:e},{c:e},{:e},{:e},{},{},{x},{y},{lo:e},{hi:e},{l:e},{h:e},{e:e},{p:e}",u8::from(shared),a.high,a.low,a.first,a.blank).unwrap();
                    }
                    if name == "fork" {
                        let [(b, c), (x, y)] = [end[0], end[1]];
                        let distinct = decided
                            && sign(b) != sign(x)
                            && sign(c) == 1
                            && sign(y) == 1
                            && mismatch == 0;
                        writeln!(forks,"{q},{m},{},{onset},{mismatch},{first},{gap:e},{b:e},{x:e},{c:e},{y:e},{},{}",u8::from(shared),u8::from(decided),u8::from(distinct)).unwrap()
                    }
                }
            }
        }
    }
    save(dir, "previous", rows);
    save(dir, "fork", forks);
}
