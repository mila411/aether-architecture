use super::*;
use aether_shoal::{
    light::{Counter, Lamps, LAST, SAMPLES},
    Medium, Sheet,
};

/// The original counter is in the audit only. A relay either images the
/// transmitted V amplitudes or concentrates their total energy losslessly
/// into one beam. The latter is an idealised laboratory intervention.
pub fn shoal() {
    assert_eq!(N, SAMPLES);
    println!("route,left,right,t,selected,starts,source_active,active,gap,peak,peak_site,effects,count,energy,input,work,spent,balance,error");
    for route in ["image", "focus", "travel"] {
        for left in [false, true] {
            for right in [false, true] {
                let lamps = Lamps::standard(left, right).with_vertical_pilot();
                let mut sheet = Sheet::new(N, Medium::default(), Boundary::Open);
                let mut water = Water::new(N, Material::default(), Boundary::Open);
                let mut counter = Counter::default();
                let mut audit = Record::new(N);
                for t in 0..=LAST + 24 {
                    let mut beams = [Beam::OFF; N];
                    let mut selected = 0.;
                    let mut sites = 0;
                    if t <= LAST {
                        let x = lamps.input(t, N, Boundary::Open);
                        sheet.contact(&x, |i, y| {
                            let ray = if x(i).back == lamps.front.back {
                                y.through
                            } else {
                                y.reflected
                            };
                            let v = Ray(DARK.0, ray.1);
                            selected += v.energy();
                            sites += usize::from(v.energy() > 0.);
                            if route == "image" {
                                beams[i] = Beam::new(v, false);
                            }
                        });
                        sheet.advance();
                        if route != "image" {
                            let i = if route == "focus" { C } else { C + 2 * t };
                            beams[i] = Beam::new(V * selected.sqrt(), false);
                        }
                    }
                    counter.listen(selected);
                    let f = audit.step(&mut water, |i| (beams[i], true), |_, _| {});
                    let bill = audit.ledger;
                    let balance = (bill.input - bill.spent() - water.energy()).abs();
                    println!("{route},{},{},{t},{selected},{},{sites},{},{},{},{},{},{},{},{},{},{},{balance},{}",
                 bit(left),bit(right),counter.pulses,f.active,f.gap,f.possible,f.peak,f.paid,audit.actions,water.energy(),
                 bill.input,bill.work,bill.spent(),audit.error);
                }
            }
        }
    }
}

/// Spatial records for the offline observatory. Coordinates relative to
/// the first drive on a line, the midpoint of two lamps, or the antipode.
pub fn atlas() {
    println!("case,t,x,amplitude,right,left,active,even,odd,offer,paid,recoil");
    for name in [
        "twice", "fixed", "late", "scatter", "ring", "dump", "pair", "one", "delay", "unequal",
        "shift",
    ] {
        let ring = matches!(name, "ring" | "dump");
        let pair = matches!(name, "pair" | "one" | "delay" | "unequal" | "shift");
        let law = if ring {
            Material {
                restitution: if name == "dump" { 0. } else { 1. },
                ..Material::engine()
            }
        } else if pair {
            Material {
                quantum: 9. / 64.,
                ..Material::engine()
            }
        } else {
            Material::default()
        };
        let n = if ring { 32 } else { N };
        let origin = n / 2;
        let mut s = Water::new(n, law, if ring { Boundary::Ring } else { Boundary::Open });
        for t in 0..=20 {
            if name == "scatter" && t == 4 {
                super::arrival::cut(&mut s, name);
            }
            let prev = s.field.clone();
            let drive = |i| {
                let x = i as isize - origin as isize;
                if pair {
                    if x == -16 && t == 0 {
                        4.
                    } else if x == 16 + isize::from(name == "shift")
                        && t == usize::from(name == "delay")
                    {
                        if name == "unequal" {
                            -4.
                        } else {
                            4.
                        }
                    } else {
                        0.
                    }
                } else if (t == 0 && x == 0)
                    || (!ring
                        && t == 8
                        && x == match name {
                            "fixed" => 0,
                            "late" => 20,
                            _ => 16,
                        })
                {
                    4.
                } else {
                    0.
                }
            };
            s.step(
                |i| (flash(drive(i)), name != "one" || i != origin + 16),
                |i, y| {
                    let x = if ring {
                        (i as isize + 16) % 32 - 16
                    } else {
                        i as isize - origin as isize
                    };
                    if ring || (-44..=52).contains(&x) {
                        let m = prev[i];
                        println!(
                            "{name},{t},{x},{},{},{},{},{},{},{},{},{}",
                            drive(i),
                            m.right,
                            m.left,
                            bit(y.active),
                            y.light.even,
                            y.light.odd,
                            y.offer,
                            bit(y.paid()),
                            y.recoil
                        );
                    }
                },
            );
        }
    }
}
