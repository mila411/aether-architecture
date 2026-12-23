use super::{flag, n};
use aether_knock::{
    bench::Watch,
    medium::{Law, Light, Line},
    record::Sample,
};
const SLOTS: usize = 128;

#[derive(Clone)]
struct Tail {
    got: Vec<Light>,
    energy: f64,
    area: usize,
    on_hit: Option<f64>,
    incident: Option<usize>,
    delta: f64,
    drift: f64,
    ends: f64,
    watch: Watch,
}

fn listen(mut line: Line, mut watch: Watch, start: usize, x: f64) -> Tail {
    let law = line.law();
    let cost = line.energy() + 0.5 * x * x;
    let mut r = Tail {
        got: vec![],
        energy: 0.,
        area: 0,
        on_hit: None,
        incident: None,
        delta: 0.,
        drift: 0.,
        ends: 0.,
        watch,
    };
    for t in start..SLOTS {
        let got = line.observe(
            if t == start {
                Light::new(x, 0.)
            } else {
                Light::DARK
            },
            false,
            |i, c| {
                if i != 12 {
                    return;
                }
                if c.rays != Light::DARK && r.incident.is_none() {
                    r.incident = Some(t);
                    r.on_hit = Some(law.energy(c.before));
                    r.delta = c.deposit();
                }
                watch.watch(law, t, c);
                r.area += usize::from(law.energy(c.after) > law.stiffness);
            },
        );
        r.got.push(got);
        r.energy += got.energy();
        r.drift = r.drift.max((line.energy() + r.energy - cost).abs());
    }
    r.ends = law.energy(line.motion()[11]);
    r.watch = watch;
    r
}

pub fn probe() {
    println!("a,exposure,reply,early,turned,at_send,mode,drained,phase,hit,at_hit,deposit,first_diff,near,first_code,old_end,new_end,old_span,new_span,old_light,new_light,old_final,new_final,error");
    for i in 1..=32 {
        for exposure in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
            let a = f64::from(i) * 0.25;
            let law = Law {
                exposure,
                ..Law::default()
            };
            let mut line = Line::new(24, law);
            let mut w = Watch::default();
            let mut offer = None;
            for slot in 0..64 {
                let x = if slot == 0 {
                    Light::new(a, a)
                } else {
                    Light::DARK
                };
                let got = line.observe(x, false, |j, c| {
                    if j == 12 {
                        w.watch(law, slot, c);
                    }
                });
                if (Sample { sent: x, got }).read(4096).unwrap().returned() {
                    offer = Some(slot + 1);
                    break;
                }
            }
            let early = law.energy(line.motion()[11]);
            for (mode, mut copy) in [
                ("full", line.clone()),
                ("drain", line.clone()),
                ("rest", Line::new(24, law)),
            ] {
                let drained = if mode == "drain" { copy.drain() } else { 0. };
                let old = if mode == "rest" { Watch::default() } else { w };
                let start = offer.unwrap_or(64);
                let before = listen(copy.clone(), old, start, 0.);
                for direction in [-1, 1] {
                    let x = if offer.is_some() {
                        f64::from(direction) * 0.125
                    } else {
                        0.
                    };
                    let after = listen(copy.clone(), old, start, x);
                    let mut diff = None;
                    let mut near = None;
                    let mut code = None;
                    for (j, (&p, &q)) in before.got.iter().zip(&after.got).enumerate() {
                        if p != q {
                            diff.get_or_insert(j + start);
                        }
                        if p.a != q.a {
                            near.get_or_insert(j + start);
                        }
                        let m = |got| {
                            Sample {
                                sent: Light::DARK,
                                got,
                            }
                            .read(4096)
                        };
                        if m(p) != m(q) {
                            code.get_or_insert(j + start);
                        }
                    }
                    println!("{a},{exposure},{},{},{},{early},{mode},{drained},{direction},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",n(offer.map(|t|t-1)),flag(w.born.is_some()),flag(w.turned.is_some()),n(after.incident),after.on_hit.unwrap_or(-1.),after.delta,n(diff),n(near),n(code),n(before.watch.lost),n(after.watch.lost),before.area,after.area,before.energy,after.energy,before.ends,after.ends,after.drift.max(before.drift));
                }
            }
        }
    }
}
