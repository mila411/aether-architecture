#![forbid(unsafe_code)]
mod process;
use aether_vigil::{circulation::*, lab::*, returning::*, *};
use std::io;

const HELP: &str = "Vigil  /  Who told the observer to begin?

  vigil listen [1..96]         Follow the two arms after H then V
  vigil flow [pace]            Feed the body from a moving spring
  vigil return [case] [gap]    Inspect the single aperture
  vigil processes              Execute the two real processes
  vigil local                  Same table with the inline kernels

See docs/vigil/README.md for the schedules and optical controls.";
fn usage() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, HELP)
}
fn gap(arg: Option<&String>) -> io::Result<usize> {
    arg.map_or(Ok(4), |x| {
        x.parse()
            .ok()
            .filter(|v| (1..=96).contains(v))
            .ok_or_else(usage)
    })
}
fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let n = args.len();
    match args.first().map(String::as_str) {
        Some("--eye" | "--lamp") if n == 1 => return process::actor(args[0] == "--eye"),
        Some("processes" | "local") if n == 1 => return process::processes(args[0] == "processes"),
        Some("listen") if n <= 2 => {
            let d = gap(args.get(1))?;
            println!("contact,h,v,left_in_body,pressure,plus,minus");
            run(
                Witness::default(),
                |t| packet(t, 1, d, H, V),
                END,
                |t, i, o, m, _| {
                    println!(
                        "{t},{},{},{:.8e},{:.8e},{:.8e},{:.8e}",
                        i.0 .0,
                        i.1 .0,
                        m.energy(),
                        o.tap.circular().pressure(),
                        o.report.0.power(),
                        o.report.1.power()
                    );
                },
            );
        }
        Some("flow") if n <= 2 => {
            let pace = args.get(1).map_or("even", String::as_str);
            if !PACES.contains(&pace) {
                return Err(usage());
            }
            println!("source,receiver,area,field,plus,minus,unaccounted");
            circulate(Pump::default(), pace, 384, |j, r, z, o| {
                println!(
                    "{},{j},{:.9e},{:.9e},{:.9e},{:.9e},{:.5e}",
                    r.source,
                    z.area(),
                    o.received.energy(),
                    o.routed.0.power(),
                    o.routed.1.power(),
                    r.meter.error
                );
            });
        }
        Some("return") if n <= 3 => {
            let name = args.get(1).map_or("replacement", String::as_str);
            let (_, mut t) = Trial::cases()
                .into_iter()
                .find(|(s, _)| *s == name)
                .ok_or_else(usage)?;
            t.gap = gap(args.get(2))?;
            println!("local,other,alive,external,self_return,foreign,mouth,reference,load,act,report,field_error");
            for e in trial(t, &mut Local).events {
                println!(
                    "{},{},{},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{},{:.9e},{:.5e}",
                    e.j,
                    e.b,
                    e.alive,
                    e.prompt.energy(),
                    e.returning.energy(),
                    e.foreign.energy(),
                    e.mouth.energy(),
                    e.reference.energy(),
                    e.load.energy(),
                    e.act(),
                    e.reported.energy(),
                    e.error
                );
            }
        }
        Some("help" | "--help" | "-h") | None => println!("{HELP}"),
        _ => return Err(usage()),
    }
    Ok(())
}
