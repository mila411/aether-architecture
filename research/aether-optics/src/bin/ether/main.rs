//! A material recorder. Commands are independent processes. Only the
//! laboratory protocol, never a written word, survives outside the world.
mod dials;
mod field;
mod storage;
mod workers;

use aether_optics::ether::{
    recorder::{Reception, Recorder, Side, PERIOD, READ, SETTLE, STEP, WRITE},
    relay::{self, Axis},
    ring, Amplifier, World,
};
use std::fmt::Write;
use std::path::Path;
use std::str::FromStr;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const HELP: &str = "ether   |   interference recorder

  ether demo [WORD]
  ether write FILE WORD [BATH] [ANGLE]    create a new ring, then tip the writers
  ether wait FILE UNITS [PROCESSES]       coast freely, 12 steps per unit
  ether steps FILE STEPS [PROCESSES]      coast for an exact number of steps
  ether read FILE [left|right] [ANGLE]    shine a probe, read local dials, commit
  ether listen FILE [left|right] [ANGLE]  same probe, emit only local readings
  ether decode                            interpret readings from standard input
  ether heat FILE DENSITY                  signed heat per site, no time evolution
  ether expose FILE WORD [ANGLE]          superimpose another exposure
  ether cross FILE x|y [BATH] [ANGLE]     write an axis in a square sheet
  ether echo FILE [PROBE] [RETURN]         let four local relays respond
  ether amplify FILE UNITS [GAIN] [PROCESSES]
                                          steer local motion, default gain 1.4
  ether inspect FILE                       external diagnostics only
  ether field FILE                         all current sites and links as CSV

WORD has 1 to 256 symbols. 0 is equal, 1 opposite, . quiet, ? unresolved.
Defaults: bath 1.08, writing 0.60 rad, reading 0.055 rad, 1 process.
Try wait for 240 units before read, or 180 units before echo.
Both readings change the material. Use echo FILE 0.055 0 for passive relays.";

fn optional<T: FromStr>(args: &[String], i: usize, default: T) -> Result<T> {
    match args.get(i) {
        Some(s) => s.parse().map_err(|_| format!("invalid number {s}").into()),
        None => Ok(default),
    }
}

fn duration(input: &str, steps: bool) -> Result<usize> {
    let units: usize = input.parse()?;
    let count = units
        .checked_mul(if steps { 1 } else { 12 })
        .ok_or("duration overflow")?;
    if count > 1_000_000 {
        return Err("batch exceeds 1000000 steps".into());
    }
    Ok(count)
}

fn write_new(word: &str, bath: f64, angle: f64) -> Result<Recorder> {
    if !(1..=256).contains(&word.len()) {
        return Err("use 1 to 256 symbols".into());
    }
    let mut k = Recorder::material();
    k.ambient = bath;
    let mut r = Recorder::with_material(word.len(), k)?;
    r.expose(word, angle)?;
    Ok(r)
}

fn summary(w: &World) -> String {
    let b = w.balance();
    format!(
        "sites={} bath={:.5} light={:.6e} motion={:.6e} heat={:.6e} structure={:.6e}",
        w.cells().len(),
        w.law().ambient,
        b.light,
        b.motion,
        b.heat,
        b.structure
    )
}

fn diagnostics(w: &World) -> String {
    if w.shape()[1] != 1 {
        let (low, high) = w
            .cells()
            .iter()
            .map(|c| c.disorder)
            .fold((1_f64, 0_f64), |(l, h), d| (l.min(d), h.max(d)));
        return format!("laboratory  {}  disorder=[{low:.5}, {high:.5}]", summary(w));
    }
    let mut out = format!(
        "laboratory  {}\nstation  centre_tilt  temperature  soft_fraction  rest_strain",
        summary(w)
    );
    for i in 0..w.cells().len() / PERIOD {
        let cell = w.at([PERIOD * i + PERIOD / 2, 0, 0]).unwrap();
        let [x, y, z] = cell.site.q;
        let label = if i < 3 {
            format!("ref{i}")
        } else {
            format!("{}", i - 3)
        };
        writeln!(out).unwrap();
        write!(
            out,
            "{label:>7}  {:+.5e}  {:.8}  {:.8}  {:+.5e}",
            z / x.hypot(y),
            cell.temperature(w.law()),
            cell.disorder,
            cell.rest[0]
        )
        .unwrap();
    }
    out
}

fn received(r: &Reception) -> String {
    format!(
        "heard {}   reference separation {:.6e}",
        r.symbols(),
        r.separation()
    )
}

fn demo(word: &str) -> Result<()> {
    let mut recorder = write_new(word, Recorder::material().ambient, WRITE)?;
    println!("writers {word}   {}", summary(recorder.world()));
    recorder.advance(SETTLE, STEP)?;
    let image = recorder.into_world().freeze();
    println!("after 240 units, {} bytes of material", image.len());
    let mut late = Recorder::resume(World::thaw(&image)?)?;
    println!("left  {}", received(&late.read(Side::Left, READ)?));
    late.advance(SETTLE / 2, STEP)?;
    println!("right {}", received(&late.read(Side::Right, READ)?));
    late.heat(-0.10)?;
    late.advance(SETTLE, STEP)?;
    println!(
        "after cooling and recovery  {}",
        received(&late.read(Side::Left, READ)?)
    );
    Ok(())
}

fn echo(w: &mut World, probe: f64, reply: f64) -> Result<String> {
    let signal = relay::interrogate(w, probe, reply, STEP)?;
    let mut out = String::from("                 +X          -X          +Y          -Y");
    write!(out, "\ntilt     ").unwrap();
    for x in signal.tilt {
        write!(out, " {x:+11.4e}").unwrap();
    }
    write!(out, "\nrelays   ").unwrap();
    for fired in signal.fired {
        write!(out, " {:>11}", if fired { "flash" } else { "quiet" }).unwrap();
    }
    for (i, peaks) in signal.peaks.iter().enumerate() {
        write!(out, "\npeak r={:>2}", i + 3).unwrap();
        for z in peaks {
            write!(out, " {z:11.4e}").unwrap();
        }
    }
    Ok(out)
}

fn run(args: &[String]) -> Result<()> {
    match args {
        [] => return demo("101.0"),
        [cmd] if cmd == "__arc" => {
            return Ok(ring::serve(
                std::io::stdin().lock(),
                std::io::stdout().lock(),
            )?)
        }
        [cmd] if cmd == "decode" => {
            println!("{}", received(&dials::decode(std::io::stdin().lock())?));
            return Ok(());
        }
        [cmd] if matches!(cmd.as_str(), "help" | "-h" | "--help") => {
            println!("{HELP}");
            return Ok(());
        }
        [cmd, rest @ ..] if cmd == "demo" && rest.len() <= 1 => {
            return demo(rest.first().map_or("101.0", String::as_str))
        }
        _ => {}
    }
    let [cmd, file, tail @ ..] = args else {
        return Err(HELP.into());
    };
    let path = Path::new(file);
    if cmd == "inspect" && tail.is_empty() {
        println!("{}", diagnostics(&storage::load(path)?));
        return Ok(());
    }
    if cmd == "field" && tail.is_empty() {
        let world = storage::load(path)?;
        let out = std::io::BufWriter::new(std::io::stdout().lock());
        if let Err(error) = field::export(&world, out) {
            if error.kind() != std::io::ErrorKind::BrokenPipe {
                return Err(error.into());
            }
        }
        return Ok(());
    }
    let create = matches!(cmd.as_str(), "write" | "cross");
    if !(create
        || matches!(
            cmd.as_str(),
            "expose" | "read" | "listen" | "heat" | "wait" | "steps" | "echo" | "amplify"
        ))
    {
        return Err(HELP.into());
    }
    let response = storage::update(path, create, || {
        let mut world = if create {
            if !(1..=3).contains(&tail.len()) {
                return Err(HELP.into());
            }
            let mut k = Recorder::material();
            k.ambient = optional(tail, 1, k.ambient)?;
            if cmd == "write" {
                write_new(&tail[0], k.ambient, optional(tail, 2, WRITE)?)?.into_world()
            } else {
                let axis = match tail[0].as_str() {
                    "x" => Axis::X,
                    "y" => Axis::Y,
                    _ => return Err("expected x or y".into()),
                };
                relay::prepare(relay::SIDE, k, axis, optional(tail, 2, relay::WRITER)?)?
            }
        } else {
            storage::load(path)?
        };
        let message = match cmd.as_str() {
            "write" | "cross" => summary(&world),
            "expose" if (1..=2).contains(&tail.len()) => {
                let mut r = Recorder::resume(world)?;
                r.expose(&tail[0], optional(tail, 1, WRITE)?)?;
                world = r.into_world();
                summary(&world)
            }
            "heat" if tail.len() == 1 => {
                world.add_heat(tail[0].parse()?)?;
                summary(&world)
            }
            "read" | "listen" if tail.len() <= 2 => {
                let side = match tail.first().map(String::as_str).unwrap_or("left") {
                    "left" => Side::Left,
                    "right" => Side::Right,
                    _ => return Err("expected left or right".into()),
                };
                let mut r = Recorder::resume(world)?;
                let result = r.read(side, optional(tail, 1, READ)?)?;
                world = r.into_world();
                if cmd == "listen" {
                    dials::export(&result)
                } else {
                    received(&result)
                }
            }
            "echo" if tail.len() <= 2 => echo(
                &mut world,
                optional(tail, 0, relay::PROBE)?,
                optional(tail, 1, relay::RETURN)?,
            )?,
            "wait" | "steps" if (1..=2).contains(&tail.len()) => {
                let steps = duration(&tail[0], cmd == "steps")?;
                world = workers::run(world, steps, optional(tail, 1, 1)?, Amplifier::OFF)?;
                summary(&world)
            }
            "amplify" if (1..=3).contains(&tail.len()) => {
                let steps = duration(&tail[0], false)?;
                let drive = Amplifier::new(optional(tail, 1, Amplifier::STANDARD.gain())?)?;
                let before = world.balance();
                world = workers::run(world, steps, optional(tail, 2, 1)?, drive)?;
                let soft = world.cells().iter().filter(|c| c.disorder > 0.5).count();
                format!(
                    "{}  previous_light={:.6e} spin_lost={:.6e} soft={soft}",
                    summary(&world),
                    before.light,
                    before.spin - world.balance().spin
                )
            }
            _ => return Err(HELP.into()),
        };
        Ok((world, message))
    })?;
    println!("{response}");
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ether: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
