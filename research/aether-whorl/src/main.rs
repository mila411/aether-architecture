#![forbid(unsafe_code)]
use aether_whorl::{
    contact::Mount,
    enclose::{certify, SCALE},
    light::{Beam, Past},
    release::{Query, Silence, WIDTH},
    trial::Trial,
    Pair, Result,
};
use std::{env, process::ExitCode};

const HELP: &str = "Whorl · a receiver turned by its own light
  whorl scope fixed|copy|follow-plus|follow-minus
  whorl run PAST angle gap inertia lever length
  whorl prove
  whorl race SIGN short|long
  whorl work SIGN short|long
  whorl dark SIGN PROFILE amplitude lever
  whorl listen SIGN PROFILE amplitude
  whorl deliver SIGN PROFILE amplitude tick
SIGN is plus or minus. PAST also accepts empty, linear, curl, reverse-curl.
Angles in radians. PROFILE is level, reversed or orbit (one free revolution).
Race and work use integer enclosures. Only race identifies each shaft.
Listen identifies the finishing optical exit. Deliver anonymizes it and
adds one external tick measured from the end of the incoming field.";

fn num(x: &str) -> Result<f64> {
    x.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or("invalid number")
}
fn sign(s: &str) -> Result<Past> {
    match s {
        "plus" => Ok(Past::Positive),
        "minus" => Ok(Past::Negative),
        _ => Err("invalid sign"),
    }
}
fn past(s: &str) -> Result<Past> {
    match s {
        "empty" => Ok(Past::Empty),
        "linear" => Ok(Past::Linear),
        "curl" => Ok(Past::Curl),
        "reverse-curl" => Ok(Past::ReverseCurl),
        _ => sign(s),
    }
}

fn scope(which: &str) -> Result<()> {
    let trial = match which {
        "fixed" => Trial::FORWARD,
        "copy" => Trial {
            beam: Beam::Copy,
            ..Trial::REVERSE
        },
        "follow-plus" => Trial {
            beam: Beam::FollowPositive,
            ..Trial::FORWARD
        },
        "follow-minus" => Trial {
            beam: Beam::FollowNegative,
            ..Trial::REVERSE
        },
        _ => return Err("unknown scope"),
    };
    let mut rows = Vec::new();
    trial.observe(1024, |f| {
        if f.part == 1 && f.panel % 16 == 0 {
            let c = f.rotor.contact(f.incident);
            rows.push((f.age, c));
        }
    })?;
    println!("age,radial_B,radial_C,return_B,return_C");
    for (t, c) in rows {
        println!(
            "{t},{:.15},{:.15},{:.15},{:.15}",
            c.radial.0, c.radial.1, c.exit.0, c.exit.1
        );
    }
    Ok(())
}

fn race(s: &str, span: &str, anonymous: bool) -> Result<()> {
    let i = usize::from(sign(s)? == Past::Negative);
    let proof = certify()?;
    let [b, c] = proof.short[i];
    let (first, next) = if b.lo > SCALE && c.hi < SCALE {
        ("B", "C")
    } else if c.lo > SCALE && b.hi < SCALE {
        ("C", "B")
    } else {
        return Err("unresolved first job");
    };
    let names = match span {
        "short" => vec![first],
        "long"
            if proof.long[i]
                .iter()
                .all(|x| x.lo > SCALE && x.hi < 2 * SCALE) =>
        {
            vec![first, next]
        }
        _ => return Err("unknown or unresolved race"),
    };
    for channel in names {
        println!("{}", if anonymous { "W" } else { channel })
    }
    Ok(())
}

fn signal(s: &str, profile: &str, a: &str, lever: f64) -> Result<Silence> {
    let p = sign(s)?;
    let e = num(a)?;
    let mount = Mount::new(0.07, lever)?;
    let r = match profile {
        "level" => Query::Level.illuminate(p, e, mount, 1024)?,
        "reversed" => Query::Reversed.illuminate(p, e, mount, 1024)?,
        "orbit" if (1. / 128. ..=0.25).contains(&e) => {
            Query::Level.through(p, Pair(e, 0.), 4. * WIDTH, mount, 2048)?
        }
        _ => return Err("unknown profile or amplitude outside the resolved range"),
    };
    let dark = Silence::after(r.end)?;
    let f = dark.limit();
    if [f.0, f.1, dark.initial.0, dark.initial.1]
        .iter()
        .any(|x| (x - 1.).abs() < 1e-7)
    {
        return Err("unresolved dark mark");
    }
    Ok(dark)
}

fn run(args: &[&str]) -> Result<()> {
    match args {
        ["--help"] | ["help"] => println!("{HELP}"),
        ["scope", x] => scope(x)?,
        ["prove"] => {
            let c = certify()?;
            let weak = c.weak()?;
            println!("scale={SCALE}\n{c:?}\n{weak:?}\n{:?}", c.dated()?);
        }
        ["run", s, a, g, i, l, t] => {
            let r = Trial {
                past: past(s)?,
                delay: num(g)?,
                mount: Mount::new(num(i)?, num(l)?)?,
                beam: Beam::Fixed(num(a)?),
                length: num(t)?,
            }
            .run(1024)?;
            let m = r.before.motion();
            let w = r.end.ledger().work;
            println!(
                "entry_angle,entry_spin,B,C,first_passages,peak_energy_error,peak_angular_error"
            );
            println!(
                "{:.10},{:.10},{:.10},{:.10},{},{:.3e},{:.3e}",
                m.angle,
                m.spin,
                w.0,
                w.1,
                r.passage.label(),
                r.peak_energy_error,
                r.peak_angular_error
            )
        }
        ["race", s, t] => race(s, t, false)?,
        ["work", s, t] => race(s, t, true)?,
        ["dark", s, p, e, w] => {
            let d = signal(s, p, e, num(w)?)?;
            let f = d.limit();
            let (port, time) = d
                .sole()?
                .map(|(p, t)| (p, format!("{t:.10}")))
                .unwrap_or(("none", "NA".into()));
            println!(
                "initial_sum,initial_difference,final_sum,final_difference,decay,port,dark_wait"
            );
            println!(
                "{:.10},{:.10},{:.10},{:.10},{:.12e},{port},{time}",
                d.initial.0, d.initial.1, f.0, f.1, d.decay
            );
        }
        ["listen", s, p, e] => {
            let (port, _) = signal(s, p, e, 0.)?.sole()?.ok_or("no single completion")?;
            println!("{port}");
        }
        ["deliver", s, p, e, t] => {
            let tick = num(t)?;
            let (_, wait) = signal(s, p, e, 0.)?.sole()?.ok_or("no single completion")?;
            if tick <= 0. || (tick - wait).abs() <= 1e-5 * wait.max(1.) {
                return Err("invalid or unresolved tick");
            }
            println!("{}", if tick < wait { "T\nW" } else { "W\nT" });
        }
        _ => return Err(HELP),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
