use super::num;
use aether_selvage::{
    experiment::{horizon, rig, CARRIAGE},
    solver::{compose, observe},
    source::{Source, Stroke},
};
use aether_shuttle::{
    bridge::{dark::coast, Bridge, Feed, Frame, Installation, Material, Place},
    shuttle::{self, FEE, STROKE, TURN},
    Pair,
};

fn angles(f: Frame) -> Pair {
    Pair(f.left.bearing.angle, f.right.bearing.angle)
}

pub fn spans() {
    println!("rig,light,load,half_trip,n,price,fee,cut,supply,taken,reflected,slide,rotational,kinetic,light_road,load_road,receipt_road,received,work_l,work_r,first_l,first_r,receipt_l,receipt_r,outcome,reserve,deficit,peak,gap");
    for (name, d) in [
        ("free", 0.25),
        ("free", 1.),
        ("free", 2.),
        ("whorl", 1.),
        ("damped", 1.),
        ("moving", 1.),
    ] {
        for s in [
            Stroke::Level,
            Stroke::Reversed,
            Stroke::Closed,
            Stroke::Clipped,
        ] {
            let base = name == "free" && d == 1.;
            if !base && matches!(s, Stroke::Clipped | Stroke::Closed) {
                continue;
            }
            let f = Feed::whorl(
                Source {
                    stroke: s,
                    ..Source::LEVEL
                },
                512,
            )
            .unwrap();
            let cut = horizon(s);
            for (kind, load, fee) in [
                ("ports", Installation::SEPARATE, 0.),
                ("joined", Installation::JOINED, 0.),
                ("joined", Installation::JOINED, 1. / 64.),
                ("joined", Installation::JOINED, 1. / 32.),
            ] {
                if !base && kind == "joined" && fee != 1. / 32. {
                    continue;
                }
                let m = rig(name).unwrap();
                let b = Bridge::new(
                    m,
                    d,
                    Installation {
                        report: fee,
                        ..load
                    },
                );
                for n in [64, 128, 256] {
                    if n != 128 && !(base && kind == "joined" && fee == 1. / 32.) {
                        continue;
                    }
                    let w = b.run(&f, n, cut, false, |_| {}).unwrap();
                    let p = w.end;
                    let (x, y) = (p.left.ledger, p.right.ledger);
                    let (l, h) = (p.left.shaft, p.right.shaft);
                    let reflected = (1. + m.drift) * x.reflected + (1. - m.drift) * y.reflected;
                    print!("{name},{},{kind},{d},{n},{},{fee},{cut},{:.10},{:.10},{reflected:.10},{:.10},{:.10},{:.10},",s.name(),
                    load.price,f.supply().sum(),p.taken(m),x.slide+y.slide,x.rotational+y.rotational,p.kinetic(m));
                    println!("{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{},{},{},{},{},{:.9e},{:.9e},{:.3e},{:.3e}",
                    p.plus.light+p.minus.light,p.plus.load,p.plus.report+p.minus.report,p.received().sum(),l.work,h.work,
                    num(l.first),num(h.first),num(l.receipt),num(h.receipt),w.outcome(0.00025).unwrap(),w.reserve,w.overshoot,w.peak,w.compatibility);
                }
            }
        }
    }
}

pub fn collapse() {
    println!(
        "rig,half_trip,n,point_l,point_r,work_l,work_r,angle_gap,work_gap,replay_gap,peak,gap"
    );
    let z = Source::calibration(512, 1., 0., TURN).unwrap();
    let f = Feed::oblique(TURN).unwrap();
    let (twin, score) = compose(CARRIAGE, TURN, 512).unwrap();
    let copy = Feed::replay(score);
    for (name, m) in [("free", Material::FREE), ("moving", CARRIAGE)] {
        let refp = observe(&z, m, 12., 1024, |_| {}).unwrap().end;
        for k in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] {
            let d = 2f64.powi(-k);
            let n = 1024usize.max(4 << k);
            let run = |m, s: &Feed| {
                Bridge::new(m, d, Installation::SEPARATE)
                    .run(s, n, 12., false, |_| {})
                    .unwrap()
            };
            let r = run(m, &f);
            let a = angles(r.end);
            let p = r.end.work();
            let o = refp.ledger.loads;
            let replay =
                (name == "moving").then(|| (a - angles(run(twin, &copy).end)).norm2().sqrt());
            println!(
                "{name},{d},{n},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{},{:.3e},{:.3e}",
                o.0,
                o.1,
                p.0,
                p.1,
                (a - refp.motion.angle).norm2().sqrt(),
                (p - o).norm2().sqrt(),
                num(replay),
                r.peak,
                r.compatibility
            );
        }
    }
}

pub fn dark() {
    println!("action,n,time,initial_a,initial_b,light_p,light_m,px,py,mx,my,left,right,work,slide,back,peak,gap");
    for n in [64, 256, 512] {
        for (label, r, s) in [
            ("keep", false, false),
            ("reverse", true, false),
            ("relight", false, true),
        ] {
            let mut points = vec![];
            let e = coast(n, r, s, |v| {
                if n == 256 && (4. * v.time).fract() == 0. {
                    points.push(v)
                }
            })
            .unwrap();
            let [p, m] = e.moment;
            for (t, v) in points
                .into_iter()
                .map(|v| (v.time, v))
                .chain([(-1., e.worst)])
            {
                println!("{label},{n},{t},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.3e},{:.3e}",
                e.initial.0,e.initial.1,e.carried.0,e.carried.1,p.0,p.1,m.0,m.1,v.left,v.right,v.work,v.slide,v.returned,e.peak,e.compatibility);
            }
        }
    }
}

#[derive(Default)]
struct Errors {
    pose: f64,
    rate: f64,
    work: f64,
    report: f64,
    ruler: f64,
    slide: f64,
    heat: f64,
    dump: f64,
    extra: f64,
}
impl Errors {
    fn compare(&mut self, x: Place, y: Place, a: f64, b: f64) {
        let (s, t) = (x.bearing, y.bearing);
        self.pose = self
            .pose
            .max((s.plane - t.plane).norm2().sqrt())
            .max((s.near - t.near).norm2().sqrt())
            .max((s.angle - t.angle).abs());
        self.rate = self.rate.max((s.rate - t.rate).abs());
        self.work = self
            .work
            .max((x.shaft.work - y.shaft.work).abs())
            .max((x.shaft.catch - y.shaft.catch).abs());
        self.report = self
            .report
            .max((x.shaft.sent - y.shaft.sent).abs())
            .max((x.shaft.heard - y.shaft.heard).abs());
        self.ruler = self.ruler.max((s.slide / a - t.slide / b).abs());
        self.slide = self.slide.max((s.slide - t.slide).abs());
        self.heat = self.heat.max((x.ledger.slide - y.ledger.slide).abs());
        self.dump = self
            .dump
            .max(((2. - a) * x.ledger.reflected - (2. - b) * y.ledger.reflected).abs());
        self.extra = self.extra.max(y.ledger.optical);
    }
}
pub fn copies() {
    println!("rig,control,drift,n,extra,count,shift,pose,rate,work,report,ruler,slide,heat,dump,brake,peak,gap");
    for id in ["fixed", "moving"] {
        for extra in [false, true] {
            for n in [64, 256, 512] {
                let base = Bridge::new(
                    rig(id).unwrap(),
                    1.,
                    Installation {
                        price: STROKE,
                        report: FEE,
                        ..Installation::SEPARATE
                    },
                );
                let (b, feed) = shuttle::release(base, n, extra).unwrap();
                let mut target = vec![];
                b.run(&feed, n, 16., false, |x| target.push(x)).unwrap();
                for (test, u) in [
                    ("plain", 0.),
                    ("matched", 0.),
                    ("matched", -0.25),
                    ("matched", 0.125),
                    ("start", 0.),
                    ("length", 0.),
                ] {
                    let (mut s, f) =
                        shuttle::release(base.retune(u, test != "plain").unwrap(), n, extra)
                            .unwrap();
                    if test == "start" {
                        s.origins = b.origins;
                    }
                    if test == "length" {
                        s.material.length = base.material.length;
                    }
                    let shift = 0.25 - u;
                    let offset = (shift * n as f64).round() as usize;
                    let mut count = 0;
                    let mut e = Errors::default();
                    let run = s
                        .run(&f, n, 15., true, |y| {
                            e.compare(target[count].left, y.left, 0.75, 1. - u);
                            e.compare(target[count + offset].right, y.right, 1.25, 1. + u);
                            count += 1;
                        })
                        .unwrap();
                    println!("{id},{test},{u},{n},{extra},{count},{shift},{:.7e},{:.7e},{:.7e},{:.7e},{:.7e},{:.7e},{:.7e},{:.7e},{:.7e},{:.3e},{:.3e}",
                    e.pose,e.rate,e.work,e.report,e.ruler,e.slide,e.heat,e.dump,e.extra,run.peak,run.compatibility);
                }
            }
        }
    }
}
