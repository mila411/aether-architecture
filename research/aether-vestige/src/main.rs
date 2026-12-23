#![forbid(unsafe_code)]
use aether_vestige::{
    field::{Bonds, Material, Wiring, World},
    junction::{material, second, Instrument, DRAW, PRICE, SECOND_PRICE},
    launch::Launch,
    reader::{self, Reading},
};
use std::{
    env,
    io::{self, Read, Write},
    process::{Command, ExitCode, Stdio},
};

fn parse(input: &str) -> io::Result<i32> {
    let mut fields = input.split_whitespace();
    let n = fields.next().and_then(|s| s.parse::<i32>().ok());
    match (n, fields.next()) {
        (Some(value), None) => Ok(value),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected one signed integer",
        )),
    }
}

fn fresh(code: i32) -> io::Result<Reading> {
    let mut child = Command::new(env::current_exe()?)
        .arg("hear")
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().expect("piped input");
    let written = writeln!(input, "{code}");
    drop(input);
    let result = child.wait_with_output()?;
    written?;
    if !result.status.success() {
        return Err(io::Error::other("reader failed"));
    }
    match result.stdout.as_slice() {
        b"aligned\n" => Ok(Reading::Aligned),
        b"reversed\n" => Ok(Reading::Reversed),
        b"abstain\n" => Ok(Reading::Abstain),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unknown reader response",
        )),
    }
}

fn subject(wire: Wiring, load: f64, donor: Launch, local: Launch) -> World {
    let mut w = World::dark(
        Bonds::stack(wire),
        Material {
            load,
            ..Material::default()
        },
    );
    donor.column(&mut w);
    local.at(&mut w, 0);
    w
}

fn cases(process: bool) -> io::Result<()> {
    // The bench writes each row immediately. No tape, invocation number
    // or row label is available to an invocation, including the first.
    println!(
        "route,donor,local,t,work,code,reading,accept,spent,waste,any,any_spent,any_waste,hold"
    );
    for sign in [1, -1] {
        let seed = if sign == 1 {
            Launch::twist()
        } else {
            Launch::twist().reflected()
        };
        for (wire, tag, local) in [
            (Wiring::Ring, "ring", sign),
            (Wiring::Advance, "advance", sign),
            (Wiring::Advance, "advance", -sign),
        ] {
            let mut w = subject(
                wire,
                1. / 64.,
                seed,
                if sign == local {
                    seed
                } else {
                    seed.reflected()
                },
            );
            for t in 0..112 {
                let Some(f) = w.port(0) else { continue };
                let code = reader::units(f);
                let r = if process {
                    fresh(code)?
                } else {
                    reader::read(code)
                };
                let accept = u8::from(r.settle());
                let any = u8::from(f.work >= reader::COST);
                let paid = f64::from(accept) * reader::COST;
                let spent = f64::from(any) * reader::COST;
                assert!(paid <= f.work && spent <= f.work);
                println!(
                    "{tag},{sign},{local},{t},{},{code},{},{accept},{paid},{},{any},{spent},{},0",
                    f.work,
                    r.word(),
                    f.work - paid,
                    f.work - spent
                );
            }
        }
    }
    Ok(())
}

fn demo() {
    // Terminal labels and step numbers appear only on the laboratory side.
    // There are no callbacks while the site has no discharge.
    let seed = Launch::twist();
    println!("Only the signed code enters a fresh reader. One charged pulse per line.");
    for (tag, wire, local) in [
        ("return", Wiring::Ring, seed),
        ("other ", Wiring::Advance, seed),
        ("mirror", Wiring::Advance, seed.reflected()),
    ] {
        let mut w = subject(wire, 1. / 64., seed, local);
        for t in 0..48 {
            if let Some(f) = w.port(0) {
                let n = reader::units(f);
                println!("{tag}  slot {t:02}   {n:4}  {}", reader::read(n).word());
            }
        }
    }
}

fn action(refined: bool) {
    // A load that sees no time, count, site or decision by the bench.
    let mut world = subject(
        Wiring::Advance,
        1. / 16.,
        Launch::twist(),
        Launch::twist().reflected(),
    );
    let (g, price, end) = if refined {
        world.material.law.subdivisions = 24;
        (second(24), SECOND_PRICE, 160)
    } else {
        (material(DRAW), PRICE, 512)
    };
    let mut device = Instrument::new(world, g, price);
    for _ in 0..end {
        for (arm, signal) in ["left", "right"].into_iter().zip(device.step()) {
            match signal {
                -1 => println!("{arm} -"),
                1 => println!("{arm} +"),
                _ => {}
            }
        }
    }
}

fn run() -> io::Result<()> {
    let mut args = env::args().skip(1);
    match (args.next().as_deref(), args.next()) {
        (Some("hear"), None) => {
            let mut input = String::new();
            io::stdin().take(65).read_to_string(&mut input)?;
            if input.len() > 64 {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "long input"));
            }
            println!("{}", reader::read(parse(&input)?).word());
        }
        (Some("demo"), None) => demo(),
        (Some("strokes"), None) => action(false),
        (Some("rebuild"), None) => action(true),
        (Some("processes"), None) => cases(true)?,
        (Some("inline"), None) => cases(false)?,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: vestige demo|hear|processes|inline|strokes|rebuild",
            ))
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
