#![forbid(unsafe_code)]
mod process;
use aether_wake::{
    guide,
    history::{bench::*, order::*, *},
    lab::*,
    opposite::*,
    *,
};
use std::io;

const HELP: &str = "Wake   /   What does a memory spend?

  wake motion                  Follow a line with no work variable
  wake opposite [bits ...]     Test balanced 12-site phase masks
  wake inherit [0..47]         Spend an identical optical history in different forms
  wake order [1..48]           Retain just the motion after two optical fronts
  wake processes               Interrupt real senders and replay only their light
  wake local                   Same measurement in memory

The last two commands print CSV. See docs/wake/README.md for units and controls.";

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, HELP)
}
fn motion() {
    let law = Law::default();
    let mut w = signs(483);
    let mut best = (0, w);
    for t in 1..=64 {
        w.step(law);
        if w.common() > best.1.common() {
            best = (t, w);
        }
    }
    println!(
        "{:012b}   common motion at input {:.6}",
        483,
        signs(483).common()
    );
    println!(
        "At {}   energy {:.6}   common {:.6}   difference {:.6}",
        best.0,
        best.1.energy(),
        best.1.common(),
        best.1.contrast()
    );
    for (name, f) in [("live", law), ("linear", Law::linear())] {
        let mut line = best.1;
        let light: f64 = (0..512).map(|_| line.step(f).energy()).sum();
        println!(
            "{name:>10}   next 512   light {light:.6}   remaining {:.6}",
            line.energy()
        );
    }
    let (quiet, gate) = guide::reference();
    println!(
        "\nSecond preparation at age {AGE}   energy {:.6}",
        quiet.energy()
    );
    for (name, period) in [("quiet", 0), ("one", N), ("all", 1)] {
        let mut w = quiet;
        if period > 0 {
            for z in w.0.iter_mut().step_by(period) {
                *z = z.turn(1e-6);
            }
        }
        let mut first = None;
        let mut total = 0.;
        for t in 1..=2048 {
            let out = w.step(law).energy();
            if out >= gate && first.is_none() {
                first = Some(t);
            }
            total += out;
        }
        println!(
            "{name:>10}   first {:>4}   light {total:.9e}   left {:.6}",
            time(first),
            w.energy()
        );
    }
}
fn time(t: Option<usize>) -> String {
    t.map_or_else(|| "none".to_string(), |n| n.to_string())
}
fn opposite_demo(text: &str) -> io::Result<()> {
    if text.len() != N || !text.bytes().all(|v| v == b'0' || v == b'1') {
        return Err(invalid());
    }
    let mask = u16::from_str_radix(text, 2).map_err(|_| invalid())?;
    if mask.count_ones() != 6 {
        return Err(invalid());
    }
    let (meter, ray, _, _) = observe(signs(mask), tapped(), false);
    let (w, gate) = guide::reference();
    let path = guide::listen(&ray, w, Law::default(), guide::Inlet::Matched);
    let received = path.iter().position(|x| x.emitted >= gate).map(|t| t + 1);
    let (shift, reflection) = opposite::<N>(mask.into());
    println!("{text}   edges {}   port {:>4}   next line {:>4}   shift {shift}   reflection {reflection}",boundaries(mask),time((meter.first!=0).then_some(meter.first)),time(received));
    Ok(())
}

fn inheritance(n: usize) {
    let mut a = old(histories()[n]);
    println!("History {n}   ordered results {:?}", a.book.entries());
    println!(
        "wavefront     read    inherited   motion     fresh / 128   retries served from memory"
    );
    for (name, mask, enabled) in [
        ("dark", 0, false),
        ("empty", 0, true),
        ("flat", 0, true),
        ("stripe", 0xaaa, true),
        ("notch", LAST, false),
        ("notch", LAST, true),
        ("twin A", 214, true),
        ("twin B", 604, true),
    ] {
        let mut light = broadcast(&mut a.clone(), mask, FRAME);
        if matches!(name, "dark" | "empty") {
            light.fill(NOTHING);
        }
        let b = read(
            &light,
            Eye {
                enabled,
                ..Eye::default()
            },
            |_, _, _| {},
        );
        let jobs = |w, mixed| future(w, Law::default(), mixed, JOB_PRICE, |_, _, _, _| {});
        let fresh = jobs(b.clone(), false).fresh;
        let mixed = jobs(b.clone(), true).replies;
        println!(
            "{name:12} {enabled:6}   {:7}   {:.6}   {fresh:4}          {mixed}",
            b.book == a.book,
            b.motion.energy()
        );
    }
    broadcast(&mut a, LAST, FRAME);
    println!(
        "Source after transmission   {} fresh",
        future(a, Law::default(), false, JOB_PRICE, |_, _, _, _| {}).fresh
    );
}
fn ordering(gap: usize) {
    let (_, gate) = guide::reference();
    println!("Gap {gap}   only motion survives after the second receipt");
    println!("Separate copies for passive observation and immediate work");
    println!("order          earlier flash   first later    within 16     fresh / 128");
    for order in [Order::Early, Order::Late, Order::Even, Order::Uneven] {
        let (w, p) = transmit(order, gap, Setup::default());
        let mut copy = w;
        let first = (1..=128).find(|_| copy.step(Law::default()).energy() >= gate);
        println!(
            "{:13} {:>8}          {:>4}            {:5}          {}",
            order.name(),
            time((p.first > 0).then_some(p.first)),
            time(first),
            first.is_some_and(|k| k <= 16),
            service(w, Law::default())
        );
    }
    println!("\nOne line doing both  /  first later flash and grants out of 128");
    println!("wait     uneven first       uneven last");
    let pair = [Order::Early, Order::Late].map(|o| transmit(o, gap, Setup::default()).0);
    for delay in 0..=16 {
        print!("{delay:>4} ");
        for w in pair {
            let r = joint(w, delay, gate);
            print!(
                "   {:>4}   {:>3}       ",
                time((r.first != 0).then_some(r.first)),
                r.grants
            );
        }
        println!();
    }
}
fn main() -> io::Result<()> {
    let mut params = std::env::args().skip(1);
    let cmd = params.next();
    let args: Vec<_> = params.collect();
    let number = |default| match &args[..] {
        [] => Ok(default),
        [n] => n.parse::<usize>().map_err(|_| invalid()),
        _ => Err(invalid()),
    };
    match cmd.as_deref().unwrap_or("motion") {
        "motion" if args.is_empty() => motion(),
        "--help" | "-h" => println!("{HELP}"),
        "opposite" => {
            if args.is_empty() {
                for text in ["000001011111", "000001101111"] {
                    opposite_demo(text)?;
                }
            } else {
                for text in &args {
                    opposite_demo(text)?;
                }
            }
        }
        "inherit" => {
            let k = number(0)?;
            if k >= histories().len() {
                return Err(invalid());
            }
            inheritance(k);
        }
        "order" => {
            let gap = number(16)?;
            if !(1..=48).contains(&gap) {
                return Err(invalid());
            }
            ordering(gap);
        }
        "processes" if args.is_empty() => return process::experiments(true),
        "local" if args.is_empty() => return process::experiments(false),
        "--reader" if args.is_empty() => return process::reader(),
        "--source" if args.is_empty() => return process::source(),
        _ => return Err(invalid()),
    }
    Ok(())
}
