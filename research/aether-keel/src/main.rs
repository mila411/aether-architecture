#![forbid(unsafe_code)]
use aether_keel::{
    bench::{expose, launch, stroke, Circuit},
    fixtures::{apply, ask, prepare, prepare_road, receipt, scale, termination, WEAK},
    mechanics::Stop,
    relay::Delay,
    release::release,
    Result,
};
use std::io::{self, BufRead, Write};

const HELP: &str = "keel twin PREPARATION RATE
keel probe PREPARATION ENERGY | keel listen
keel retry PREPARATION ENERGY    # replay using stdin from ebb standby 1
keel exchange PREPARATION ENERGY # send two energies, await one decision
keel wave PREPARATION RATE
keel stroke ROUTE LENGTH [light]
keel orbit LENGTH LAPS [light]
keel scale LEFT RIGHT LEFT_DISTANCE
keel relay PREPARATION LEFT_DISTANCE MIRROR_SHIFT [HALF_SPAN MASS] [light]
PREPARATION = toward | away | drift | aligned
ROUTE = free | scheduled | ghost | clamped | diverted | absorbed";

fn number(s: &str) -> Result<f64> {
    s.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.)
        .ok_or("expected a positive finite number")
}
fn rate(s: &str) -> Result<usize> {
    s.parse().map_err(|_| "expected an integer sample rate")
}

fn listen(mut input: impl BufRead, mut out: impl Write) -> Result<()> {
    let mut line = String::new();
    loop {
        line.clear();
        if input.read_line(&mut line).map_err(|_| "input failed")? == 0 {
            return Ok(());
        }
        let mut fields = line.split_whitespace();
        let (Some(a), Some(b), None) = (fields.next(), fields.next(), fields.next()) else {
            return Err("expected sent and returned energy");
        };
        let tag = receipt(number(a)?, number(b)?)?;
        writeln!(out, "{tag}")
            .and_then(|()| out.flush())
            .map_err(|_| "output failed")?;
    }
}

fn run(args: &[&str]) -> Result<()> {
    match args {
        ["--help"] => println!("{HELP}"),
        ["twin", name, n] => {
            expose(prepare(name)?, rate(n)?, |[a, r, b, s]| {
                println!("{a} {r} {b} {s}")
            })?;
        }
        ["probe", name, e] => {
            let energy = number(e)?;
            let (_, x) = ask(name, energy)?;
            println!("{energy} {}", x.turn.outgoing.ok_or("lost light")?.energy)
        }
        ["listen"] => return listen(io::stdin().lock(), io::stdout().lock()),
        [mode @ ("retry" | "exchange"), name, e] => {
            let energy = number(e)?;
            let (history, read) = ask(name, energy)?;
            if *mode == "exchange" {
                println!(
                    "{energy} {}",
                    read.turn.outgoing.ok_or("lost light")?.energy
                );
                io::stdout().flush().map_err(|_| "output failed")?;
            }
            let mut lines = io::stdin().lock().lines();
            let Some(cmd) = lines.next() else {
                return Ok(());
            };
            let result = apply(read.after, &cmd.map_err(|_| "command failed")?)?;
            let prior = history.events(Stop::Die).count();
            let probe = read.record.events(Stop::Die).count();
            println!(
                "prior={prior} probe={probe} copy={} tail={} total={} extra_cost={:.12}",
                result.during_copy,
                result.during_tail,
                prior + probe + result.during_copy + result.during_tail,
                result.cost
            );
        }
        ["wave", name, n] => {
            let (mut road, _) = prepare_road(name, 128, 0.)?;
            road.end.mass = 1. / 64.;
            road.energy = 0.;
            release(road, rate(n)?, |[x, y]| println!("{x} {y}"))?;
        }
        ["stroke", route, l] | ["stroke", route, l, "light"] => {
            let road = stroke(number(l)?);
            let v = launch(road, termination(route)?, 1.5)?;
            if args.len() == 4 {
                println!(
                    "{} {} {}",
                    road.energy,
                    v.reflected.energy,
                    v.escaped.map_or(0., |x| x.energy)
                );
            } else {
                println!(
                    "return={:.12} gap={:.12} separation={:.12} strokes={}",
                    v.outbound + v.inbound,
                    v.before.rig.gap(),
                    v.before.length(),
                    v.record.events(Stop::Die).count()
                );
                for e in v.record.contacts {
                    println!("{:?} {:.12} {:.12}", e.kind, e.at, e.loss)
                }
            }
        }
        ["orbit", length, count] | ["orbit", length, count, "light"] => {
            let laps = count
                .parse::<usize>()
                .ok()
                .filter(|k| (1..=32).contains(k))
                .ok_or("expected a lap count between 1 and 32")?;
            let (mut state, _) = Circuit::start(stroke(number(length)?))?;
            for i in 1..=laps {
                let lap = state.lap()?;
                if args.len() == 4 {
                    println!(
                        "{} {} {}",
                        state.section().energy,
                        lap.back.energy,
                        lap.next.section().energy
                    );
                } else {
                    println!(
                        "lap={i} period={:.12} span={:.12} outgoing={:.12} strokes={}",
                        lap.record.duration,
                        lap.next.section().length(),
                        lap.next.section().energy,
                        lap.record.events(Stop::Die).count()
                    );
                }
                state = lap.next;
            }
        }
        ["relay", name, d, shift, opts @ ..] => {
            let z = shift
                .parse::<f64>()
                .map_err(|_| "expected a mirror shift")?;
            let (optical, params) = match opts.strip_suffix(&["light"]) {
                Some(p) => (true, p),
                None => (false, opts),
            };
            let (span, m) = match params {
                [] => (2., 0.5),
                [length, mass] => (number(length)?, number(mass)?),
                _ => return Err(HELP),
            };
            let mut q = Delay::centred(span, z, WEAK);
            for end in &mut q.ends {
                end.mass = m;
            }
            let read = q.launch(scale(name, name, number(d)?)?)?;
            let [l, r] = read.output.map(|p| p.energy);
            if optical {
                println!("{l} {r}");
            } else {
                let [a, b] = read.deposits;
                let [u, v] = read.arrivals;
                println!("write_left={a:.12} write_right={b:.12} x={:.12} v={} read_left={u:.12} read_right={v:.12} left={l} right={r} price={}",
                    read.after_write.x,read.after_write.v,read.price);
            }
        }
        ["scale", l, r, d] => {
            let b = scale(l, r, number(d)?)?.compare()?;
            println!("{} {}", b.reader.x, b.reader.v)
        }
        _ => return Err(HELP),
    }
    Ok(())
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
