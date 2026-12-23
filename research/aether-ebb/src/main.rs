#![forbid(unsafe_code)]
use aether_ebb::{
    mill,
    preparation::{fork, pair, waves},
    Cascade, Field, Join, Meter, Result, Standby, Stroke,
};
use std::io::{self, BufRead, Write};

fn number(s: &str) -> Result<f64> {
    s.parse().map_err(|_| "number required")
}
fn line(out: &mut impl Write, text: &str) -> Result<()> {
    writeln!(out, "{text}")
        .and_then(|_| out.flush())
        .map_err(|_| "output failed")
}
// The final displacement can be measured outside. No readout drives
// the motion. Zero displacement supplies no completion message.
fn turn(u: Field, g: f64, out: &mut impl Write) -> Result<()> {
    let y = mill(u, g, |_| {})?;
    display(y.work, out)
}
fn display(work: f64, out: &mut impl Write) -> Result<()> {
    if work > 0. {
        line(out, &work.to_string())?;
    }
    Ok(())
}
fn run() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut out = io::stdout().lock();
    let mut meter = Meter::default();
    let u = match args.first().map(String::as_str) {
        Some("sense") if args.len() == 3 => {
            let y = aether_ebb::gauge(fork(number(&args[1])?)?, number(&args[2])?)?;
            return display(y.work, &mut out);
        }
        Some("rough") if args.len() == 2 => {
            for _ in aether_ebb::rough::strokes(number(&args[1])?)? {
                line(&mut out, "W")?;
            }
            return Ok(());
        }
        Some("cascade") if args.len() == 3 => {
            let preparation = match args[1].as_str() {
                "slow" => Cascade::Slow,
                "together" => Cascade::Together,
                "before" => Cascade::Before,
                "after" => Cascade::After,
                _ => return Err("expected slow, together, before or after"),
            };
            let y = preparation.response(number(&args[2])?)?;
            return display(y.work, &mut out);
        }
        Some("pair") if args.len() == 3 => {
            return turn(pair(number(&args[1])?)?, number(&args[2])?, &mut out);
        }
        Some("wave") if args.len() == 3 => {
            let (old, new) = waves(256, number(&args[1])?, number(&args[2])?)?;
            let values = old.iter().zip(new).map(|(a, b)| a + b).collect::<Vec<_>>();
            return turn(
                Field::through(std::f64::consts::TAU, &values)?,
                3.25,
                &mut out,
            );
        }
        Some("press") if args.len()>=5=>{
            let v=args[4..].iter().map(|s|number(s)).collect::<Result<Vec<_>>>()?;
            let u=Field::through(number(&args[3])?,&v)?;
            aether_ebb::press(u,number(&args[1])?,number(&args[2])?,|_|line(&mut out,"W"))?;
            return Ok(());
        }
        Some("mill" | "gauge") if args.len() >= 4 => {
            let v = args[3..]
                .iter()
                .map(|s| number(s))
                .collect::<Result<Vec<_>>>()?;
            if args[0] == "gauge" {
                let y =
                    aether_ebb::gauge(Field::through(number(&args[2])?, &v)?, number(&args[1])?)?;
                return display(y.work, &mut out);
            }
            return turn(
                Field::through(number(&args[2])?, &v)?,
                number(&args[1])?,
                &mut out,
            );
        }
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
        _ => {
            return Err(concat!(
                "ebb listen PERIOD U... | fork BIAS [SHARE TICK WORK pool|spill] | ",
                "standby N|never | mill G PERIOD U... | press G PRICE PERIOD U... | wave SIGN AGE | pair GAP G | ",
                "cascade PROFILE G | rough PRICE | gauge SPAN PERIOD U... | sense BIAS SPAN"
            ))
        }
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
