use super::{flag, n};
use aether_knock::{
    bench::Watch,
    medium::{Law, Light, Line},
    record::Sample,
};
fn read(got: Light) -> [i32; 4] {
    Sample {
        got,
        sent: Light::DARK,
    }
    .read(4096)
    .unwrap()
    .0
}

pub fn cause() {
    println!("a,exposure,mode,phase,sent,hit,deadline,turn,death_by_deadline,old,out,incoming,far,load,omitted,replace,early,strong,dark,cut,actual,contact,effect,work,error");
    for i in 1..=32 {
        for exposure in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
            let a = f64::from(i) * 0.25;
            let law = Law {
                exposure,
                ..Law::default()
            };
            let mut initial = Line::new(24, law);
            let mut w = Watch::default();
            let mut start = None;
            for t in 0..64 {
                let got = initial.observe(
                    if t == 0 {
                        Light::new(a, a)
                    } else {
                        Light::DARK
                    },
                    false,
                    |i, c| {
                        if i == 12 {
                            w.watch(law, t, c);
                        }
                    },
                );
                if read(got)[2..] != [0, 0] {
                    start = Some(t + 1);
                    break;
                }
            }
            let Some(start) = start else { continue };
            for mode in ["full", "drain"] {
                for phase in [-1, 1] {
                    let mut line = initial.clone();
                    if mode == "drain" {
                        line.drain();
                    }
                    let mut dark = line.clone();
                    let mut cut = line.clone();
                    let mut cost = line.energy() + 0.125 * 0.125 * 0.5;
                    let mut z = None;
                    let mut early = None;
                    let mut adjust = 0.;
                    let mut err = 0_f64;
                    let mut end = w;
                    let hit = start + 11;
                    let deadline = hit + 11;
                    for t in start..=deadline {
                        let x = if t == start {
                            Light::new(0.125 * f64::from(phase), 0.)
                        } else {
                            Light::DARK
                        };
                        let mut c = Default::default();
                        let mut d = Default::default();
                        let omit = dark.observe(Light::DARK, false, |j, v| {
                            if j == 12 {
                                d = v
                            }
                        });
                        let got = line.observe(x, false, |j, v| {
                            if j == 12 {
                                c = v
                            }
                        });
                        let changed = cut.step(x);
                        end.watch(law, t, c);
                        if read(got) != read(omit) {
                            early.get_or_insert(t);
                        }
                        if t == hit {
                            assert_eq!(c.before, d.before);
                            assert_eq!(d.rays, Light::DARK);
                            adjust = cut.intercept(12, d.out.b);
                            cost += adjust;
                            z = Some((c, d, law.energy(c.before)));
                        }
                        cost -= changed.energy();
                        err = err.max((cut.energy() - cost).abs());
                        if t < deadline {
                            assert_eq!(got, changed);
                            continue;
                        }
                        let (c, d, e) = z.unwrap();
                        let effect = read(got)[2] != read(changed)[2];
                        let contact = c.out.b != d.out.b;
                        let strong = w.turned.is_some()
                            && e > 1.
                            && end.lost.is_none_or(|u| u >= hit)
                            && effect
                            && contact;
                        println!("{a},{exposure},{mode},{phase},{start},{hit},{deadline},{},{},{e},{},{},{},{},{},{adjust},{},{},{},{},{},{},{},{},{err}",n(w.turned),n(end.lost),c.out.b,c.rays.a,c.rays.b,c.deposit(),d.deposit(),n(early),flag(strong),omit.a,changed.a,got.a,flag(contact),flag(effect),d.deposit()-c.deposit());
                    }
                }
            }
        }
    }
}
