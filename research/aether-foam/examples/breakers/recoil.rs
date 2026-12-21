use super::*;
use aether_foam::bench::unpaid_drive;

#[derive(Clone, Copy)]
struct Drive {
    name: &'static str,
    amp: f64,
    on: bool,
    eta: f64,
}
fn drives(w: f64) -> [Drive; 5] {
    let paid = Drive {
        name: "paid",
        amp: 4.,
        on: true,
        eta: 1.,
    };
    let idle = Drive {
        name: "idle",
        on: false,
        ..paid
    };
    [
        paid,
        idle,
        Drive {
            name: "dump",
            eta: 0.,
            ..paid
        },
        Drive {
            name: "cold",
            amp: 0.,
            ..idle
        },
        Drive {
            name: "strong",
            amp: unpaid_drive(w),
            ..idle
        },
    ]
}

#[derive(Default)]
struct ResultRow {
    start: Event,
    initial: f64,
    darkness: usize,
    formed: i32,
    first: i32,
    site: i32,
    when: usize,
    peak: f64,
    quiet_bound: i32,
    old: Motion,
    seen: Event,
    earlier: usize,
    prior: bool,
}
fn run(n: usize, edge: Boundary, law: Material, d: Drive, query: f64) {
    let mut s = Water::new(n, law, edge);
    let origin = n / 2;
    let far = if edge == Boundary::Ring {
        0
    } else {
        origin + 16
    };
    let mut r = Record::new(n);
    let mut out = ResultRow {
        first: -1,
        site: -1,
        formed: -1,
        quiet_bound: -1,
        ..ResultRow::default()
    };
    for t in 0..=96 {
        s.material.restitution = if t == 0 { d.eta } else { law.restitution };
        if t == 8 {
            out.old = s.field[far];
            out.prior = r.ever[far];
            out.earlier = r.actions;
        }
        let f = r.step(
            &mut s,
            |i| {
                if i == origin && t == 0 {
                    (flash(d.amp), d.on)
                } else if i == far && t == 8 {
                    (flash(query), true)
                } else {
                    (Beam::OFF, true)
                }
            },
            |i, y| {
                if t == 0 && i == origin {
                    out.start = y
                }
                if t == 8 && i == far {
                    out.seen = y
                }
                if t > 0 {
                    if y.offer > out.peak {
                        out.peak = y.offer;
                        out.when = t
                    }
                    if y.paid() && out.first < 0 {
                        out.first = t as i32;
                        out.site = i as i32
                    }
                }
            },
        );
        if t == 0 {
            out.initial = s.energy()
        }
        if t > 0 && f.active > 0 && out.formed < 0 {
            out.formed = t as i32;
            out.darkness = f.gap
        }
        if out.quiet_bound < 0 && (query == 0. || t >= 8) && law.ceiling(s.energy()) < law.quantum {
            out.quiet_bound = t as i32
        }
    }
    let l = r.ledger;
    let balance = (l.input - s.energy() - l.spent()).abs();
    let y = out.seen;
    let later = r.actions - usize::from(out.start.paid());
    println!("{},{n},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
    if edge==Boundary::Ring{"ring"}else{"line"},law.spread,law.quantum,d.name,d.amp,d.eta,query,bit(out.start.paid()),out.start.recoil,out.initial,
    out.formed,out.darkness,out.first,out.site,later,r.actions,out.peak,out.when,out.quiet_bound,law.ceiling(s.energy()),
    bit(out.prior),out.earlier,out.old.right,out.old.left,bit(y.active),y.light.even,y.light.odd,y.offer,bit(y.paid()),y.recoil,y.reflected.energy(),
    s.energy(),l.input,l.reflected,l.emitted,l.work,l.dump,l.recoil,l.heat,l.escape,balance,r.error,bit(d.on),law.restitution);
}
fn header() {
    println!("world,n,spread,quantum,case,amp,eta,query,paid,recoil,after,formed,gap,first,site,later,count,peak,when,bound,ceiling,earlier,prior_jobs,right,left,active,even,odd,offer,reply,new_recoil,reflection,energy,input,reflected,emitted,work,dump,returned,heat,escaped,balance,error,connected,continued");
}
pub fn engines() {
    header();
    for n in [
        12, 16, 20, 24, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 44, 48, 56, 64,
    ] {
        for spread in [0., 0.0625, 0.125, 0.25] {
            for quantum in [0.125, 1. / 64.] {
                let law = Material {
                    spread,
                    quantum,
                    ..Material::engine()
                };
                for d in &drives(quantum)[..3] {
                    run(n, Boundary::Ring, law, *d, 0.);
                }
            }
        }
    }
}
pub fn gain() {
    header();
    let law = Material::engine();
    for k in 0..=256 {
        let eta = k as f64 / 256.;
        run(
            32,
            Boundary::Ring,
            law,
            Drive {
                eta,
                ..drives(law.quantum)[0]
            },
            0.,
        );
    }
}
pub fn inquiry() {
    header();
    let law = Material::engine();
    for d in drives(law.quantum) {
        for i in -80..=80 {
            let query = i as f64 / 16.;
            run(32, Boundary::Ring, law, d, query);
            run(N, Boundary::Open, law, d, query);
        }
    }
}
