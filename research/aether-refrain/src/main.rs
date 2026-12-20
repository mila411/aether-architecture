#![forbid(unsafe_code)]
//! Optical sources, medium, calorimeter and eye can all run in separate processes.
mod lab;
mod source;

use aether_refrain::{Eye, Light, Medium, Relay, Tandem};
use source::{Setup, EXAMPLES};
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, Read, Write};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "refrain expose single|opposed|aligned|faint   emit an optical example
refrain interval GAP [invert]                emit two flashes in a fixed exposure
refrain beam BITS                            emit a binary beam and darkness
refrain train [reverse]                      emit all 256 words without gaps
refrain pass [--from FILE] [--save NEW] [--power]
        Read two signed amplitudes per line. Write both exits or only Y energy.
refrain tandem FIRST SECOND [--field]        connect Y to X, report final Y energy or signed field
refrain handoff FROM ENERGY REFERENCE_SHARE  emit both incident fields for a cold sample
refrain relay HOPS                           pass an exposure on as light, once or more
refrain eye [tandem|student]                 convert energies into a flash record
refrain lab scan|words|controls|echoes|wear|splits|transfer|lineage|phase|arrivals|ledger|intervals|budget

A pass starts cold unless given a checkpoint. --save never replaces a file.
Light and energy cross standard input and output. Each line advances time by one contact.";

fn load(path: &str) -> Result<Medium> {
    let mut text = String::new();
    File::open(path)?
        .take(1_000_001)
        .read_to_string(&mut text)?;
    if text.len() > 1_000_000 {
        return Err("checkpoint too long".into());
    }
    Ok(Medium::restore(&text)?)
}

fn lights(mut receive: impl FnMut(Light) -> Result<()>) -> Result<()> {
    for (i, line) in io::stdin().lock().lines().enumerate() {
        let line = line?;
        let mut tokens = line.split_ascii_whitespace();
        let mut value = || tokens.next().and_then(|s| s.parse::<f64>().ok());
        let (Some(x), Some(y), None) = (value(), value(), tokens.next()) else {
            return Err(format!("expected two amplitudes on line {}", i + 1).into());
        };
        receive(Light { x, y })?;
    }
    Ok(())
}

fn run_pass(args: &[String], out: &mut impl Write) -> Result<()> {
    let mut from = None;
    let mut save = None;
    let mut power = false;
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--from" if from.is_none() => {
                from = Some(args.next().ok_or("missing input checkpoint")?)
            }
            "--save" if save.is_none() => save = Some(args.next().ok_or("missing new checkpoint")?),
            "--power" if !power => power = true,
            _ => return Err(USAGE.into()),
        }
    }
    let mut m = match from {
        Some(path) => load(path)?,
        None => Medium::new(Setup::selected().material)?,
    };
    lights(|u| {
        let wave = m.step(u)?.light;
        if power {
            writeln!(out, "{:e}", wave.y.powi(2))?;
        } else {
            writeln!(out, "{:e} {:e}", wave.x, wave.y)?;
        }
        Ok(())
    })?;
    out.flush()?;
    if let Some(path) = save {
        File::create_new(path)?.write_all(m.snapshot().as_bytes())?;
    }
    Ok(())
}

fn emit(mut relay: Relay, out: &mut impl Write) -> Result<()> {
    for _ in 0..source::HANDOFF {
        let u = relay.step().arrival;
        writeln!(out, "{:e} {:e}", u.x, u.y)?;
    }
    Ok(())
}

// In between the first and last streams, each medium starts cold and
// receives only the arrivals of the previous pair of optical paths.
fn relay(hops: std::num::NonZeroU16, out: &mut impl Write) -> Result<()> {
    let cold = || Medium::new(Setup::selected().material);
    let transfer = |m| Relay::new(m, source::FROZEN_ENERGY, source::FROZEN_SHARE);
    let mut old = cold()?;
    lights(|u| {
        old.step(u)?;
        Ok(())
    })?;
    for _ in 1..hops.get() {
        let mut path = transfer(old)?;
        old = cold()?;
        for _ in 0..source::HANDOFF {
            old.step(path.step().arrival)?;
        }
    }
    emit(transfer(old)?, out)
}

fn dispatch(args: &[String]) -> Result<()> {
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let tail = args.get(1..).unwrap_or_default();
    if cmd == "lab" {
        return lab::run(tail);
    }
    let mut out = io::stdout().lock();
    match (cmd, tail) {
        ("--help" | "help", []) => writeln!(out, "{USAGE}")?,
        ("expose", [name]) => {
            let e = EXAMPLES
                .into_iter()
                .find(|ex| ex.name() == name)
                .ok_or("unknown optical example")?;
            for u in source::exposure(e.pulses(Setup::selected()), source::GAP, source::WAIT) {
                writeln!(out, "{:e} {:e}", u.x, u.y)?;
            }
        }
        ("interval", [gap, opts @ ..]) => {
            let invert = match opts {
                [] => false,
                [flag] if flag == "invert" => true,
                _ => return Err(USAGE.into()),
            };
            for u in source::interval(gap.parse()?, invert)? {
                writeln!(out, "{:e} {:e}", u.x, u.y)?;
            }
        }
        ("train", opts) => {
            let reverse = match opts {
                [] => false,
                [flag] if flag == "reverse" => true,
                _ => return Err(USAGE.into()),
            };
            for u in source::train(reverse) {
                writeln!(out, "{:e} 0", u.x)?;
            }
        }
        ("beam", [word]) => {
            if word.is_empty() || !word.bytes().all(|b| b == b'0' || b == b'1') {
                return Err("beam requires a nonempty binary word".into());
            }
            for k in 0..(word.len() + 56).max(source::SAMPLES) {
                let u = source::sample(word, k, source::LEVEL);
                writeln!(out, "{:e} 0", u.x)?;
            }
        }
        ("pass", opts) => run_pass(opts, &mut out)?,
        ("tandem", [first, second, opts @ ..]) => {
            let field = match opts {
                [] => false,
                [flag] if flag == "--field" => true,
                _ => return Err(USAGE.into()),
            };
            let mut t = Tandem::new(load(first)?, load(second)?);
            lights(|u| {
                let y = t.step(u)?.second.y;
                writeln!(out, "{:e}", if field { y } else { y.powi(2) })?;
                Ok(())
            })?;
        }
        ("handoff", [path, energy, share]) => {
            emit(
                Relay::new(load(path)?, energy.parse()?, share.parse()?)?,
                &mut out,
            )?;
        }
        ("relay", [hops]) => relay(hops.parse()?, &mut out)?,
        ("eye", opts) => {
            let eye = Eye::new(match opts {
                [] => source::EYE,
                [a] if a == "tandem" => source::SECOND_EYE,
                [a] if a == "student" => source::STUDENT_EYE,
                _ => return Err(USAGE.into()),
            })?;
            for line in io::stdin().lock().lines() {
                let energy = line?.trim().parse()?;
                write!(out, "{}", u8::from(eye.sees(energy)?))?;
            }
            writeln!(out)?;
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() {
    if let Err(err) = dispatch(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("refrain: {err}");
        std::process::exit(1);
    }
}
