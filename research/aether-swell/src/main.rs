#![forbid(unsafe_code)]
use aether_swell::{
    crossing::{Crossing, Load, Passage},
    ellipse::{Arm, Orbit},
    enclosure::{prove, Region, SCALE},
    fork::{self, Origin},
    interface::{presence, turns, Reader},
    loop_line::Loop,
    melt::{Fluid, Transport},
    rack::{Beam, Rack, Track},
    resonator::{self, Port},
    shaft::{Motor, Route},
    tap::{Tap, Train},
    Result,
};
use std::{
    f64::consts::TAU,
    io::{self, BufRead, Write},
    str::FromStr,
};

const HELP:&str=concat!(
    "swell wave one|two C | presence | ring one|two C AGE\n",
    "swell steer one|two ETA LENGTH empty|filled AGE | read order\n",
    "swell sense calibrated|quartic|mixed|proportional one|two C FRACTION TAU PHASE AGE | read order|contrast\n",
    "swell fork single|split|pair|reversed DISTANCE TIME | lobes N\n",
    "swell crossing K LENGTH OVERLAP SHARE | shaft ROUTE Z LENGTH OVERLAP SHARE AGE\n",
    "swell prove REGION | work ROUTE REGION\n",
    "swell rack teeth|gap|linear|uniform|free early|late|sum|rss SEPARATION\n",
    "swell melt linear|pairs WORD\n",
    "ROUTE = coupled, locked, diverted. REGION = nominal, box, weak, heavy, long."
);

fn number<T: FromStr>(v: &str) -> Result<T> {
    v.parse().map_err(|_| "invalid number")
}
fn route(v: &str) -> Result<Route> {
    match v {
        "coupled" => Ok(Route::Coupled),
        "diverted" => Ok(Route::Diverted),
        "locked" => Ok(Route::Locked),
        _ => Err("invalid route"),
    }
}
fn region(v: &str) -> Result<Region> {
    match v {
        "nominal" => Ok(Region::Nominal),
        "box" => Ok(Region::Box),
        "weak" => Ok(Region::Weak),
        "heavy" => Ok(Region::Heavy),
        "long" => Ok(Region::Long),
        _ => Err("invalid region"),
    }
}
fn send(s: &str) -> Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{s}")
        .and_then(|_| out.flush())
        .map_err(|_| "write failed")
}
fn receive(mut f: impl FnMut(&str) -> Result<()>) -> Result<()> {
    for x in io::stdin().lock().lines() {
        let text = x.map_err(|_| "read failed")?;
        f(text.trim())?;
    }
    Ok(())
}
fn passage(p: Passage) -> String {
    match p {
        Passage::Reached(t) => format!("{t:.12}"),
        Passage::Short => "short".into(),
        Passage::Boundary => "boundary".into(),
    }
}
fn run(args: &[&str]) -> Result<()> {
    match args {
        [] | ["--help"] => send(HELP),
        ["wave", shape, c] => {
            let waves = Loop::new(3)?;
            for i in 0..=192 {
                let t = TAU * f64::from(i) / 64.;
                let f = waves.at(shape.parse()?, number(c)?, t)?;
                send(&format!("{:.12}", f.velocity))?;
            }
            Ok(())
        }
        ["presence"] => receive(|line| send(&presence(number(line)?)?.to_string())),
        ["ring", shape, c, t] => {
            let z = Loop::new(12)?.at(shape.parse()?, number(c)?, number(t)?)?;
            send("r,l,velocity,acceleration,out_r,out_l")?;
            send(&format!(
                "{},{},{},{},{},{}",
                z.incoming[0],
                z.incoming[1],
                z.velocity,
                z.acceleration,
                z.outgoing[0],
                z.outgoing[1]
            ))
        }
        ["steer", shape, eta, length, arm, age] => {
            let arm = match *arm {
                "empty" => Arm::Empty,
                "filled" => Arm::Filled,
                _ => return Err("invalid arm"),
            };
            let world = Orbit::new(shape.parse()?, number(eta)?, number(length)?, arm)?;
            let [l, r] = world.at(number(age)?)?.outputs();
            send(&format!("{l} {r}"))
        }
        ["sense", tap, shape, c, f, tau, phase, t] => {
            let kind = match *tap {
                "quartic" => Tap::Quartic,
                "mixed" => Tap::Mixed,
                "calibrated" => Tap::Calibrated,
                "proportional" => Tap::Proportional,
                _ => return Err("unknown tap"),
            };
            let train = Train::new(shape.parse()?, number(c)?, kind, number(f)?, number(tau)?)?;
            let [l, r] = train.cold(number(phase)?, number(t)?)?.rates;
            send(&format!("{l} {r}"))
        }
        ["read", how] => {
            let eye = match *how {
                "order" => Reader::Order,
                "contrast" => Reader::Contrast,
                _ => return Err("unknown reader"),
            };
            receive(|line| {
                let pair: Vec<_> = line.split_whitespace().collect();
                let [l, r] = pair.as_slice() else {
                    return Err("expected two powers");
                };
                send(eye.read([number(l)?, number(r)?])?)
            })
        }
        ["fork", kind, d, t] => {
            let k = match *kind {
                "single" => Origin::Single,
                "split" => Origin::Split,
                "pair" => Origin::Independent,
                "reversed" => Origin::Reversed,
                _ => return Err("unknown preparation"),
            };
            let [l, r] = fork::at(k, number(d)?, number(t)?)?.ports;
            send(&format!("{l} {r}"))
        }
        ["lobes", n] => {
            send("port,age,maximum,power")?;
            for port in [Port::Input, Port::Through] {
                for e in resonator::extrema(number(n)?, port)? {
                    send(&format!(
                        "{port:?},{:.12},{},{:.12}",
                        e.age, e.maximum, e.power
                    ))?
                }
            }
            Ok(())
        }
        ["crossing", k, d, p, s] => {
            let x = Crossing::new(number(k)?, number(d)?, number(p)?, number(s)?)?;
            let y = x.lifetime();
            send("first,second,first_pass,second_pass")?;
            send(&format!(
                "{:.12},{:.12},{},{}",
                y.a,
                y.b,
                passage(x.passage(Load::First, 1.)?),
                passage(x.passage(Load::Second, 1.)?)
            ))
        }
        ["shaft", path, z, d, p, s, t] => {
            let x = Motor::new(number(z)?, number(d)?, number(p)?, number(s)?, route(path)?)?;
            let b = x.measure(number(t)?, 4096)?;
            send("first,second,travelling,escaped,diverted,remaining,held,total")?;
            send(&format!(
                "{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                b.first,
                b.second,
                b.travelling,
                b.escaped,
                b.diverted,
                b.remaining,
                b.held,
                b.total()
            ))
        }
        ["prove", box_name] => {
            let c = prove(region(box_name)?, 512)?;
            send("measure,lower,upper,scale")?;
            for (key, r) in [
                ("at_four", c.first_by_four),
                ("first", c.first),
                ("second", c.second),
                ("locked_second", c.locked_second),
            ] {
                send(&format!("{key},{},{},{SCALE}", r.low, r.high))?;
            }
            Ok(())
        }
        ["work", path, box_name] => {
            let result = turns(prove(region(box_name)?, 512)?, route(path)?)?;
            for _ in 0..(result[0] + result[1]) {
                send("W")?
            }
            Ok(())
        }
        ["rack", law, beam, d] => {
            let rack = match *law {
                "teeth" => Rack::Teeth,
                "gap" => Rack::Gap,
                "uniform" => Rack::Uniform,
                "free" => Rack::Free,
                "linear" => Rack::Linear,
                _ => return Err("unknown rack"),
            };
            let beam = match *beam {
                "early" => Beam::Early,
                "late" => Beam::Late,
                "sum" => Beam::Sum,
                "rss" => Beam::RootSumSquares,
                _ => return Err("unknown profile"),
            };
            let y = Track::new(beam, rack, 0.3, 0.54, number(d)?)?.run(32., 12800, |_, _| {})?;
            send("travel,remaining_bound,first,second,maximum_energy_error")?;
            let value = |x: Option<f64>| x.map_or("unseen".into(), |x| format!("{x:.12}"));
            send(&format!(
                "{:.12},{:.6e},{},{},{:.6e}",
                y.last.travel,
                y.rest,
                value(y.first),
                value(y.second),
                y.error
            ))
        }
        ["melt", law, word] => {
            let transport = match *law {
                "linear" => Transport::Linear,
                "pairs" => Transport::Pairs,
                _ => return Err("unknown transport"),
            };
            let mut f = Fluid::prepare(word, transport, 0.25)?;
            send("time,height,cost")?;
            let mut ok = Ok(());
            f.evolve(0.01, 800, |i, r| {
                if i % 20 == 0 && ok.is_ok() {
                    let a = r.snapshot();
                    ok = send(&format!(
                        "{:.2},{:.12},{:.12}",
                        i as f64 * 0.01,
                        a.height,
                        a.entropy_cost
                    ))
                }
            })?;
            ok
        }
        _ => Err(HELP),
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
