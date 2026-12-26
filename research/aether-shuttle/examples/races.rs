use super::num;
use aether_shuttle::{
    shuttle::{self, race, CUT, FEE, STROKE},
    Pair,
};
const SPEEDS: [f64; 7] = [-0.25, -0.125, 0., 0.125, 0.15625, 0.25, 0.375];
pub fn races() {
    println!("speed,n,price,fee,plus,minus,fire_l,fire_r,work_l,work_r,first_l,first_r,lag,receipt_l,receipt_r,extra_l,extra_r,evidence_l,evidence_r,y_l,y_r,heard_l,heard_r,final_l,final_r,word_l,word_r,outcome,reserve,deficit,peak,gap");
    for n in [128, 256, 512, 1024] {
        for u in SPEEDS {
            for fee in [
                0.,
                1. / 128.,
                FEE,
                0.02,
                1. / 48.,
                3. / 128.,
                7. / 256.,
                0.028,
                0.029,
                0.0295,
                1. / 32.,
            ] {
                if n != 256 && u != 0.25 && fee != FEE {
                    continue;
                }
                let v = race(u, STROKE, fee, 3, n).unwrap();
                let r = v.run;
                let Pair(p, q) = r.rig.span.times().unwrap();
                let starts = r.rig.origins;
                let x = r.end.left.shaft;
                let y = r.end.right.shaft;
                let [l, h] = &v.local;
                let [a, b] = v.returns;
                print!(
                    "{u},{n},{STROKE},{fee},{p},{q},{:.10},{:.10},{:.10},{:.10},",
                    starts.0, starts.1, x.work, y.work
                );
                print!(
                    "{},{},{},{},{},{:.10},{:.10},{},{},",
                    num(x.first),
                    num(y.first),
                    num(x.first.zip(y.first).map(|(s, t)| t - s)),
                    num(x.receipt),
                    num(y.receipt),
                    x.catch,
                    y.catch,
                    num(b.arrival),
                    num(a.arrival)
                );
                println!(
                    "{},{},{},{},{},{},{},{},{},{:.8e},{:.8e},{:.3e},{:.3e}",
                    num(l.own),
                    num(h.own),
                    num(l.notice),
                    num(h.notice),
                    num(l.evidence),
                    num(h.evidence),
                    l.tokens,
                    h.tokens,
                    r.outcome(0.00025).unwrap(),
                    r.reserve,
                    r.overshoot,
                    r.peak,
                    r.compatibility
                );
            }
        }
    }
}

pub fn races_native(native: bool) {
    println!("speed,fee,side,pitch,mode,word,wire,decision");
    for u in [-0.25, 0., 0.25] {
        for fee in [0., FEE, 3. / 128., 1. / 32.] {
            if u != 0.25 && fee != FEE {
                continue;
            }
            for pitch in [3, 4] {
                let w = race(u, STROKE, fee, pitch, 256).unwrap();
                for (side, rec) in ["left", "right"].into_iter().zip(&w.local) {
                    for m in ["raw", "return"] {
                        let wire = rec.wire(m == "return");
                        let answer = super::native::standby(
                            &wire,
                            native,
                            &[
                                "stream",
                                m,
                                side,
                                &u.to_string(),
                                &pitch.to_string(),
                                &fee.to_string(),
                            ],
                        );
                        println!(
                            "{u},{fee},{side},{pitch},{m},{},{wire},{answer}",
                            rec.tokens
                        );
                    }
                }
            }
        }
    }
}

/// Independent reconstruction from total input to each shaft. Matched
/// mechanical and optical loads leave that input invariant as fees vary.
struct Profile {
    n: usize,
    points: Vec<Pair>,
}
impl Profile {
    fn at(&self, t: f64) -> Pair {
        let q = t * self.n as f64;
        let j = q as usize;
        assert!(j + 1 < self.points.len());
        self.points[j] + (self.points[j + 1] - self.points[j]) * q.fract()
    }
    fn signed(&self, fee: f64) -> [f64; 4] {
        let d = fee + STROKE;
        let first = |value: fn(Pair) -> f64| {
            let j = self.points.partition_point(|v| value(*v) < d);
            let a = value(self.points[j - 1]);
            let b = value(self.points[j]);
            (j as f64 - 1. + (d - a) / (b - a)) / self.n as f64
        };
        let x = first(|p| p.0);
        let y = first(|p| p.1);
        let l = STROKE * (self.at(y + 0.75).0 / d - 1.);
        let h = STROKE * (self.at(x + 1.25).1 / d - 1.);
        [y - x, l - shuttle::CATCH, l, h - shuttle::CATCH]
    }
}

pub fn boundaries() {
    println!("n,boundary,low,high,before,after,tail");
    for n in [128, 256, 512, 1024] {
        let rig = shuttle::rig(0.25, STROKE, 0.).unwrap();
        let (b, f) = shuttle::release(rig, n, false).unwrap();
        let mut p = Profile { n, points: vec![] };
        let r = b
            .run(&f, n, 24., false, |a| p.points.push(a.work()))
            .unwrap();
        let tail = r.reserve;
        for (i, label, mut a, mut c) in [
            (1, "right_evidence", 0.02, 0.022),
            (0, "simultaneous", 0.027, 0.028),
            (2, "left_catch", 0.029, 0.0295),
        ] {
            assert!(p.signed(a)[i] > 0. && p.signed(c)[i] < 0.);
            for _ in 0..20 {
                let mid = (a + c) / 2.;
                if p.signed(mid)[i] > 0. {
                    a = mid
                } else {
                    c = mid
                }
            }
            println!(
                "{n},{label},{a:.13},{c:.13},{:.7e},{:.7e},{tail:.8e}",
                p.signed(a)[i],
                p.signed(c)[i]
            );
        }
        let fee = r.end.work().0 - STROKE;
        println!(
            "{n},left_exhaustion,{fee:.13},{:.13},NA,NA,{tail:.8e}",
            fee + tail
        );
        let shift = 0.25 - p.signed(FEE)[0];
        let lo = (shift * n as f64).floor() / n as f64;
        let hi = lo + 1. / n as f64;
        let lag = |v: f64| {
            let e = race(v, STROKE, FEE, 3, n).unwrap().run.end;
            e.right.shaft.first.unwrap() - e.left.shaft.first.unwrap()
        };
        assert!(lag(lo) < 0. && lag(hi) > 0.);
        println!(
            "{n},zero_lag_speed,{lo:.13},{hi:.13},{:.10},{:.10},NA",
            lag(lo),
            lag(hi)
        );
    }
}

pub fn film() {
    println!("speed,time,alpha,beta,travel_l,travel_r,work_l,work_r,report_l,report_r,extra_l,extra_r,on_road,kinetic,q_l,q_r,planes_l,planes_r");
    for u in [-0.25, 0., 0.25] {
        let b = shuttle::rig(u, STROKE, FEE).unwrap();
        let (b, f) = shuttle::release(b, 256, false).unwrap();
        let mut dials = vec![];
        aether_shuttle::clock::Clock {
            span: b.span,
            through: aether_shuttle::combined::GAIN,
            ..Default::default()
        }
        .run(256, CUT, |_, l, r| {
            dials.push(Pair(l.dials.here, r.dials.here))
        })
        .unwrap();
        b.run(&f,256,12.,false,|a|{
            if (a.time*16.).fract()!=0.{return}
            let (l,h)=(a.left.bearing,a.right.bearing);
            let (x,y)=(a.left.shaft,a.right.shaft);
            let d=dials[(a.time*256.) as usize];
            println!("{u},{},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",
            a.time,l.angle,h.angle,l.slide,h.slide,x.work,y.work,x.heard,y.heard,x.catch,y.catch,
            a.plus.total()+a.minus.total(),a.kinetic(b.material),d.0,d.1,l.plane.norm2().sqrt(),h.plane.norm2().sqrt());
        }).unwrap();
    }
}
