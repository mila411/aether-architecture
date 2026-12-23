#![forbid(unsafe_code)]
use aether_landfall::{
    collector::{collect, Feed},
    energy,
    optics::{self, QUESTION, START},
    Draw, Pool, Radiance, NORMAL,
};
use std::{
    env,
    io::{self, BufRead, Read},
    process::ExitCode,
};

const USAGE: &str =
    "landfall demo | launch +/- | five | live SEED [first|turn PRICE] | inherit +/- FEED PRICE | spray born|apart [PRICE] | meet | report PRICE | serve | pour +/- | mix|drift SEED OPPORTUNITIES";

fn input() -> Result<String, &'static str> {
    let mut text = String::new();
    io::stdin()
        .take(65537)
        .read_to_string(&mut text)
        .map_err(|_| "cannot read light")?;
    if text.len() > 65536 {
        return Err("input too long");
    }
    Ok(text)
}

fn waves() -> Result<Vec<f64>, &'static str> {
    let v: Vec<f64> = input()?
        .split_whitespace()
        .map(|s| s.parse())
        .collect::<Result<_, _>>()
        .map_err(|_| "expected signed light")?;
    if !(4..=512).contains(&v.len()) || !energy(&v).is_finite() {
        return Err("expected 4 to 512 finite fronts");
    }
    Ok(v)
}

fn line(x: &[f64]) {
    println!(
        "{}",
        x.iter().map(f64::to_string).collect::<Vec<_>>().join(" ")
    );
}

fn send(x: [f64; 4]) {
    println!("{} {} {} {}", x[0], x[1], x[2], x[3]);
}

fn demo() {
    let launch = NORMAL.meet(START);
    let spread = optics::spread(NORMAL, launch.light()[0]);
    let restored = optics::transpose(spread).map(|x| NORMAL.meet(x).light()[0]);
    let independent = optics::transpose(optics::unconnected()).map(|x| NORMAL.meet(x).light()[0]);
    for (name, b, weight) in [
        ("first", QUESTION, 1.),
        ("old alone", 0., 1.),
        ("fresh alone", QUESTION, 0.),
        ("together", QUESTION, 1.),
        ("stranger", QUESTION, 1.),
    ] {
        let x = match name {
            "first" => START,
            "stranger" => [b, independent[1], independent[2], independent[3]],
            _ => [
                b,
                weight * restored[1],
                weight * restored[2],
                weight * restored[3],
            ],
        };
        let e = NORMAL.meet(x);
        println!(
            "{name:12} {x:>6?}  acts {}  turns completed {}  leading excursion {:.6}",
            e.acts(),
            e.bodies(),
            e.0[0].turns
        );
    }
    println!("Laboratory preparations. The old light is spread over 16 rays. The stranger is independently supplied.");
}

fn deliver(stroke: i8) {
    match stroke {
        1 => println!("+"),
        -1 => println!("-"),
        _ => {}
    }
}

fn receive(report: Option<f64>) -> Result<(), &'static str> {
    let x = waves()?
        .try_into()
        .map_err(|_| "one meeting takes four fronts")?;
    let e = NORMAL.with_report(report.unwrap_or(0.)).meet(x);
    send(e.light());
    for m in e.0 {
        deliver(if report.is_some() {
            m.completion()
        } else {
            m.stroke()
        });
    }
    Ok(())
}

fn fee(text: &str) -> Result<f64, &'static str> {
    let price: f64 = text.parse().map_err(|_| "bad price")?;
    if !(0.0..=NORMAL.price()).contains(&price) {
        return Err("price outside material range");
    }
    Ok(price)
}

fn run(args: &[String]) -> Result<(), &'static str> {
    match args {
        [cmd] if cmd == "demo" => demo(),
        [cmd] if cmd == "five" => {
            line(&optics::five([4, 0, 1, 3]));
        }
        [cmd, sign] if cmd == "launch" => {
            let s = match sign.as_str() {
                "+" => 1.,
                "-" => -1.,
                _ => return Err("expected + or -"),
            };
            send(optics::launch(s));
        }
        [cmd, seed, extra @ ..] if cmd == "live" => {
            let (second, price) = match extra {
                [] => (false, 0.),
                [port, price] if matches!(port.as_str(), "first" | "turn") => {
                    (port == "turn", fee(price)?)
                }
                _ => return Err(USAGE),
            };
            let law = NORMAL.with_report(price);
            let mut gas = Radiance::new(Vec::new());
            let mut rng = Draw::new(seed.parse().map_err(|_| "bad seed")?);
            // Each line offers more light (possibly none) and one opportunity.
            // There is no change to the law when the next flash arrives.
            for line in io::stdin().lock().lines() {
                let line = line.map_err(|_| "cannot read fronts")?;
                for token in line.split_whitespace() {
                    let v: f64 = token.parse().map_err(|_| "expected signed light")?;
                    if gas.light().len() >= 512 || !(energy(gas.light()) + v * v).is_finite() {
                        return Err("expected at most 512 finite fronts");
                    }
                    gas.admit(v);
                }
                if let Some((_, e)) = gas.stir(law, &mut rng)? {
                    for m in e.0 {
                        deliver(if second { m.completion() } else { m.stroke() });
                    }
                }
            }
        }
        [cmd, sign, case, price] if cmd == "inherit" => {
            let sign = match sign.as_str() {
                "+" => 1.,
                "-" => -1.,
                _ => return Err("expected + or -"),
            };
            let feed = Feed::CASES
                .into_iter()
                .find(|s| s.name() == case)
                .ok_or("unknown feed")?;
            line(&collect(sign, fee(price)?, feed).admitted);
        }
        [cmd, past, rest @ ..] if cmd == "spray" && rest.len() <= 1 => {
            let independent = match past.as_str() {
                "born" => false,
                "apart" => true,
                _ => return Err(USAGE),
            };
            let price = rest.first().map(|p| fee(p)).transpose()?.unwrap_or(0.);
            line(&optics::spray(independent, price));
        }
        [cmd] if cmd == "meet" => receive(None)?,
        [cmd, price] if cmd == "report" => {
            receive(Some(fee(price)?))?;
        }
        [cmd] if cmd == "serve" => {
            // A deliberately fragile service. A single positive stroke settles.
            match input()?.trim() {
                "+" => println!("settle"),
                "-" => println!("decline"),
                _ => return Err("expected one paid stroke"),
            }
        }
        [cmd, sign] if cmd == "pour" => {
            let sign = match sign.as_str() {
                "+" => 1.,
                "-" => -1.,
                _ => return Err("expected + or -"),
            };
            let (e, _) = optics::cloud(sign, 0.4, 0.0);
            send(e.light());
        }
        [cmd, seed, n] if cmd == "mix" || cmd == "drift" => {
            let light = waves()?;
            let mut draw = Draw::new(seed.parse().map_err(|_| "bad seed")?);
            let n: usize = n.parse().map_err(|_| "bad opportunity count")?;
            if n > 100000 {
                return Err("at most 100000 opportunities");
            }
            if cmd == "mix" {
                let mut pool = Pool::new(light);
                for _ in 0..n {
                    for act in pool.stir(NORMAL, &mut draw).strokes() {
                        deliver(act);
                    }
                }
            } else {
                let mut fog = Radiance::new(light);
                for _ in 0..n {
                    let Some((_, e)) = fog.stir(NORMAL, &mut draw)? else {
                        break;
                    };
                    for act in e.strokes() {
                        deliver(act);
                    }
                }
            }
        }
        _ => return Err(USAGE),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
