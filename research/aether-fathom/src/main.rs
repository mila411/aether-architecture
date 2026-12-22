#![forbid(unsafe_code)]
mod stations;
mod worker;
fn check(result: Result<(), String>) {
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(2)
    }
}
use aether_fathom::{observe::*, *};

fn run(rate: f64, tilt: f64, radius: f64) {
    let law = Law::new(0.1);
    let mut a = Line::new(law, 960);
    let kick = Kick { rate, tilt, radius };
    a.prepare(|x| kick.at(x));
    let mut events = vec![];
    let e = a.energy();
    let n = 3200;
    for t in 0..=n {
        record(&mut events, t, ridge(&a));
        if t < n {
            a.step();
        }
    }
    println!("start  gone   peak t   peak x   peak q    width   max islands");
    for ev in events {
        let time = |i: usize| i as f64 * law.dt;
        let end = if ev.end <= n {
            format!("{:.3}", time(ev.end))
        } else {
            String::from("open")
        };
        println!(
            "{:6.3} {:>6} {:7.3} {:7.2} {:9.5} {:6.2} {:3}",
            time(ev.begin),
            end,
            time(ev.crown),
            ev.r.place,
            ev.r.peak,
            ev.r.width,
            ev.most
        );
    }
    println!("energy {e:.9} -> {:.9}", a.energy());
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let input: Vec<_> = args.iter().map(String::as_str).collect();
    match input.as_slice() {
        ["load"] => worker::child().expect("worker I/O"),
        ["processes"] => worker::experiments(true).expect("process I/O"),
        ["inline"] => worker::experiments(false).expect("inline I/O"),
        ["record", a, b] => check(stations::record(a, b, "0")),
        ["record", a, b, f] => check(stations::record(a, b, f)),
        ["read"] => check(stations::read(5)),
        ["read", "1"] => check(stations::read(1)),
        ["read", "3"] => check(stations::read(3)),
        ["demo"] => run(3., 1., 4.),
        ["launch", a, b, r] => {
            if let (Ok(a), Ok(b), Ok(r)) = (a.parse::<f64>(), b.parse::<f64>(), r.parse::<f64>()) {
                if a.abs() <= 6. && b.abs() <= 2. && (1.0..=5.).contains(&r) {
                    return run(a, b, r);
                }
            }
            eprintln!("expected |rate| <= 6, |tilt| <= 2 and radius 1..5");
            std::process::exit(2)
        }
        _ => {
            eprintln!("usage: fathom demo | launch RATE TILT RADIUS | record A B [DRAW] | read [1|3] | processes | inline");
            std::process::exit(2)
        }
    }
}
