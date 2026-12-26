#![forbid(unsafe_code)]
use aether_reed::{
    contact::Return,
    devices::{named, CASES},
    reader::{Notch, Strip},
    Result, Run,
};
use std::{
    env,
    io::{self, Read},
    process::ExitCode,
};

const USAGE: &str = "reed cases
reed lab CASE N
reed connect FRACTION N
reed hand CASE SIDE TICK N
reed wire CASE SIDE raw|closure|proof|return TICK N
reed window CASE SIDE MARKS N
reed expose CASE SIDE MARKS N | reed read SIDE
reed pressure CASE SIDE MARKS N
SIDE is left or right. N is a power of two from 64 through 4096.";

fn side(s: &str) -> Result<usize> {
    match s {
        "left" => Ok(0),
        "right" => Ok(1),
        _ => Err("expected left or right"),
    }
}
fn number(x: &str) -> Result<usize> {
    x.parse().map_err(|_| "expected an unsigned integer")
}
fn val(x: Option<f64>) -> String {
    x.map_or_else(|| "NA".into(), |a| format!("{a:.10}"))
}

fn lab(r: Run) {
    println!("hand,lamp,stroke,energy_mark,travel_mark,closure,surplus,received_return,fed_back,kept,confirmed");
    for (i, p) in r.catches.iter().enumerate() {
        let last = *r.log[i].last().unwrap();
        println!(
            "{},{:.10},{},{},{},{},{:.10},{:.10},{:.10},{:.10},{}",
            ["left", "right"][i],
            [r.origins.0, r.origins.1][i],
            val(p.own),
            val(p.energy),
            val(p.remote),
            val(p.closed),
            p.caught,
            last.returned,
            p.recycled,
            p.kept,
            val(p.witness(last))
        );
    }
    println!(
        "right_minus_left={} peak_extension={:.10} max_balance_error={:.3e}",
        val(r.lag()),
        r.post.peak_extension,
        r.residual()
    );
}

fn expose(s: Strip) {
    println!("{}", if s.other_first { "other" } else { "echo" });
    for p in s.samples {
        println!(
            "{:.17e},{:.17e},{:.17e},{:.17e}",
            p.guide, p.mass, p.area, p.dose
        )
    }
}

fn read(side: usize) -> Result<()> {
    let mut buf = String::new();
    io::stdin()
        .take(8_000_001)
        .read_to_string(&mut buf)
        .map_err(|_| "invalid strip")?;
    if buf.len() > 8_000_000 {
        return Err("strip too long");
    }
    let mut rows = buf.lines();
    let other_first = match rows.next() {
        Some("other") => true,
        Some("echo") => false,
        _ => return Err("need the first local mark"),
    };
    let mut samples = Vec::new();
    for line in rows {
        let mut fields = line.split(',');
        let mut value = || {
            fields
                .next()
                .and_then(|x| x.parse::<f64>().ok())
                .filter(|x| x.is_finite())
                .ok_or("invalid local position")
        };
        let p = Notch {
            guide: value()?,
            mass: value()?,
            area: value()?,
            dose: value()?,
        };
        if fields.next().is_some() || samples.len() >= 65536 {
            return Err("unexpected column or too many rows");
        }
        samples.push(p)
    }
    let r = Strip {
        samples,
        other_first,
    }
    .read(side)
    .ok_or("unresolved optical interval")?;
    println!(
        "apparent={:.11} incident={:.11} minimum_gain={:.9} maximum_gain={:.9}",
        r.apparent, r.incident, r.min_gain, r.max_gain
    );
    Ok(())
}
fn execute(args: &[&str]) -> Result<()> {
    let run = |name: &str, n: &str| named(name, number(n)?)?.run();
    match args {
        ["--help"] | [] => println!("{USAGE}"),
        ["cases"] => println!("{}", CASES.join(" ")),
        ["lab", id, n] => lab(run(id, n)?),
        ["connect", x, n] => {
            let mut b = named("loop", number(n)?)?;
            b.meter.outlet =
                Return::Shaft(x.parse().map_err(|_| "expected return power fraction")?);
            lab(b.run()?);
        }
        ["wire", id, s, kind, t, n] => {
            for c in run(id, n)?.local(side(s)?, number(t)?)?.wire(kind)?.chars() {
                println!("{c}")
            }
        }
        ["hand", id, s, t, n] => {
            let v = run(id, n)?.local(side(s)?, number(t)?)?;
            println!(
                "{} stroke={} energy={} travel={} echo={} closure={} witness={}",
                v.word()?,
                val(v.stroke),
                val(v.energy),
                val(v.travel),
                val(v.echo),
                val(v.closure),
                val(v.witness)
            );
        }
        ["window", id, s, m, n] => {
            for row in run(id, n)?
                .window(side(s)?, number(m)?)
                .ok_or("incomplete exposure")?
            {
                println!("{}", row.map(|x| format!("{x:.10}")).join(","));
            }
        }
        ["expose", id, s, m, n] => {
            let mut b = named(id, number(n)?)?;
            b.meter.reflect = 0.5;
            expose(
                b.run()?
                    .strip(side(s)?, number(m)?)
                    .ok_or("missing reflected or transmitted mark")?,
            )
        }
        ["read", s] => read(side(s)?)?,
        ["pressure", id, s, m, n] => {
            let b = named(id, number(n)?)?;
            let i = side(s)?;
            let p = b
                .run()?
                .pressure(i, number(m)?)
                .ok_or("need two arrivals and a half split")?;
            let f = p
                .fit(i, b.post.stiffness, b.post.drag)
                .ok_or("pressure fit declined")?;
            println!(
                "linear_drag_assumption drift={:.10} extension={:.10} integral_error={:.3e}",
                f.drift, f.extension, f.mismatch
            );
        }
        _ => return Err(USAGE),
    }
    Ok(())
}
fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match execute(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
