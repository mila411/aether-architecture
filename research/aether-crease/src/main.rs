#![forbid(unsafe_code)]
use aether_crease::{
    alias::Reader,
    arms,
    drive::Setup,
    echo::Echo,
    inertia,
    instruments::{audited, history, installation, powers, region},
    proof::{prove, stationary, SCALE},
    Result,
};
use std::{env, process::ExitCode, str::FromStr};
const HELP: &str = "Crease · a path changed by its own light
  crease line HISTORY [matched-fraction]
  crease powers HISTORY matched-fraction
  crease echo HISTORY fraction
  crease inertia HISTORY mass
  crease arms short-drag long-drag          use pinned to lock either end
  crease shaft NAME age
  crease sweep drag storage initial-delay
  crease race moving|fixed                 order at nine tenths of a turn
  crease constant                          test every common fixed delay
  crease prove ROUTE REGION
  crease work ROUTE REGION
HISTORY   one, two, one-two, two-one
ROUTE     shared, twins, pinned, matched, diverted, locked
NAME      a route or swap, direct, soft, stiff, elastic, massive, meter, positive, negative, neutral
REGION    nominal, box, meter, positive, negative, neutral
Proof is defined on the first four routes. Work also handles the last two.
Work emits one W per certified full turn. Race emits shaft names in passing order.";
fn value<T: FromStr>(arg: &str) -> Result<T> {
    arg.parse().map_err(|_| "invalid number")
}
fn drag(arg: &str) -> Result<Option<f64>> {
    if arg == "pinned" {
        Ok(None)
    } else {
        value(arg).map(Some)
    }
}
fn travel(s: Setup, t: f64) -> Result<()> {
    let a = s.run(256)?.at(t)?;
    let [x, y, z] = a.turns;
    let [b, c] = a.delay;
    println!("age,A,B,C,path_B,path_C,drag_work,spring,kinetic,in_flight,remaining,total");
    println!(
        "{t:.8},{x:.10},{y:.10},{z:.10},{b:.10},{c:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
        a.heat,
        a.spring,
        a.kinetic,
        a.inbound + a.outbound,
        a.remaining(),
        a.total()
    );
    Ok(())
}
fn run(args: &[&str]) -> Result<()> {
    match args {
        [] | ["-h" | "--help"] => println!("{HELP}"),
        ["line", h] | ["line", h, _] => {
            let q = value(args.get(2).unwrap_or(&"0.5"))?;
            let table = Reader::new(q, 0.1)?.observe(history(h)?, 16, 512, 128)?;
            println!("profile,launch,arrival,incident,reflection,extension,second_power,net");
            for a in table {
                println!(
                    "{:.6},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                    a.x,
                    a.launch.s,
                    a.arrival,
                    a.launch.amp,
                    a.field,
                    a.energy.extension,
                    a.second_power,
                    a.drive.net()
                )
            }
        }
        ["powers", h, f] => {
            let [a, b] = powers(history(h)?, value(f)?)?;
            println!("{a:.12} {b:.12}");
        }
        ["echo", h, f] => {
            let e = Echo::new(history(h)?, value(f)?, 512)?;
            let v = e.last();
            println!("front,motor,last_delay,energy_error");
            let front = e
                .first_echo()
                .map_or("none".to_string(), |x| format!("{x:.9}"));
            println!(
                "{front},{:.12},{:.9},{:.3e}",
                v.motor,
                v.length,
                v.residual()
            )
        }
        ["inertia", h, m] => {
            let x = inertia::compare(history(h)?, value(m)?, 4096)?;
            println!("peak,rms,balance");
            println!("{:.12},{:.12},{:.3e}", x.peak, x.rms, x.balance)
        }
        ["arms", g, h] => {
            let p = arms::Pair::new(drag(g)?, drag(h)?)?;
            let r = p.observe(32, 4096)?;
            let y = r.last().ok_or("empty measurement")?;
            let [a, b] = p.ends();
            println!("short,long,one_travel,two_travel,heat,tail");
            println!(
                "{a:.9},{b:.9},{:.9},{:.9},{:.9},{:.3e}",
                y.travel[0], y.travel[1], y.heat, y.remaining
            )
        }
        ["shaft", s, t] => travel(Setup::named(s)?, value(t)?)?,
        ["sweep", g, b, d] => travel(
            Setup {
                drag: value(g)?,
                storage: [0., value(b)?],
                delay: value(d)?,
                ..Setup::default()
            },
            64.,
        )?,
        ["race", mode @ ("moving" | "fixed")] => {
            for label in aether_crease::proof::race()?.order(*mode == "fixed")? {
                println!("{label}")
            }
        }
        ["constant"] => {
            let control = stationary();
            let (c, b) = control.exclusion();
            let [short, _] = control.at_quarters(16)?;
            let [_, long] = control.at_quarters(28)?;
            println!("measure,lower,upper,scale");
            for (key, bound) in [
                ("C_up_to_5.5", c),
                ("B_from_5.5", b),
                ("B_at_4", short),
                ("C_at_7", long),
            ] {
                println!("{key},{},{},{SCALE}", bound.low, bound.high)
            }
        }
        ["prove", path, b] => {
            let c = prove(region(b)?, installation(path)?, 512)?;
            let [x, y, z] = c.travel;
            println!("measure,lower,upper,scale");
            for (key, i) in [
                ("A4", c.a_at_four),
                ("A", x),
                ("B", y),
                ("C", z),
                ("unopposed", c.no_return),
            ] {
                println!("{key},{},{},{SCALE}", i.low, i.high)
            }
        }
        ["work", path, b] => {
            for n in audited(installation(path)?, region(b)?)? {
                for _ in 0..n {
                    println!("W")
                }
            }
        }
        _ => return Err("see crease --help"),
    }
    Ok(())
}
fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("crease: {e}");
            ExitCode::FAILURE
        }
    }
}
