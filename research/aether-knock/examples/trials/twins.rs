use super::{flag, n};
use aether_knock::medium::{Law, Light, Rotor};
use aether_knock::record::Sample;
use aether_knock::twins::*;

pub fn twins() {
    println!("world,mode,slot,site,a,b,paid,collected,removed,first_q,first_p,first_e,drain,q,p,e,offer_a,offer_b,got_a,got_b,code_a,code_b,target_a,target_b,out_a,out_b,after,site2_a,site2_b,cross_a,cross_b,bound,flying,received,error");
    let law = material();
    let sets = aligned(law);
    let x = matched_probe(law, sets[1]);
    for (i, setting) in sets.into_iter().enumerate() {
        for mode in ["question", "dark", "reverse", "erase", "retain", "weak"] {
            let p = prepare(law, setting, mode != "retain");
            let mut line = p.line;
            let drain = if mode == "erase" {
                -line.replace(setting.site, Rotor::default())
            } else {
                0.
            };
            let mut received = 0.;
            let mut sent = 0.;
            for slot in 0..24 {
                let a = match mode {
                    "dark" => 0.,
                    "reverse" => -x,
                    "weak" => x * 0.5,
                    _ => x,
                };
                let offer = if slot == 0 {
                    Light::new(a, 0.)
                } else {
                    Light::DARK
                };
                sent += offer.energy();
                let mut at = Default::default();
                let mut cross = Default::default();
                let got = line.observe(offer, false, |j, c| {
                    if j == setting.site {
                        at = c
                    }
                    if j == 2 {
                        cross = c
                    }
                });
                received += got.energy();
                let code = Sample { sent: offer, got }.read(GAIN).unwrap().0;
                let error =
                    line.energy() + received + p.collected + p.removed + drain - p.paid - sent;
                println!("{i},{mode},{slot},{},{},{},{},{},{},{},{},{},{drain},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{received},{error}",setting.site,p.drive.a,p.drive.b,p.paid,p.collected,p.removed,p.first.q,p.first.p,law.energy(p.first),at.before.q,at.before.p,law.energy(at.before),offer.a,offer.b,got.a,got.b,code[2],code[3],at.rays.a,at.rays.b,at.out.a,at.out.b,law.energy(at.after),cross.rays.a,cross.rays.b,cross.out.a,cross.out.b,line.bound(),line.flying());
            }
        }
    }
}
fn compare(law: Law, kind: &str, settings: [Setting; 2], collect: bool, x: f64, shift: f64) {
    let [a, b] = settings.map(|p| prepare(law, p, collect));
    let pre_a = law.energy(a.line.motion()[1]);
    let pre_b = law.energy(b.line.motion()[2]);
    let [a, b] = [a.line, b.line].map(|l| listen(l, x, 32));
    let mut diff = 0_f64;
    for (u, v) in a.iter().zip(&b).take(DEADLINE) {
        for (p, q) in u.values().into_iter().zip(v.values()) {
            diff = diff.max((p - q).abs());
        }
    }
    println!(
        "{kind},{},{},{},{},{shift},{},{},{x},{pre_a},{pre_b},{},{},{},{},{diff},{},{},{},{},{}",
        law.subdivisions,
        law.exposure,
        law.flight,
        flag(collect),
        settings[0].alpha,
        settings[1].alpha,
        a[2].got.a,
        b[2].got.a,
        a[2].got.b,
        b[2].got.b,
        n(changed(&a, &b, None)),
        n(changed(&a, &b, Some(16))),
        n(changed(&a, &b, Some(256))),
        n(changed(&a, &b, Some(GAIN))),
        n(changed(&a, &b, Some(65536)))
    );
}
pub fn tune() {
    println!("kind,sub,exposure,h,collect,shift,alpha_a,alpha_b,probe,ea,eb,a2,b2,far_a,far_b,maxdiff,raw,bin16,bin256,bin4096,bin65536");
    let law = material();
    let both = aligned(law);
    let x = matched_probe(law, both[1]);
    for subdivisions in [1, 2, 4, 8, 16, 32, 64, 128] {
        let l = Law {
            subdivisions,
            ..law
        };
        compare(l, "frozen", both, true, x, 0.);
        let s = aligned(l);
        compare(l, "fitted", s, true, matched_probe(l, s[1]), 0.);
    }
    compare(law, "retain", both, false, x, 0.);
    for sign in [-1., 0., 0.5, 1., 2.] {
        compare(law, "phase", both, true, sign * x, sign);
    }
    for k in [0, 4, 8, 12, 16, 20, 24, 28] {
        let d = 2_f64.powi(-k);
        for offset in [-d, d] {
            for i in [0, 1] {
                let mut s = both;
                s[i].alpha += offset;
                compare(
                    law,
                    if i == 0 { "split_a" } else { "split_b" },
                    s,
                    true,
                    x,
                    offset,
                );
            }
            compare(
                Law {
                    flight: 1. + 0.25 * offset,
                    ..law
                },
                "time",
                both,
                true,
                x,
                offset,
            );
            compare(law, "beam", both, true, x * (1. + offset), offset);
        }
        compare(
            Law {
                exposure: 1. - d,
                ..law
            },
            "exposure",
            both,
            true,
            x,
            -d,
        );
    }
}
