#![forbid(unsafe_code)]
use aether_temper::{
    bench::{optical, poised, run},
    Chamber, Result, A, B,
};
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

fn help() {
    println!(
        "temper demo
temper case NAME [Q [DURATION]]
temper balance A C PRIOR [Q [DURATION [DESIGN]]]
  A C PRIOR    -1, 0 or 1, for the two end settings and the centre kick
  DESIGN       near, skew, far, sealed (default near, duration 128)
temper run LOAD FLIGHT [Q [DURATION [MODE]]]
temper trace LOAD FLIGHT [Q [DURATION [MODE]]]
  LOAD    initial extension at A with sign reversed, e.g. 8
  FLIGHT  each one-way time, integer 1..64
  Q       mesh 2, 4, 8, 16 (default), 32, 64 or 128
  DURATION 1..8192, default twice FLIGHT
  MODE    live, held, dark, reversed, cold, elastic, faster, skew
Cases are unwind, {}.\nTraces include every update. Step zero is the preparation.",
        aether_temper::cases::NAMES.join(", ")
    );
}
fn value<T: std::str::FromStr>(args: &[String], i: usize, default: T) -> Result<T> {
    match args.get(i) {
        None => Ok(default),
        Some(x) => x.parse().map_err(|_| "bad number"),
    }
}
fn date(t: Option<usize>) -> String {
    t.map_or_else(|| "-".to_owned(), |n| n.to_string())
}
fn paid(v: Option<f64>) -> String {
    v.map_or_else(|| "no crossing".to_owned(), |x| format!("{x:+.8}"))
}
fn one(args: &[String], dense: bool) -> Result<()> {
    if !(2..=5).contains(&args.len()) {
        return Err("expected load and flight");
    }
    let load: f64 = value(args, 0, 8.)?;
    let flight: usize = value(args, 1, 3)?;
    let q: usize = value(args, 2, 16)?;
    let duration: usize = value(args, 3, 2 * flight.min(64))?;
    if !(1..=64).contains(&flight) || !(1..=8192).contains(&duration) {
        return Err("flight or duration outside range");
    }
    let mode = args.get(4).map(String::as_str).unwrap_or("live");
    let mut s = poised(optical()?, -load);
    s.lengths = [flight * 64; 2];
    match mode {
        "live" => {}
        "held" => s.materials[A].rate = 0.,
        "dark" => s.heads[B].v = 0.,
        "reversed" => s.heads[B].v *= -1.,
        "cold" => {
            for m in &mut s.materials {
                m.faster = 0.;
                m.weaker = 0.;
            }
        }
        "elastic" => {
            s.materials[B].limit = 256.;
            s.materials[B].rate = 0.
        }
        "faster" => s.materials[A].rate = 2.,
        "skew" => s.lengths[1] += 1,
        _ => return Err("unknown mode"),
    }
    let hz = aether_lamella::rate(q)?;
    let until = hz * duration;
    if dense {
        let mut w = Chamber::new(s, q)?;
        let mut out = io::BufWriter::new(io::stdout().lock());
        writeln!(
            out,
            "step,site,y,v,e,p,skin,body,force,limit,flow,slide,work,loss"
        )
        .map_err(|_| "trace output")?;
        for t in 1..=until {
            let st = w.advance()?;
            for (i, (x, c)) in w.heads().into_iter().zip(st.paid).enumerate() {
                writeln!(
                    out,
                    "{t},{i},{},{},{},{},{},{},{},{},{},{},{},{}",
                    x.y,
                    x.v,
                    x.e,
                    x.offset(),
                    x.skin,
                    x.body,
                    c.force,
                    c.limit,
                    c.creep,
                    c.slide,
                    c.work,
                    c.loss
                )
                .map_err(|_| "trace output")?;
            }
        }
        return out.flush().map_err(|_| "trace output");
    }
    let (w, l) = run(s, q, until)?;
    let [left, right] = w.delay();
    println!(
        "load {load}  flight {flight}  {mode}  q={q}  through {until}  own echo no earlier than {}",
        2 * left.min(right) + 1
    );
    for (label, r) in ["A", "B", "C"].into_iter().zip(l.sites) {
        for (name, m, end) in [
            ("hand", r.hand, r.last.y),
            ("offset", r.offset, r.last.offset()),
        ] {
            println!("  {label} {name:6}    first {}    loss {}    return {}    opposite {}    end {end:+.7}",date(m.first),date(m.lost),date(m.back),date(m.opposite));
        }
    }
    println!(
        "  B positive peak between first arrival and round trip {:.9}   work at return {}",
        l.b.high,
        paid(l.b.at_back)
    );
    if let Some(b) = w.held_a().or_else(|| w.budget()) {
        for (i, name) in ["A", "B", "C"].into_iter().enumerate() {
            println!(
                "  {name} later hand {:+.6} +/- {:.6}    offset {:+.6} +/- {:.6}",
                b.centre[i], b.y_radius[i], b.offset_centre[i], b.offset_radius[i]
            );
        }
    }
    if let Some(target) = w.limit() {
        println!("  limiting hand positions {target:+.7?} (a boundary does not decide the band)");
    }
    let end = w.total();
    println!(
        "  mechanical {:.7}  line share {:.7}  heat {:.7}  invariant {:+.5}  residuals {:?}",
        end.mechanical,
        end.lines,
        end.heat,
        end.invariant,
        l.residual(&w)
    );
    Ok(())
}
fn case(args: &[String]) -> Result<()> {
    use aether_temper::{cases::get, pulse::compare};
    let name = args.first().ok_or("missing case")?;
    let c = get(name, optical()?)?;
    let q = value(args, 1, 16)?;
    let hz = aether_lamella::rate(q)?;
    let t = value(args, 2, c.time)?;
    if !(1..=8192).contains(&t) || args.len() > 3 {
        return Err("invalid duration or extra argument");
    }
    let twins = compare(c.setup, q, q * c.cut, hz * t)?;
    println!(
        "{name}, q={q}, through update {}. Only the copy loses A flow after {}.",
        hz * t,
        twins.fork
    );
    println!(
        "  first changed emission {}   arrival {}   B motion {}",
        date(twins.first_out),
        date(twins.first_in),
        date(twins.first_change)
    );
    println!(
        "  A at split   offset {:+.7}   elastic {:+.7}   B hand {:+.7}",
        twins.at_cut[A].offset(),
        twins.at_cut[A].e,
        twins.at_cut[B].y
    );
    for (i, l, label) in [(0, &twins.live, "free"), (1, &twins.held, "held")] {
        let a = l.sites[A];
        let b = l.sites[B];
        println!("  {label}   A offset sign {:+}   first {}   loss {}   peak load {:.4}   flow heat since split {:.8}",
            a.offset.sign, date(a.offset.first),date(a.offset.lost),a.peak_load,twins.relaxed[i]);
        for (kind, m) in [("hand", b.hand), ("offset", b.offset)] {
            println!("         B {kind:6} sign {:+}   first {}   loss {}   back {}   opposite {}   A port departure for return {}",
               m.sign, date(m.first), date(m.lost), date(m.back), date(m.opposite),
               date(m.back.filter(|&n|n>l.flight[0]).map(|n|n-l.flight[0])));
        }
        let work = b
            .hand
            .back
            .filter(|&n| n >= twins.arrival)
            .map(|_| twins.crossing_work[i]);
        println!("         peak along original sign {:.8}   net B work from earliest reply to hand return {}",twins.peaks[i],paid(work));
    }
    println!(
        "  {}",
        match twins.verdict() {
            1 => "return only with A flow in this window",
            -1 => "return only without A flow in this window",
            _ => "no isolated return under the strict comparison",
        }
    );
    Ok(())
}
fn balance(args: &[String]) -> Result<()> {
    if !(3..=6).contains(&args.len()) {
        return Err("balance needs A, C and PRIOR");
    }
    let q = value(args, 3, 16)?;
    let time = value(args, 4, 128)?;
    if !(1..=8192).contains(&time) {
        return Err("duration outside range");
    }
    let name = args.get(5).map(String::as_str).unwrap_or("near");
    let s = aether_temper::balance::prepare(
        value(args, 0, 0)?,
        value(args, 1, 0)?,
        value(args, 2, 0)?,
        optical()?,
        name,
    )?;
    let (w, log) = run(s, q, time * aether_lamella::rate(q)?)?;
    let total = w.total();
    println!(
        "{name}  q={q}  through {time}   stored strain {:+.6}",
        total.invariant
    );
    if let Some(v) = w.limit() {
        println!("  limiting hands {v:+.7?}");
    } else {
        println!("  no limiting prediction for this control");
    }
    for (key, r) in ["A", "B", "C"].into_iter().zip(log.sites) {
        println!("  {key}   hand {:+.7}   offset {:+.7}   hand entries {}   offset entries {}   net port work {:+.7}",r.last.y,r.last.offset(),r.hand.entries,r.offset.entries,r.work);
    }
    println!(
        "  mechanical {:.7}   heat {:.7}   residuals {:?}",
        total.mechanical,
        total.heat,
        log.residual(&w)
    );
    if name != "sealed" {
        let b = w.budget().ok_or("missing line budget")?;
        println!("  future offset radii {:.7?}", b.offset_radius);
        let within = b
            .centre
            .iter()
            .zip(b.offset_radius)
            .all(|(centre, radius)| (centre.abs() - 1.).abs() > radius);
        println!("  all future hand and offset bands settled by the budget   {within}");
    }
    Ok(())
}
fn execute() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help") => help(),
        Some("demo") if args.len() == 1 => {
            for mode in ["live", "held"] {
                one(&["8", "3", "16", "6", mode].map(String::from), false)?
            }
        }
        Some("case") => case(&args[1..])?,
        Some("balance") => balance(&args[1..])?,
        Some("run" | "trace") => one(&args[1..], args[0] == "trace")?,
        _ => return Err("unknown command, try --help"),
    }
    Ok(())
}
fn main() -> ExitCode {
    if let Err(e) = execute() {
        eprintln!("temper: {e}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
