#![forbid(unsafe_code)]
mod exchange;
mod wire;

use aether_span::{bench::*, readout::*, twins::*};
use std::io::{self, Write};

fn emit(input: Input) -> io::Result<()> {
    writeln!(io::stdout().lock(), "{}", wire::encode(input))
}
fn read(diameter: bool) -> io::Result<()> {
    let mut stream = io::stdin().lock();
    let mut output = io::stdout().lock();
    while let Some(line) = wire::line(&mut stream)? {
        let input = wire::decode(&line)?;
        let (d, w) = match input.now.map_or(Reading::Unresolved, Mark::read) {
            Reading::Absent => ("absent".to_string(), "-".to_string()),
            Reading::Unresolved => ("unresolved".to_string(), "-".to_string()),
            Reading::Present(s) => (
                format!(
                    "{:.6}",
                    if diameter {
                        2. * s.distance
                    } else {
                        s.distance
                    }
                ),
                format!("{:.6}", s.width),
            ),
        };
        writeln!(output, "{d} {w} {}", input.reply())?
    }
    Ok(())
}

fn demo() {
    let grid = holdout();
    for id in [3, 71] {
        println!("Launch {id}    D/M    W/M   read D  read W   actual  answer");
        let mut former: Option<Shape> = None;
        for v in survey(grid[id]).visits {
            let fmt = |s: Option<Shape>| {
                s.map(|a| format!("{:>7.3}{:>7.3}", a.distance, a.width))
                    .unwrap_or_else(|| "      -      -".into())
            };
            let seen = match v.read() {
                Reading::Present(y) => Some(y),
                _ => None,
            };
            let truth = former
                .zip(v.physical)
                .map(|(a, b)| wire::code(a.changes(b)))
                .unwrap_or_else(|| "??".into());
            println!(
                "step {:4} {}  {}      {truth}      {}",
                v.t,
                fmt(v.physical),
                fmt(seen),
                v.contact.input.reply()
            );
            former = v.physical;
        }
    }
}

fn run() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["demo"] => demo(),
        [kind @ ("marks" | "ends"), n] => {
            let grid = holdout();
            let w = n
                .parse::<usize>()
                .ok()
                .and_then(|j| grid.get(j))
                .ok_or_else(|| wire::invalid("expected a launch from 0 through 71"))?;
            if *kind=="marks" {
                for visit in survey(*w).visits {
                    emit(visit.contact.input)?
                }
            } else {
                let mut field=w.paired(*w,true,false,false);
                for _ in 0..w.steps {
                    for v in field.advance() {
                        if v.end==0 { emit(v.contact.input)?; }
                    }
                }
            }
        }
        ["alone", b @ ("0" | "1")] => {
            let s=holdout()[71];
            let mut z=s.paired(s,true,false,false);
            for t in 0..s.steps {
                if t==FORK && *b=="1" { z.turn_other(); }
                for hit in z.advance() {
                    if hit.end==0 { emit(hit.contact.input)?; }
                }
            }
        }
        ["fork", b @ ("0" | "1")] => {
            for m in twin_inputs(&history(false), usize::from(*b == "1")).0 {
                emit(m)?
            }
        }
        ["processes"] => return exchange::run(true),
        ["inline"] => return exchange::run(false),
        ["peer"] => return exchange::peer(),
        ["read"] => return read(false),
        ["diameter"] => return read(true),
        _ => {
            return Err(wire::invalid(
                "usage: span demo | marks 0..71 | ends 0..71 | fork 0|1 | alone 0|1 | read | diameter | processes | inline",
            ))
        }
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        if e.kind() != io::ErrorKind::BrokenPipe {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
}
