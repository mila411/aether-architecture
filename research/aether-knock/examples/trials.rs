//! One deterministic experiment per invocation. Labels never enter a sensor.
#[path = "trials/again.rs"]
mod again;
#[path = "trials/cause.rs"]
mod cause;
#[path = "trials/census.rs"]
mod census;
#[path = "trials/challenge.rs"]
mod challenge;
#[path = "trials/closed.rs"]
mod closed;
#[path = "trials/delivery.rs"]
mod delivery;
#[path = "trials/grid.rs"]
mod grid;
#[path = "trials/precision.rs"]
mod precision;
#[path = "trials/probe.rs"]
mod probe;
#[path = "trials/train.rs"]
mod train;
#[path = "trials/twins.rs"]
mod twins;
use aether_knock::bench::{survey, Drive};
use aether_knock::medium::{Law, Light};
fn n(t: Option<usize>) -> i64 {
    t.map_or(-1, |s| s as i64)
}
fn flag(x: bool) -> u8 {
    u8::from(x)
}
fn header() {
    println!("kind,bonds,width,delay,a,b,exposure,overlap,k,h,sub,slots,site,count,ties,paid,born,turned,lost,radiated,unlit,entry,first_deposit,first_out,rotation,peak,arrived,above,offered,collected,bound,flying,error");
}
fn row(kind: &str, bonds: usize, d: Drive, l: Law, slots: usize) {
    let s = survey(l, bonds, d, slots);
    let w = s.first;
    println!("{kind},{bonds},{},{},{},{},{},{},{},{},{},{slots},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",d.width,d.delay,d.first.a,d.first.b,l.exposure,l.overlap,l.stiffness,l.flight,l.subdivisions,n(s.site),s.count,s.ties,n(w.paid),n(w.born),n(w.turned),n(w.lost),n(w.radiated),flag(w.unlit_turn),flag(w.entry_turn),w.first_deposit,w.first_out,w.rotation,w.peak,n(s.first_return),flag(s.present_at_return),s.offered,s.received,s.bound,s.flying,s.error);
}
fn opening() {
    header();
    let law = Law::default();
    for bonds in [24, 25] {
        for delay in -7..=7 {
            for (k, x) in [
                ("empty", Light::DARK),
                ("single", Light::new(8_f64.sqrt(), 0.)),
                ("opposite", Light::new(2., -2.)),
                ("pair", Light::new(2., 2.)),
                ("off", Light::new(2., 2.)),
            ] {
                let d = Drive {
                    first: x,
                    delay,
                    width: 1,
                };
                let l = Law {
                    overlap: if k == "off" { 0. } else { law.overlap },
                    ..law
                };
                row(k, bonds, d, l, 108);
            }
            row(
                "half",
                bonds * 2,
                Drive {
                    delay: delay * 2,
                    ..Drive::pair(2.)
                },
                Law { flight: 0.5, ..law },
                216,
            );
            row(
                "wide",
                bonds,
                Drive {
                    delay,
                    width: 2,
                    ..Drive::pair(2.)
                },
                law,
                108,
            );
        }
    }
}
fn material() {
    header();
    for k in [0.5, 1., 2.] {
        for h in [0.5, 1., 1.5] {
            for exposure in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
                for subdivisions in [4, 8, 32] {
                    row(
                        "free",
                        24,
                        Drive::pair(2.),
                        Law {
                            exposure,
                            stiffness: k,
                            flight: h,
                            subdivisions,
                            ..Law::default()
                        },
                        108,
                    );
                }
            }
        }
    }
}
fn beams() {
    header();
    for i in 0..=32 {
        for exposure in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
            row(
                "gain",
                24,
                Drive::pair(f64::from(i) * 0.25),
                Law {
                    exposure,
                    ..Law::default()
                },
                108,
            );
        }
    }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("opening") => opening(),
        Some("material") => material(),
        Some("beams") => beams(),
        Some("probe") => probe::probe(),
        Some("twins") => twins::twins(),
        Some("tune") => twins::tune(),
        Some("cause") => cause::cause(),
        Some("challenge") => challenge::challenge(challenge::Report::Counts),
        Some("voices") => challenge::challenge(challenge::Report::Voices),
        Some("census") => census::census(),
        Some("signs") => challenge::signs(),
        Some("silence") => challenge::silence(),
        Some("exchange") => challenge::challenge(challenge::Report::Exchange),
        Some("inverse") => grid::inverse(),
        Some("grid") => grid::grid(),
        Some("examples") => grid::examples(),
        Some("letters") => delivery::letters(),
        Some("faults") => delivery::faults(),
        Some("prior") => delivery::prior(),
        Some("relay") => delivery::relay(),
        Some("sever") => train::sever(),
        Some("train_path") => train::train_path(),
        Some("balance") => train::balance(),
        Some("handoff") => train::handoff(),
        Some("loop_path") => closed::loop_path(),
        Some("intercept") => closed::intercept(),
        Some("repeat") => closed::repeat(),
        Some("surface") => closed::surface(),
        Some("closed") => closed::closed(),
        Some("again") => again::again(),
        Some("rays") => again::rays(),
        Some("renewal") => again::renewal(),
        Some("interval") => precision::interval(),
        Some("precision") => precision::precision(),
        Some("flight") => precision::flight(),
        _ => {
            eprintln!("select an experiment from docs/knock/README.md");
            std::process::exit(2);
        }
    }
}
