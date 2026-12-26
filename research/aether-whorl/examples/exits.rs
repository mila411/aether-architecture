use super::{event, label, mark};
use aether_crease::guide::Slide;
use aether_whorl::{
    contact::Mount,
    light::Past,
    release::{Query, Silence, WIDTH},
    trial::Trial,
    Pair,
};
use std::f64::consts::FRAC_PI_4;

pub fn release() {
    println!("past,query,exponent,amplitude,query_energy,qB,qC,spin,B,C,sum,difference,kinetic,decay,limit_sum,limit_difference,port,dark_wait,scaled_wait,without_prior_sum,without_prior_difference");
    for p in [Past::Positive, Past::Negative] {
        for (profile, query, width) in [
            ("level", Query::Level, WIDTH),
            ("reversed", Query::Reversed, WIDTH),
            ("orbit", Query::Level, 4. * WIDTH),
        ] {
            let orbit = profile == "orbit";
            for k in [1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16] {
                if orbit && !(2..=7).contains(&k) {
                    continue;
                }
                let e = 2f64.powi(-k);
                let r = query
                    .through(p, Pair(e, 0.), width, Mount::FREE, 2048)
                    .unwrap();
                let m = r.end.motion();
                let a = r.end.ledger();
                let d = Silence::after(r.end).unwrap();
                let (port, t) = d.sole().unwrap().unwrap();
                let f = d.limit();
                let bare = f - r.prepared.ledger().mixed;
                let scaled = t * e.powi(if orbit { 6 } else { 2 });
                println!("{},{profile},{k},{e:.16},{:.12e},{:.12e},{:.12e},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12e},{:.12},{:.12},{port},{t:.12e},{scaled:.12},{:.12},{:.12}",
                         label(p),2.*e*e*width,m.q.0,m.q.1,m.spin,a.work.0,a.work.1,d.initial.0,d.initial.1,r.end.kinetic(),d.decay,f.0,f.1,bare.0,bare.1);
            }
        }
    }
}

pub fn loads() {
    println!("query,experiment,exponent,amplitude,lever,ratio,pre_q,pre_spin,pre_payment,kinetic,decay,limit_sum,limit_difference,lever_total,port,dark_wait");
    for q in [Query::Level, Query::Reversed] {
        for k in [3, 6, 10, 14] {
            let e = 2f64.powi(-k);
            let mut controls = vec![("free", 0.), ("rotate", 0.), ("fixed", 0.01)];
            controls.extend(
                [
                    0.04, 0.08, 0.09, 0.10, 0.12, 0.16, 0.18, 0.19, 0.20, 0.25, 0.5, 1.,
                ]
                .map(|b| ("scaled", b * e)),
            );
            for (name, lever) in controls {
                let u = if name == "rotate" {
                    Pair::axis(FRAC_PI_4)
                } else {
                    Pair(1., 0.)
                };
                let r = q
                    .through(
                        Past::Positive,
                        u * e,
                        WIDTH,
                        Mount::new(0.07, lever).unwrap(),
                        1024,
                    )
                    .unwrap();
                let d = Silence::after(r.end).unwrap();
                let f = d.limit();
                let m = r.prepared.motion();
                let fee = r.end.ledger().witness + r.end.tail().unwrap().witness;
                let time = d.sole().unwrap().map(|x| x.1);
                println!("{},{name},{k},{e:.14},{lever:.14},{:.8},{:.12e},{:.12},{:.12},{:.12},{:.12e},{:.12},{:.12},{fee:.12},{},{}",
                    q.label(),lever/e,m.q.norm2().sqrt(),m.spin,r.prepared.ledger().witness,r.end.kinetic(),d.decay,f.0,f.1,event(f),mark(time));
            }
        }
    }
}

pub fn road() {
    // In the shared guide both identical transverse entrances pay.
    // For piecewise constant |f| and no spring K is constant, even
    // across a change of sign. The reflected velocity is -K f.
    let e = 0.125;
    let power = 2. * e * e;
    println!("query,road,k,drag,speed,growth,heat,received,width,qB,qC,kinetic,limit_sum,limit_difference,port,dark_wait");
    for q in [Query::Level, Query::Reversed] {
        for j in 5..=32 {
            let target = j as f64 / 32.;
            let v = (1. - target) / (1. + target);
            let drag = if v > 0. {
                Some(2. * target * power / v)
            } else {
                None
            };
            let ray = drag.map_or(aether_crease::guide::Ray::PINNED, |b| {
                Slide::new(b, 0.).unwrap().response(power, 0.).unwrap()
            });
            let k = ray.k;
            for (line, amp, width, heat, growth) in [
                (
                    "wall",
                    ray.reflect(e),
                    WIDTH / k,
                    ray.work_rate(power) * WIDTH / (1. - ray.speed),
                    WIDTH * ray.growth,
                ),
                (
                    "matched",
                    -k.sqrt() * e,
                    WIDTH,
                    (1. - k) * power * WIDTH,
                    0.,
                ),
            ] {
                let r = q
                    .through(Past::Positive, Pair(amp, 0.), width, Mount::FREE, 2048)
                    .unwrap();
                let d = Silence::after(r.end).unwrap();
                let f = d.limit();
                let a = 2. * amp * amp * width;
                assert!((a + heat - WIDTH * power).abs() < 1e-14);
                let time = d.sole().unwrap().map(|x| x.1);
                let m = r.end.motion();
                println!("{},{line},{k:.8},{},{:.10},{growth:.12},{heat:.12},{a:.12},{width:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{}",
                  q.label(),if line=="wall"{mark(drag)}else{"NA".into()},if line=="wall"{v}else{0.},
                  m.q.0,m.q.1,r.end.kinetic(),f.0,f.1,event(f),mark(time));
            }
        }
    }
}

/// Finite-time leakage predicted if the *numerical* residual were
/// real. Lifetime stored energy in the exact no-input control is 7/8.
pub fn residue() {
    println!(
        "n,q_norm,angle_error,spin_error,kinetic,loss_at_1e8,peak_energy_error,peak_angular_error"
    );
    for n in [64, 128, 256, 512, 1024, 2048] {
        let r = Trial::FORWARD.run(n).unwrap();
        let b = r.prepared;
        let m = b.motion();
        let loss = b.kinetic() * (-(-2e8 * m.q.norm2() / b.mount().inertia()).exp_m1());
        println!(
            "{n},{:.10e},{:.10e},{:.10e},{:.10e},{loss:.10e},{:.10e},{:.10e}",
            m.q.norm2().sqrt(),
            m.angle.abs(),
            (m.spin - 5.).abs(),
            b.kinetic(),
            r.peak_energy_error,
            r.peak_angular_error
        )
    }
}

pub fn errors() {
    use aether_whorl::late::OldLight;
    println!("at,radians,incident,angle,spin,qB,qC,B,C,limit_sum,limit_difference,port,dark_wait");
    for at in 1..8 {
        for radians in [0.01, -0.01, 0.001, -0.001, 0.0001, -0.0001] {
            let o = OldLight::Tilt { at, radians };
            let r = o.alone(1024).unwrap();
            let w = r.end.ledger();
            let m = r.end.motion();
            let d = Silence::after(r.end).unwrap();
            let f = d.limit();
            println!("{at},{radians},{:.12},{:.12},{:.12},{:.12},{:.12},{:.10},{:.10},{:.10},{:.10},{},{}",w.incident,m.angle,m.spin,m.q.0,m.q.1,w.work.0,w.work.1,f.0,f.1,event(f),mark(d.sole().unwrap().map(|x|x.1)));
        }
    }
}

pub fn receipts() {
    use aether_whorl::late::{match_age, OldLight};
    println!("past,n,query,amplitude,site,alone_age,with_query_age,alone_input,with_query_input");
    for (label, o, query, lo, hi) in [
        (
            "truncated",
            OldLight::Shortened,
            Query::Reversed,
            1. / 256.,
            1. / 64.,
        ),
        (
            "tilt",
            OldLight::Tilt {
                at: 7,
                radians: 0.001,
            },
            Query::Level,
            1. / 4096.,
            1. / 2048.,
        ),
    ] {
        for n in [512, 1024, 2048] {
            let (e, x, y) = match_age(o, query, lo, hi, n).unwrap();
            let a = o.alone(n).unwrap().end.ledger().incident;
            let b = query
                .illuminate(Past::Positive, e, Mount::FREE, n)
                .unwrap()
                .end
                .ledger()
                .incident;
            println!(
                "{label},{n},{},{e:.15},{},{:.10},{:.10},{a:.12},{b:.12}",
                query.label(),
                x.site,
                x.age,
                y.age
            );
        }
    }
}
