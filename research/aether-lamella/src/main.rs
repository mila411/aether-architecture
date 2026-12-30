#![forbid(unsafe_code)]
use aether_lamella::{
    bench::{Pair, Past, Trial},
    cases::{prepare, CASES, MODES},
    trace, Launch, MARK,
};
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};
fn help() {
    println!(
        "lamella demo
lamella run CASE [Q [PAST [MODE [DURATION]]]]
lamella trace live|fixed CASE [Q [PAST [MODE [DURATION]]]]
  CASE      {} or k=NUMBER (firm with a new shear stiffness)
  Q         2 4 8 16 32 64 128 (default 16, steps per unit = 64 Q)
  PAST      {}
  MODE      {}
  DURATION  28 through 1024 (default 32)
Defaults are mixed and normal. Dates are step numbers, zero means absent.
Summaries use marks, work in marks squared. Trace uses raw units.",
        CASES.join(" "),
        Past::ALL.map(Past::name).join(" "),
        MODES.join(" ")
    )
}
fn summary(p: &Pair) {
    for (tag, r) in [("movable", &p.free), ("locked", &p.locked)] {
        let a = &r.observed;
        println!("{tag}   unequal input {}   unequal stretch {}   receiver moves {}   first pad slip {}   next surface yield {}", a.wave,a.stretch,a.paid,a.receipt,a.first_yield);
        for (k, z) in a.log[..2].iter().enumerate() {
            println!(
                "  hand {k}   entry {}   loss {}   return {}   later peak {:.8}   end {:+.8}   future change at most {:.6}",
                z.hand.first, z.hand.loss, z.hand.again, z.later_peak/MARK,r.end[k].y[0] / MARK,r.bound.hand_travel[k]/MARK
            );
        }
        println!(
            "  work {:.8e}   pad offset {:+.7}   energy residual {:.2e}",
            r.ledger.paid / MARK.powi(2),
            r.receiver.permanent() / MARK,
            r.ledger.energy_error / MARK.powi(2)
        )
    }
    let a = &p.free.observed;
    println!("  first changed return {}   read before slip {}   no earlier slip {}\n  prevented {}   induced {}   both hand bands bounded in both runs {}   pad sign bounded {}",
        p.reaction,a.preslip(),a.untouched(),p.prevented(),p.induced(),p.free.both_fixed() && p.locked.both_fixed(),p.free.retained());
}
type Result<T> = std::result::Result<T, &'static str>;
fn settings(args: &[&str]) -> Result<Trial> {
    if !(1..=5).contains(&args.len()) {
        return Err("expected a material and at most four settings");
    }
    let get = |i, d| args.get(i).copied().unwrap_or(d);
    let mut t = prepare(
        args[0],
        get(1, "16").parse().map_err(|_| "mesh")?,
        get(2, "mixed"),
        get(3, "normal"),
    )?;
    t.duration = get(4, "32").parse().map_err(|_| "duration")?;
    Ok(t)
}
fn show(name: &str, t: Trial, l: Launch) -> Result<()> {
    println!(
        "{name}   q {}   {}   through {}",
        t.q,
        t.past.name(),
        t.duration
    );
    summary(&t.compare(l, |_, _| {})?);
    Ok(())
}
fn run(args: &[&str]) -> Result<()> {
    match args {
        [] | ["--help" | "-h"] => help(),
        ["demo"] => {
            let l = Launch::prepare()?;
            for name in CASES {
                let q = if matches!(name, "firm" | "soft") {
                    16
                } else {
                    4
                };
                show(name, prepare(name, q, "mixed", "normal")?, l)?;
            }
        }
        ["run", settings_args @ ..] => {
            let t = settings(settings_args)?;
            show(settings_args[0], t, Launch::prepare()?)?
        }
        ["trace", kind @ ("live" | "fixed"), rest @ ..] => {
            let mut t = settings(rest)?;
            t.setup.bridge.locked = *kind == "fixed";
            let mut out = io::BufWriter::new(io::stdout().lock());
            let mut s = trace::header();
            let mut result = out.write_all(s.as_bytes());
            t.run(Launch::prepare()?, |a| {
                if result.is_ok() {
                    s.clear();
                    trace::row(&mut s, a).unwrap();
                    result = out.write_all(s.as_bytes());
                }
            })?;
            result
                .and_then(|_| out.flush())
                .map_err(|_| "trace write failure")?;
        }
        _ => return Err("unknown command"),
    }
    Ok(())
}
fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("lamella  {e}. Use lamella --help.");
            ExitCode::FAILURE
        }
    }
}
