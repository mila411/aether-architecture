#![forbid(unsafe_code)]
use aether_bellows::{
    optics::{brighter, opposed},
    press::{deliver, listen, point, press, E},
    trio::{collide, fixture, serial},
    Result,
};
use std::io::{self, BufRead, Write};

const HELP: &str = "usage: bellows <command>
  order <gap> <drift> | ring <gap> <half-speed> | read <bin>
  light <gap> <zeta> <depth> | press <gap> <zeta> <depth>
  spacing <gap> <zeta> <depth>
  exchange <gap> <zeta> <depth> <path> | listen
  three <rear-stiffness> <lead> | serial <front|back>
  orbit <length> <force> <duration>";

fn number(s: &str) -> Result<f64> {
    s.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or("expected a finite number")
}

fn reader(tag: impl Fn([f64; 2]) -> Result<&'static str>) -> Result<()> {
    for line in io::stdin().lock().lines() {
        let x = line.map_err(|_| "cannot read light")?;
        let mut it = x.split_whitespace();
        let [Some(l), Some(r), None] = [it.next(), it.next(), it.next()] else {
            return Err("expected only left and right energies");
        };
        println!("{}", tag([number(l)?, number(r)?])?);
    }
    Ok(())
}

fn output([l, r]: [f64; 2]) {
    println!("{l} {r}");
}

fn run(args: &[&str]) -> Result<()> {
    match args {
        ["order" | "ring", gap, v] => {
            let mut r = point().bind(
                std::f64::consts::PI / point().period(E),
                0.,
                Default::default(),
            )?;
            let speed = number(v)?;
            let internal = args[0] == "ring";
            if !internal {
                r.drift = speed;
            }
            let t = r.period(E);
            let pair = opposed(E, number(gap)? * r.c * t);
            let x = if internal {
                r.ringing(speed, pair, t / 512.)?
            } else {
                r.expose(pair, t / 512., |_| {})?
            };
            output(x.outgoing);
        }
        ["read", bin] => {
            let b = number(bin)?;
            if b <= 0. {
                return Err("expected a positive bin");
            }
            return reader(|light| brighter(light, b));
        }
        ["listen"] => return reader(listen),
        ["light" | "press", gap, z, depth] | ["exchange", gap, z, depth, _] => {
            let p = deliver(number(gap)?, number(z)?, number(depth)?, 256)?;
            let x = p.first;
            if args[0] == "press" {
                println!("release={:.12e} peak={:.12e} work_at_release={:.12e} work_at_cut={:.12e} loss={:.12e}",
                  x.release.t,x.peak,x.release.ledger.work,x.end.ledger.work,x.end.ledger.loss);
                return Ok(());
            }
            let path = if args.len() == 5 {
                number(args[4])?
            } else {
                1.
            };
            if !(0.25..=4.).contains(&path) {
                return Err("expected a path from 0.25 to 4");
            }
            output(x.outgoing);
            if args[0] == "exchange" {
                io::stdout().flush().map_err(|_| "cannot emit light")?;
                if let Some(line) = io::stdin().lock().lines().next() {
                    let decision = line.map_err(|_| "cannot read decision")?;
                    let tail = p.finish_at(decision.trim(), path)?;
                    println!(
                        "first={} extra={} cost={} loss={} de={} dp={}",
                        x.end.ledger.work,
                        tail.ledger.work,
                        tail.cost,
                        tail.ledger.loss,
                        tail.ledger.max_de,
                        tail.ledger.max_dp
                    );
                }
            }
        }
        ["spacing", gap, z, depth] => {
            // Compare the entire preparation sweep on the same eight-tau cut.
            let g = number(gap)?;
            if g.abs() > 4. {
                return Err("expected a spacing from -4 to 4");
            }
            let solid = press(number(z)?, number(depth)?)?;
            let tau = solid.period(E);
            let pair = opposed(E, g * solid.c * tau);
            let x = solid.follow(pair, tau / 256., Some(8. * tau), |_| {})?;
            println!(
                "peak={} work_at_release={} work_at_cut={} loss={}",
                x.peak, x.release.ledger.work, x.end.ledger.work, x.end.ledger.loss
            );
        }
        ["orbit", length, force, time] => {
            let c = aether_bellows::anvil::Circuit {
                solid: Default::default(),
                end_mass: 1.,
                c: 4.,
                force: number(force)?,
            };
            let (start, cost) = c.launch(number(length)?, 0.72)?;
            // Use the extended run's grid even when the observer stops early.
            let mut previous = None;
            let mut strokes = Vec::new();
            let journey = c.travel(start, true, number(time)?, 1. / 32768., |x| {
                if let Some(p) = previous {
                    if let Some(t) = x.contact.began_after(p, c.solid.load.depth) {
                        strokes.push(t);
                    }
                }
                previous = Some(x.contact);
            })?;
            let bound = c.reach(journey.end)?;
            for x in &journey.returns {
                println!(
                    "arrival={} energy={} work_so_far={}",
                    x.contact.t, x.energy, x.contact.ledger.work
                );
            }
            for t in strokes {
                println!("power_start={t}");
            }
            println!(
                "cost={} contacts={} deliveries={} work={} loss={} ray={} residual={} no_more_contact={}",
                cost,
                journey.report.contacts,
                journey.report.deliveries,
                journey.end.contact.ledger.work,
                journey.end.contact.ledger.loss,
                journey.end.energy,
                journey.end.contact.ledger.max_de,
                bound.excluded
            );
        }
        ["three", k, gap] => {
            let mut a = fixture();
            a.rear = number(k)?;
            let r = collide(a, number(gap)?, 1. / 8192.)?;
            let [s, h, d] = r.end.bodies;
            println!(
                "seat={} hammer={} die={} joint={} peak={} work={}",
                s.v, h.v, d.v, r.report.joint_duration, r.report.peak, r.end.ledger.work
            );
        }
        ["serial", first @ ("front" | "back")] => {
            let x = serial(*first == "front", true, 1. / 8192.)?;
            println!("order={} work={} speeds={:?}", x.path, x.work, x.v);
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
