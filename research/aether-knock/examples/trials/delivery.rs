use super::{flag, n};
use aether_knock::{
    aperture::{Reception, Sign},
    bench::Watch,
    letter::{send, Plan},
    medium::{Law, Light, Line},
};

fn header() {
    println!("case,n,sign,gain_b,exposure,chi,k,h,sub,prior,cost,last,origin,sites,paid,deposit,leak,born,turned,lost,radiate,decision,read,match,delivered,out,bound,flying,error");
}
fn observe(case: &str, line: Line, sign: Sign, plan: Plan, g: f64) {
    let length = line.bonds();
    let law = line.law();
    let d = send(line, sign, plan, g, 160);
    let w = d.watch;
    let got = match d.reception {
        Reception::Wait => "?",
        Reception::Conflict => "!",
        Reception::Read(s) => s.word(),
    };
    println!("{case},{length},{},{g},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{got},{},{},{},{},{},{}",sign.word(),law.exposure,law.overlap,law.stiffness,law.flight,law.subdivisions,d.early,d.cost,n(d.last),n(d.origin),d.sources,n(w.paid),w.first_deposit,d.flying_at_payment,n(w.born),n(w.turned),n(w.lost),n(w.radiated),n(d.decision),flag(got==sign.word()),flag(d.delivered(sign)),d.light_out,d.bound,d.flying,d.error);
}
pub fn letters() {
    header();
    for bonds in 8..=39 {
        for sign in [Sign::Plus, Sign::Minus] {
            for (name, p) in [
                ("blind", Plan::Blind),
                ("together", Plan::Together),
                ("late", Plan::Late),
            ] {
                observe(name, Line::new(bonds, Law::default()), sign, p, 1.);
            }
        }
    }
}
pub fn faults() {
    header();
    let l = Law::default();
    for bonds in [8, 15, 24, 39] {
        for sign in [Sign::Plus, Sign::Minus] {
            for g in [-1., 0., 0.5, 0.99, 1., 1.01, 1.5] {
                observe("split", Line::new(bonds, l), sign, Plan::Blind, g);
            }
            for k in [0.25, 0.5, 1., 2., 4., 8.] {
                observe(
                    "spring",
                    Line::new(bonds, Law { stiffness: k, ..l }),
                    sign,
                    Plan::Blind,
                    1.,
                );
            }
            for h in [0.25, 0.5, 1., 1.5, 2., 3., 4.] {
                observe(
                    "flight",
                    Line::new(bonds, Law { flight: h, ..l }),
                    sign,
                    Plan::Blind,
                    1.,
                );
            }
            for eta in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
                observe(
                    "angle",
                    Line::new(bonds, Law { exposure: eta, ..l }),
                    sign,
                    Plan::Blind,
                    1.,
                );
            }
            for chi in [0., 0.125, 0.24, 0.25, 0.26, 0.5, 1.] {
                observe(
                    "overlap",
                    Line::new(bonds, Law { overlap: chi, ..l }),
                    sign,
                    Plan::Blind,
                    1.,
                );
            }
        }
    }
}
pub fn prior() {
    header();
    for k in [1.5, 2., 4.] {
        for steps in [12, 24, 56, 96] {
            let mut line = Line::new(24, Law::default());
            for t in 0..steps {
                line.step(if t == 0 {
                    Light::new(k, k)
                } else {
                    Light::DARK
                });
            }
            for sign in [Sign::Plus, Sign::Minus] {
                observe(
                    &format!("old-{k}-{steps}"),
                    line.clone(),
                    sign,
                    Plan::Blind,
                    1.,
                );
                let mut collected = line.clone();
                collected.drain();
                observe(
                    &format!("drain-{k}-{steps}"),
                    collected,
                    sign,
                    Plan::Blind,
                    1.,
                );
            }
        }
    }
}

pub fn relay() {
    println!("a,exposure,n0,n1,n2,stage,input,output,first,sites,peak,born,turned,lost,orientation,unlit,bound,flying,drift");
    for i in 0..=32 {
        for exposure in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
            let a = f64::from(i) * 0.25;
            for sizes in [[24, 24, 24], [24, 25, 24], [25, 24, 24]] {
                let law = Law {
                    exposure,
                    ..Law::default()
                };
                let mut lines = sizes.map(|s| Line::new(s, law));
                let mut sites = [None; 3];
                let mut paid = [0.; 3];
                let mut out = [0.; 3];
                let mut first = [Watch::default(); 3];
                let mut count = [0; 3];
                let mut appeared = [[false; 26]; 3];
                let mut error = [0_f64; 3];
                let mut hand = [Light::DARK; 3];
                for t in 0..160 {
                    hand[0] = if t == 0 {
                        Light::new(a, a)
                    } else {
                        Light::DARK
                    };
                    for j in (0..3).rev() {
                        paid[j] += hand[j].energy();
                        let y = lines[j].observe(hand[j], false, |at, c| {
                            if c.deposit() > 0. && !appeared[j][at] {
                                count[j] += 1;
                                appeared[j][at] = true;
                                sites[j].get_or_insert(at);
                            }
                            if sites[j] == Some(at) {
                                first[j].watch(law, t, c);
                            }
                        });
                        out[j] += y.energy();
                        if j < 2 {
                            hand[j + 1] = y;
                        }
                        error[j] = error[j].max((lines[j].energy() + out[j] - paid[j]).abs());
                    }
                }
                for j in 0..3 {
                    let l = &lines[j];
                    let w = first[j];
                    println!(
                        "{a},{exposure},{},{},{},{j},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        sizes[0],
                        sizes[1],
                        sizes[2],
                        paid[j],
                        out[j],
                        n(sites[j]),
                        count[j],
                        w.peak,
                        n(w.born),
                        n(w.turned),
                        n(w.lost),
                        w.rotation,
                        flag(w.unlit_turn),
                        l.bound(),
                        l.flying(),
                        error[j]
                    );
                }
            }
        }
    }
}
