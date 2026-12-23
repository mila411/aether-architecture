#![forbid(unsafe_code)]
use aether_ebb::{preparation::fork, Field, Join, Meter, Result, Standby, Stroke};
use std::io::{self, BufRead, Write};

fn number(s: &str) -> Result<f64> {
    s.parse().map_err(|_| "number required")
}
fn line(out: &mut impl Write, text: &str) -> Result<()> {
    writeln!(out, "{text}")
        .and_then(|_| out.flush())
        .map_err(|_| "output failed")
}
fn run() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut out = io::stdout().lock();
    let mut meter = Meter::default();
    let u =
        match args.first().map(String::as_str) {
            Some("standby") if args.len() == 2 => {
                let after = match args[1].as_str() {
                    "never" => None,
                    n => Some(n.parse().map_err(|_| "invalid timeout")?),
                };
                let mut client = Standby::new(after)?;
                for input in io::stdin().lock().lines() {
                    let stroke = match input.map_err(|_| "input failed")?.as_str() {
                        "T" => Stroke::Tick,
                        "W" => Stroke::Work,
                        _ => return Err("expected T or W"),
                    };
                    line(&mut out, client.receive(stroke))?;
                }
                return Ok(());
            }
            Some("fork") if args.len() == 2 || args.len() == 6 => {
                if args.len() == 6 {
                    meter = Meter {
                        clock_share: number(&args[2])?,
                        tick: number(&args[3])?,
                        work: number(&args[4])?,
                        join: match args[5].as_str() {
                            "pool" => Join::Pool,
                            "spill" => Join::Spill,
                            _ => return Err("expected pool or spill"),
                        },
                    };
                }
                fork(number(&args[1])?)?
            }
            Some("listen") if args.len() >= 3 => {
                let amplitudes = args[2..]
                    .iter()
                    .map(|s| number(s))
                    .collect::<Result<Vec<_>>>()?;
                Field::through(number(&args[1])?, &amplitudes)?
            }
            _ => return Err(
                "ebb listen PERIOD U... | fork BIAS [SHARE TICK WORK pool|spill] | standby N|never",
            ),
        };
    meter.run(u, |pulse| {
        line(
            &mut out,
            match pulse.stroke {
                Stroke::Tick => "T",
                Stroke::Work => "W",
            },
        )
    })?;
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
