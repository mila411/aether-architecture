use super::{label, mark};
use aether_whorl::{
    contact::Mount,
    enclose::{certify, SCALE},
    light::{Beam, Past},
    trial::{Frame, Trial},
    Pair,
};
use std::f64::consts::PI;

fn cases() -> [(&'static str, Trial); 18] {
    let a = Trial::FORWARD;
    let b = Trial::REVERSE;
    let locked = Mount::LOCKED;
    let brake = Mount::new(0.07, 0.2).unwrap();
    [
        ("plus", a),
        ("minus", b),
        ("brief-plus", Trial { length: 0.3, ..a }),
        ("brief-minus", Trial { length: 0.3, ..b }),
        (
            "coast",
            Trial {
                delay: PI / 10.,
                length: 0.3,
                ..a
            },
        ),
        (
            "half",
            Trial {
                delay: PI / 5.,
                length: 0.3,
                ..a
            },
        ),
        ("pin-plus", Trial { mount: locked, ..a }),
        ("pin-minus", Trial { mount: locked, ..b }),
        ("meter-plus", Trial { mount: brake, ..a }),
        ("meter-minus", Trial { mount: brake, ..b }),
        (
            "empty",
            Trial {
                past: Past::Empty,
                ..a
            },
        ),
        (
            "linear",
            Trial {
                past: Past::Linear,
                ..a
            },
        ),
        (
            "curl",
            Trial {
                past: Past::Curl,
                ..a
            },
        ),
        (
            "reverse-curl",
            Trial {
                past: Past::ReverseCurl,
                ..a
            },
        ),
        (
            "copy",
            Trial {
                beam: Beam::Copy,
                ..b
            },
        ),
        (
            "follow-plus",
            Trial {
                beam: Beam::FollowPositive,
                ..a
            },
        ),
        (
            "follow-minus",
            Trial {
                beam: Beam::FollowNegative,
                ..b
            },
        ),
        (
            "axial",
            Trial {
                beam: Beam::Fixed(0.),
                ..a
            },
        ),
    ]
}

pub fn runs() {
    println!("trial,n,entry_B,entry_C,entry_angle,entry_spin,entry_qB,entry_qC,B,C,first_B,first_C,order,angle,spin,qB,qC,input,kinetic,out_B,out_C,sum,difference,witness,support,energy_error,angular_error");
    for (name, t) in cases() {
        for n in [512, 1024, 2048] {
            let r = t.run(n).unwrap();
            let x = r.before.ledger().work;
            let m = r.before.motion();
            let y = r.end.motion();
            let w = r.end.ledger();
            let h = r.passage;
            println!("{name},{n},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e},{:.6e}",
                x.0,x.1,m.angle,m.spin,m.q.0,m.q.1,w.work.0,w.work.1,mark(h.0),mark(h.1),h.label(),
                y.angle,y.spin,y.q.0,y.q.1,w.incident,r.end.kinetic(),w.separate.0,w.separate.1,
                w.mixed.0,w.mixed.1,w.witness,w.support,r.peak_energy_error,r.peak_angular_error);
        }
    }
}

pub fn trace() {
    println!(
        "past,part,age,fx,fy,angle,spin,qB,qC,B,C,input,kinetic,sum,difference,torque,overlap"
    );
    for t in [Trial::FORWARD, Trial::REVERSE] {
        t.observe(1280,|s|{
            if s.panel%[64,10][s.part]!=0{return}
            let m=s.rotor.motion();let w=s.rotor.ledger();let v=s.incident;
            let overlap=w.incoming.area(m.q.rotate(m.angle));
            println!("{},{},{:.9},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                label(t.past),s.part,s.age,v.0,v.1,m.angle,m.spin,m.q.0,m.q.1,w.work.0,w.work.1,w.incident,
                s.rotor.kinetic(),w.mixed.0,w.mixed.1,s.rotor.contact(v).torque,overlap);
        }).unwrap();
    }
}

fn pairs() -> [(&'static str, Trial, Trial); 4] {
    let a = Trial::FORWARD;
    let b = Trial {
        beam: Beam::Copy,
        ..Trial::REVERSE
    };
    let other = Mount::new(0.08, 0.).unwrap();
    let loaded = Mount::new(0.07, 0.125).unwrap();
    [
        ("copy", a, b),
        (
            "inertia",
            Trial { mount: other, ..a },
            Trial { mount: other, ..b },
        ),
        (
            "tap",
            Trial { mount: loaded, ..a },
            Trial { mount: loaded, ..b },
        ),
        (
            "follow",
            Trial {
                beam: Beam::FollowPositive,
                ..a
            },
            Trial {
                beam: Beam::FollowNegative,
                ..b
            },
        ),
    ]
}
pub fn bodies() {
    println!("pair,side,t,fx,fy,angle,spin,zB,zC,gB,gC,B,C,sum,difference");
    for (name, a, b) in pairs() {
        for t in [a, b] {
            t.observe(1024,|s|{
                if s.part!=1 || s.panel%16!=0{return}
                let m=s.rotor.motion();let w=s.rotor.ledger();
                let c=s.rotor.contact(s.incident);
                let Pair(x,y)=s.incident;
                println!("{name},{},{:.9},{x:.12},{y:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                    label(t.past),s.age-8.,m.angle,m.spin,c.radial.0,c.radial.1,c.exit.0,c.exit.1,
                    w.work.0,w.work.1,w.mixed.0,w.mixed.1);
            }).unwrap();
        }
    }
}

fn norm(p: Pair) -> f64 {
    p.norm2().sqrt()
}
pub fn compare() {
    println!("pair,n,prior_z,local_z,local_work,lab_f,lab_power,return_signed,all_radial_power,all_return_power,all_mixed_power,spin_error");
    for (name, a, b) in pairs() {
        for n in [128, 256, 512, 1024, 2048] {
            let mut left = Vec::<Frame>::new();
            a.observe(n, |f| left.push(f)).unwrap();
            let mut it = left.into_iter();
            let mut max = [0f64; 10];
            b.observe(n, |q| {
                let p = it.next().unwrap();
                assert_eq!((p.part, p.age), (q.part, q.age));
                let c = p.rotor.contact(p.incident);
                let d = q.rotor.contact(q.incident);
                let mut record = |i: usize, x: f64| max[i] = max[i].max(x);
                let dz = norm(c.radial - d.radial);
                record(p.part, dz);
                if p.part == 1 {
                    record(2, norm(p.rotor.ledger().work - q.rotor.ledger().work));
                    record(3, norm(p.incident - q.incident));
                    record(4, (p.incident.norm2() - q.incident.norm2()).abs());
                    record(5, norm(c.exit - d.exit));
                }
                record(6, norm(c.radial.squared() - d.radial.squared()));
                record(7, norm(c.exit.squared() - d.exit.squared()));
                record(8, norm(c.exit.mix().squared() - d.exit.mix().squared()));
                for (s, m) in [(c, p.rotor.motion()), (d, q.rotor.motion())] {
                    if let Some(w) = s.infer_spin(m.q, 1e-5).unwrap() {
                        record(9, (w - m.spin).abs())
                    }
                }
            })
            .unwrap();
            assert!(it.next().is_none());
            print!("{name},{n}");
            for x in max {
                print!(",{x:.12e}")
            }
            println!()
        }
    }
}

pub fn map(n: usize) {
    println!("i,j,inertia,gap,spin,angle,short_B,short_C,short_order,long_B,long_C,long_order");
    for i in 0..=16 {
        let inertia = (48 + i) as f64 / 800.;
        for j in 0..=32 {
            let delay = PI * j as f64 / 160.;
            let t = Trial {
                mount: Mount::new(inertia, 0.).unwrap(),
                delay,
                ..Trial::FORWARD
            };
            let s = Trial { length: 0.3, ..t }.run(n).unwrap();
            let r = t.run(n).unwrap();
            let m = r.before.motion();
            let a = s.end.ledger().work;
            let b = r.end.ledger().work;
            println!(
                "{i},{j},{inertia:.6},{delay:.12},{:.10},{:.10},{:.10},{:.10},{},{:.10},{:.10},{}",
                m.spin,
                m.angle,
                a.0,
                a.1,
                s.passage.label(),
                b.0,
                b.1,
                r.passage.label()
            );
        }
    }
}

pub fn bounds() {
    let c = certify().unwrap();
    let w = c.weak().unwrap();
    println!("group,quantity,low,high,scale");
    let groups = [
        ("stroke", c.prior),
        (
            "short",
            [c.short[0][0], c.short[0][1], c.short[1][0], c.short[1][1]],
        ),
        (
            "long",
            [c.long[0][0], c.long[0][1], c.long[1][0], c.long[1][1]],
        ),
        (
            "weak",
            [
                w.offset_error,
                w.in_light_ceiling,
                w.selected_floor,
                w.other_ceiling,
            ],
        ),
    ];
    for (group, values) in groups {
        let keys = match group {
            "stroke" => ["B", "C", "sum", "difference"],
            "weak" => [
                "error_bound",
                "in_light_ceiling",
                "selected_floor",
                "other_ceiling",
            ],
            _ => ["plus_B", "plus_C", "minus_B", "minus_C"],
        };
        for (u, v) in keys.into_iter().zip(values) {
            println!("{group},{u},{},{},{SCALE}", v.lo, v.hi)
        }
    }
    for (key, b) in ["plus", "minus"].into_iter().zip(c.static_race) {
        println!("constant,{key},{},{},{SCALE}", b.lo, b.hi)
    }
}
