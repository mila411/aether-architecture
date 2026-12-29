#![forbid(unsafe_code)]
//! Only a contact can put a word on the pipe. The bench can terminate
//! a finite run, but neither a date nor a silence generates a word.
use aether_witness::{
    bench::{nominal, History, Road},
    Carriage, Flyback, LampEnd, Load, Pointer, Rub, Shape,
};
use std::{
    env,
    io::{self, BufRead, Write},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str =
    "witness wire live|once|late|bare UNTIL [N] [solo|twin|halves|off|narrow|slide|parked|return|rub] | witness read
witness bench live|once|late|bare UNTIL [N] [FRICTION]
UNTIL = 1..48. N = 8..384 by eights (default 64). Friction = 0..16 (default 1).";

fn read(mut input: impl BufRead, mut out: impl Write) -> Result<()> {
    loop {
        // Both lines have a strict, finite length. A truncated impact
        // or an end of file must never become a positive report.
        let mut word = [0; 5];
        if input.fill_buf()?.is_empty() {
            return Ok(());
        }
        input.read_exact(&mut word[..4])?;
        if &word[..4] == b"LIP\n" {
            writeln!(out, "PRESS")?;
            out.flush()?
        } else if &word[..4] == b"ROOF" {
            input.read_exact(&mut word[4..])?;
            if word[4] != b'\n' {
                return Err("bad contact".into());
            }
        } else {
            return Err("bad contact".into());
        }
    }
}
fn run(args: &[String]) -> Result<()> {
    if args == ["read"] {
        return read(io::stdin().lock(), io::stdout().lock());
    }
    if !(3..=5).contains(&args.len()) {
        return Err(USAGE.into());
    }
    let past = History::parse(&args[1])?;
    let until = args[2].parse::<usize>()?;
    let n = args.get(3).map_or(Ok(64), |s| s.parse::<usize>())?;
    if !(1..=48).contains(&until) || !(8..=384).contains(&n) || n % 8 != 0 {
        return Err(USAGE.into());
    }
    let mut s = nominal(n);
    if args[0] == "bench" {
        let mut road = Road::new(s, past)?;
        let mut hand = LampEnd::new(
            road.lab.world().lamp(),
            Rub::new(args.get(4).map_or(Ok(1.), |x| x.parse())?)?,
        );
        let mut heat = aether_harp::Sum::default();
        println!("section,R,T,x_R,v_R,x_T,v_T,heat,axial");
        for k in 1..=until * n {
            heat.add(hand.step(&road.step()?, n)?.heat);
            let w = hand.wheels;
            let [r, t] = hand.load.hands.map(|u| u.motion);
            println!(
                "{k},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
                w.reference,
                w.moving,
                r.x,
                r.v,
                t.x,
                t.v,
                heat.get(),
                w.axial
            );
        }
        road.lab.audit();
        return Ok(());
    }
    if args[0] != "wire" {
        return Err(USAGE.into());
    }
    let mut g = Shape::calibrated();
    match args.get(4).map_or("solo", String::as_str) {
        "solo" => (),
        "return" | "rub" => {
            return run_wire(
                Road::new(s, past)?,
                Flyback::new(if args[4] == "rub" { 1. } else { 0. }, false)?,
                1,
                until,
                n,
            )
        }
        "twin" => g.copies = 2,
        "halves" => {
            g.copies = 2;
            g.mass *= 0.5;
            g.stiffness *= 0.5;
            g.reference *= 0.5;
            g.drive *= 0.5;
        }
        "slide" | "parked" => {
            return run_wire(
                Road::new(s, past)?,
                Carriage::calibrated(args[4] == "slide", false),
                1,
                until,
                n,
            )
        }
        "off" => {
            g.drive = 0.;
            g.reference = 0.
        }
        "narrow" => s.gap = Some((0.012, 0.002)),
        _ => return Err(USAGE.into()),
    }
    run_wire(Road::new(s, past)?, Pointer::new(g)?, g.copies, until, n)
}
fn run_wire(mut road: Road, load: impl Load, copies: u8, until: usize, n: usize) -> Result<()> {
    let mut pointer = LampEnd::new(road.lab.world().lamp(), load);
    let mut out = io::stdout().lock();
    for _ in 0..until * n {
        if let Some(hit) = pointer.step(&road.step()?, n)?.impact {
            if hit.heat > 0. {
                for _ in 0..copies {
                    writeln!(out, "{}", hit.at.word())?
                }
                out.flush()?;
            }
        }
    }
    road.lab.audit();
    Ok(())
}
fn main() {
    if let Err(e) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(2)
    }
}
