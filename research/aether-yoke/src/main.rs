#![forbid(unsafe_code)]
use aether_yoke::{
    blind::{self, Seed},
    cases::{named, CASES},
    order::{self, Load, Source},
    Result, Run,
};
use std::{
    env,
    fmt::Write,
    io::{self, BufRead, Read, Write as _},
    process::ExitCode,
};

const USAGE: &str = "yoke cases
yoke lab CASE N
yoke isolate CONTROL LEFT_SHARE N
yoke wire CASE left|right closure|travel|reply|shaft TICK N
yoke expose plus|minus|fresh|lock blind|pilot|unlit N | yoke read
yoke order PROGRAM N
yoke line PROGRAM N | yoke catch|trip
N is a power of two from 64 to 4096.";

fn number(x: &str) -> Result<usize> {
    x.parse().map_err(|_| "expected an unsigned integer")
}
fn value(t: Option<f64>) -> String {
    t.map_or_else(|| "NA".into(), |x| format!("{x:.10}"))
}

fn lab(r: &Run) {
    println!("side,stroke,closure,travel,energy,return,kept,caught,received,recycled,verdict");
    for (i, p) in r.hands.iter().enumerate() {
        println!(
            "{},{},{},{},{},{},{:.11},{:.11},{:.11},{:.11},{}",
            ["left", "right"][i],
            value(p.stroke),
            value(p.closure),
            value(p.displacement),
            value(p.energy),
            value(p.first_return),
            p.local.shaft,
            p.caught,
            p.local.reply,
            p.recycled,
            match r.verdict(i, 1e-5) {
                Some(true) => "yes",
                Some(false) => "no",
                None => "open",
            }
        );
    }
    let a = r.account;
    println!("angle {:.11}  spring work {:.11}  report work {:.11}  brake {:.11}  spin {:.11}  error {:.3e}",
        r.joint.angle(),a.joint_work[2],a.joint_work[0]+a.joint_work[1],a.brake,a.spin,a.error);
    if let Some(p) = r.at_stroke[0] {
        println!("at the front of the left stroke  spring in {:.11}  left {:.11}  right {:.11}  bearing exchange {:.11}",
            p.incident.iter().sum::<f64>(),p.outgoing[0],p.outgoing[1],p.spring_work());
    }
}

fn stdin(max: u64) -> Result<String> {
    let mut s = String::new();
    io::stdin()
        .lock()
        .take(max + 1)
        .read_to_string(&mut s)
        .map_err(|_| "invalid input")?;
    if s.is_empty() || s.len() as u64 > max {
        return Err("missing or oversized input");
    }
    Ok(s)
}

fn execute() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let words = args.iter().map(|x| x.as_str()).collect::<Vec<_>>();
    match words.as_slice() {
        ["cases"] => {
            println!("rigs   {}", CASES.join(" "));
            println!("separate {}", aether_yoke::isolation::SETUPS.join(" "));
            println!("drives {}", order::PROGRAMS.join(" "));
        }
        ["isolate", key, share, n] => {
            let x = aether_yoke::isolation::experiment(
                key,
                share.parse().map_err(|_| "invalid feedback")?,
                number(n)?,
            )?;
            let [l, r] = x.posts.hands;
            let verdict = match x.verdict(1e-5) {
                Some(true) => "yes",
                Some(false) => "no",
                None => "open",
            };
            println!(
                "right closure {}  left stroke {}  verdict {verdict}",
                value(r.closure),
                value(l.stroke)
            );
            println!(
                "kept {:.11}  reserve bound {:.11}  ended at source {:.11}  left cannot close {}",
                l.local.shaft,
                x.reachable(1e-5),
                x.posts.account.terminated,
                x.left_cannot_close(1e-5)
            );
            println!(
                "including both springs {:.11}  first closure excluded {}",
                x.available(),
                x.first_blocked(1e-5)
            );
            println!(
                "right takes {:.11}  left takes {:.11}  spring work at joint {:.11}",
                r.local.reply, l.local.reply, x.posts.account.joint_work[2]
            );
        }
        ["lab", key, n] => lab(&named(key, number(n)?)?.run()?),
        ["wire", key, side, mode, tick, n] => {
            let i = match *side {
                "left" => 0,
                "right" => 1,
                _ => return Err("unknown hand"),
            };
            for letter in named(key, number(n)?)?
                .run()?
                .wire(i, mode, number(tick)?)?
                .chars()
            {
                println!("{letter}");
            }
        }
        ["expose", kind, mode, n] => {
            let seed = Seed::parse(kind)?;
            let tape = blind::prepare(seed, number(n)?)?;
            let r = match *mode {
                "blind" | "pilot" => tape.replay(seed, 1)?,
                "unlit" => tape.unlit(seed, 1)?,
                _ => return Err("unknown reference"),
            };
            print!("{}", blind::encode(&r.teeth, *mode == "pilot"));
        }
        ["read"] => {
            let e = blind::read(&blind::decode(&stdin(8192)?)?)?;
            println!(
                "duration lower bound {:.9}  product upper bound {:.9}",
                e.duration, e.product
            );
            if let Some((z, g)) = e.separated {
                println!("excess flight lower bound {z:.9}  displacement ratio {g:.9}");
            } else {
                println!("flight and division unresolved");
            }
        }
        [verb @ ("line" | "order"), key, n] => {
            let mut tape = String::new();
            let r = order::run(Source::Named(key), number(n)?, |h, v| {
                if *verb == "line" {
                    writeln!(tape, "{h} {v}").unwrap();
                }
            })?;
            if *verb == "line" {
                print!("{tape}");
            } else {
                let p = r.last;
                println!(
                    "arrival {}  work {:.11}  remaining {:.11}  position {:.11}  peak error {:.3e}",
                    value(r.paid_at),
                    p.delivered.held(),
                    p.delivered.waste(),
                    p.delivered.position,
                    r.peak_error
                );
            }
        }
        [verb @ ("catch" | "trip")] => {
            let mut stream = io::stdin().lock();
            let mut count = 0;
            let mut load = Load::default();
            loop {
                let mut line = String::new();
                let bytes = stream
                    .by_ref()
                    .take(129)
                    .read_line(&mut line)
                    .map_err(|_| "invalid input")?;
                if bytes == 0 {
                    break;
                }
                count += 1;
                if bytes > 128 || count > 16384 {
                    return Err("oversized line or stream");
                }
                let (h, v) = line.trim_end().split_once(' ').ok_or("expected a strip")?;
                let parse = |x: &str| x.parse::<f64>().map_err(|_| "invalid strip");
                if load.absorb(parse(h)?, parse(v)?)?.is_some() && *verb == "trip" {
                    println!("W");
                    io::stdout().flush().map_err(|_| "closed receiver")?;
                }
            }
            if count == 0 {
                return Err("empty line");
            }
            if *verb == "trip" {
                return Ok(());
            }
            println!(
                "{} {:.11} {:.11}",
                if load.paid() { "paid" } else { "waiting" },
                load.energy,
                load.position
            );
        }
        [] | ["--help"] => println!("{USAGE}"),
        _ => return Err(USAGE),
    }
    Ok(())
}
fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
