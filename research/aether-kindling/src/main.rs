#![forbid(unsafe_code)]
mod service;

use aether_kindling::{optics::*, seams::*, *};
use std::io::{self, ErrorKind};

const HELP: &str = "Kindling  /  zero charged bonds

  kindling [relay|first|rest|balanced|both]
  kindling loss [contact]      cover one contribution after that many contacts
  kindling fork [contact]      take the second line into isolation
  kindling seams [mask ...]    12 digits, six ones per pulse, 4096 contacts apart
  kindling services            run the process interventions
  kindling load                return unused light in the process experiment
  kindling local | load_local  run the corresponding in-memory model
  kindling survey              scan the gate price, fraction and request period
  kindling crossings           replay the sixteen adjacent transitions in processes
  kindling crossings_local     replay the same histories in memory

The commands from services onward write CSV. Open docs/kindling/README.md for units.";

fn invalid(arg: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, arg.to_owned())
}

fn experiment(name: &str, cut: usize) {
    let mut first = flash();
    let mut path = Route::Forward;
    let mut law = relay();
    match name {
        "first" => law = Law::default(),
        "rest" => first = NIGHT,
        "loss" | "both" | "balanced" => {
            path = Route::Comb;
            first = twins();
        }
        _ => (),
    }
    let mut a = World::new(law, path, FLIGHT, first);
    println!(
        "Kindling / {name} / {} / {} unit(s) of incident light",
        path.name(),
        sum(&first)
    );
    println!("Every line starts at rest with zero usable work.");
    if name == "loss" || name == "both" {
        println!(
            "Close {} after contact {cut}.",
            if name == "both" {
                "both routes"
            } else {
                "one route"
            }
        );
    }
    println!("\n block        tap 0        tap 1        tap 2      work 0     work 1     work 2");
    let mut e = [Episodes::default(); 3];
    let mut prior = a.available();
    for block in 1..=128 {
        let mut taps = [0.; 3];
        for j in 0..WIDTH {
            let open = (block - 1) * WIDTH + j < cut;
            let c = a.expose([
                open || !matches!(name, "loss" | "both"),
                open || name != "both",
                true,
            ]);
            for (tap, r) in taps.iter_mut().zip(c.output) {
                *tap += energy(&r.field) * TAP;
            }
        }
        for (r, tap) in e.iter_mut().zip(taps) {
            r.push(tap, FLOOR);
        }
        if block <= 24 || matches!(block, 32 | 64 | 128) {
            print!("{block:6}");
            for x in taps {
                print!(" {x:>11.3e}{}", if x >= FLOOR { "*" } else { " " });
            }
            for s in &a.sheets {
                print!(" {:>10.2e}", s.stored());
            }
            println!();
        }
        let u = a.available() + a.exports;
        assert!(u <= prior + 1e-10 && a.error() < 1e-10);
        prior = u;
    }
    println!("\n* Tap >= 1e-5 in 32 contacts. An episode needs two such blocks in succession.");
    for (i, p) in e.iter().enumerate() {
        if p.runs > 0 {
            println!(
                "Line {i}   first {:>3}   last {:>3}   episodes {}   total tap {:.6e}",
                p.first, p.last, p.runs, p.light
            );
        } else {
            println!("Line {i}   no episode   total tap {:.6e}", p.light);
        }
    }
    println!(
        "At contact 4096   remaining availability {:.6e}   energy error {:.3e}",
        a.available(),
        a.error()
    );
}

fn isolate(contact: usize) {
    let mut a = World::new(relay(), Route::Forward, FLIGHT, flash());
    for _ in 0..contact {
        a.step();
    }
    let s = &a.sheets[1];
    println!("Line 1 after contact {contact}. No queued or later light admitted to either isolated copy.");
    println!(
        "Work {:.8e}   motion {:.8e}   thermal availability {:.8e}",
        s.stored(),
        s.motion(),
        s.available_heat()
    );
    for mode in ["isolated", "discharged to heat", "connected"] {
        let mut b = a.clone();
        if mode == "discharged to heat" {
            b.sheets[1].quench();
        }
        let mut received = 0.;
        let mut sent = 0.;
        for _ in 0..1024 {
            let r = if mode == "connected" {
                let c = b.step();
                received += energy(&c.input[1]);
                c.output[1]
            } else {
                b.sheets[1].step(&DARK)
            };
            sent += energy(&r.field);
        }
        assert!((s.total() + received - b.sheets[1].total() - sent).abs() < 1e-10);
        println!("{mode:>18}   received {received:.8e}   emitted {sent:.8e}");
    }
}

fn counter(args: &[String]) -> io::Result<()> {
    let law = Law::default();
    let mut sheet = Sheet::new(law, [AMBIENT; N]).unwrap();
    let mut meter = Meter::default();
    let mut masks = vec![63, 0b001001110110, 0b101010101010];
    if !args.is_empty() {
        masks.clear();
        for a in args {
            let m =
                u16::from_str_radix(a, 2).map_err(|_| invalid("expected twelve binary digits"))?;
            if a.len() != N
                || m.count_ones() != HOT as u32
                || !a.bytes().all(|x| matches!(x, b'0' | b'1'))
            {
                return Err(invalid("each mask needs six ones and six zeroes"));
            }
            masks.push(m);
        }
    }
    println!("Pulse          first tap    inferred T     cold   corrected    actual hot intervals");
    for m in masks {
        let first = TAP * energy(&sheet.step(&pulse(m)).field);
        println!(
            "{m:012b}   {first:.4e}   {:.6e}    {:>3}         {:>3}           {}",
            meter.temperature(),
            read(first, law, 0.),
            meter.predict(law, first, 0.),
            truth(m)
        );
        meter.observe(1., first);
        for _ in 1..4096 {
            meter.observe(0., TAP * energy(&sheet.step(&DARK).field));
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "relay".into());
    let tail: Vec<_> = args.collect();
    let number = |fallback| -> io::Result<usize> {
        match tail.as_slice() {
            [] => Ok(fallback),
            [v] => v
                .parse()
                .ok()
                .filter(|v| *v <= 4096)
                .ok_or_else(|| invalid("contact must be in 0..=4096")),
            _ => Err(invalid("expected at most one contact")),
        }
    };
    match cmd.as_str() {
        "--material" => service::serve(),
        "seams" => counter(&tail),
        "loss" | "both" => {
            experiment(&cmd, number(256)?);
            Ok(())
        }
        "fork" => {
            isolate(number(416)?);
            Ok(())
        }
        _ if !tail.is_empty() => Err(invalid(HELP)),
        "first" | "relay" | "balanced" | "rest" => {
            experiment(&cmd, 4096);
            Ok(())
        }
        "crossings" => service::crossings::report(true),
        "crossings_local" => service::crossings::report(false),
        "services" => service::audit(true),
        "load" => service::returned::report(true),
        "load_local" => service::returned::report(false),
        "survey" => service::returned::survey(),
        "local" => service::audit(false),
        "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(invalid(HELP)),
    }
}
