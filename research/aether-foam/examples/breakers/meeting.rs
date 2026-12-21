use super::*;

#[derive(Clone, Copy)]
struct Setup {
    distance: usize,
    lag: usize,
    a: f64,
    b: f64,
    left: bool,
    right: bool,
    law: Material,
}
fn lamps(w: f64, mask: usize) -> Setup {
    Setup {
        distance: 32,
        lag: 0,
        a: 4.,
        b: 4.,
        left: mask & 1 != 0,
        right: mask & 2 != 0,
        law: Material {
            quantum: w,
            ..Material::engine()
        },
    }
}

fn header() {
    println!("case,distance,lag,a,b,left,right,quantum,restitution,first,second,repeat,extra,at,site,x,y,peak,peak_t,peak_site,gap,earliest_bound,ceiling,energy,input,reflected,emitted,work,dump,recoil,heat,escaped,balance,error,mass_error");
}
fn run(name: &str, s: Setup) {
    let (left, right) = (C - s.distance / 2, C + s.distance.div_ceil(2));
    let mut water = Water::new(N, s.law, Boundary::Open);
    let mut a = Record::new(N);
    let (mut first, mut second, mut repeat, mut extra) = (0, 0, 0, 0);
    let (mut at, mut site, mut mass) = (-1, -1, Ejection::default());
    let (mut peak, mut when, mut place, mut gap) = (0., 0, 0, 0);
    let (mut bound, mut exported) = (-1, 0.);
    for t in 0..=96 {
        let quiet = a.quiet;
        a.step(
            &mut water,
            |i| {
                if i == left {
                    (if t == 0 { flash(s.a) } else { Beam::OFF }, s.left)
                } else if i == right {
                    (if t == s.lag { flash(s.b) } else { Beam::OFF }, s.right)
                } else {
                    (Beam::OFF, true)
                }
            },
            |i, y| {
                if i != left && i != right && y.offer > peak {
                    (peak, when, place) = (y.offer, t, i);
                }
                if let Some(m) = s.law.eject(y) {
                    exported += m.energy();
                    if i == left && t == 0 {
                        first += 1
                    } else if i == right && t == s.lag {
                        second += 1
                    } else if i == left || i == right {
                        repeat += 1
                    } else {
                        if extra == 0 {
                            (at, site, mass, gap) = (t as i32, i as i32, m, quiet)
                        }
                        extra += 1
                    }
                }
            },
        );
        if bound < 0 && t >= s.lag && s.law.ceiling(water.energy()) < s.law.quantum {
            bound = t as i32
        }
    }
    let l = a.ledger;
    let energy = water.energy();
    let balance = (l.input - l.spent() - energy).abs();
    let mass_error = (exported - l.work).abs();
    println!("{name},{},{},{},{},{},{},{},{},{first},{second},{repeat},{extra},{at},{site},{},{},{peak},{when},{place},{gap},{bound},{},{energy},{},{},{},{},{},{},{},{},{balance},{},{mass_error}",
    s.distance,s.lag,s.a,s.b,bit(s.left),bit(s.right),s.law.quantum,s.law.restitution,mass.x,mass.y,s.law.ceiling(energy),
    l.input,l.reflected,l.emitted,l.work,l.dump,l.recoil,l.heat,l.escape,a.error);
}

pub fn meeting() {
    header();
    for w in [0.125, 9. / 64.] {
        for mask in 0..4 {
            for a in [4., -4.] {
                for b in [4., -4.] {
                    run(
                        "pair",
                        Setup {
                            a,
                            b,
                            ..lamps(w, mask)
                        },
                    )
                }
            }
        }
    }
}
pub fn margins() {
    header();
    for w in [0.125, 9. / 64.] {
        for mask in 0..4 {
            let p = lamps(w, mask);
            for distance in 20..=48 {
                run("distance", Setup { distance, ..p });
            }
            for lag in 0..=12 {
                run("delay", Setup { lag, ..p });
            }
            for n in 0..=16 {
                let value = 3.5 + n as f64 / 16.;
                run("left", Setup { a: value, ..p });
                run(
                    "both",
                    Setup {
                        a: value,
                        b: value,
                        ..p
                    },
                );
                run(
                    "loss",
                    Setup {
                        law: Material {
                            restitution: n as f64 / 16.,
                            ..p.law
                        },
                        ..p
                    },
                );
            }
        }
    }
}

/// The distance and delay margins suggested a sampling effect. Cross
/// them and remove spreading. At zero spread, intersection requires
/// distance + 2*lag to be divisible by four at an actual contact.
pub fn lattice() {
    header();
    for (name, spread) in [
        ("sharp", 0.),
        ("narrow", 0.0625),
        ("standard", 0.125),
        ("broad", 0.25),
    ] {
        for mask in 0..4 {
            let p = lamps(9. / 64., mask);
            for distance in 28..=36 {
                for lag in 0..=6 {
                    run(
                        name,
                        Setup {
                            distance,
                            lag,
                            law: Material { spread, ..p.law },
                            ..p
                        },
                    );
                }
            }
        }
    }
}
