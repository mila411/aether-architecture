#![forbid(unsafe_code)]
//! The bench can be removed. The stream command advances only World.
use aether_notch::{
    carry::{release, selected, treatment, Trace},
    scenes::{loads, scene},
    study::{tick, Watch},
    twins::{distance, local, rewind, twin},
    Design, Machine, World, END, TEMP,
};
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "Notch | 128 units in a closed chamber
  notch edge|other|deep|late|born|dust|past|ink|cold|lit [rate [hand|probe [ink|tip]]]
  notch bath SEED
  notch ceiling SEED
  notch twins
  notch carry like|opposite|blank|heat|plain|free|apart SEED [rate [hand|probe [ink|tip]]]
  notch stream like|opposite|blank|heat|plain|free|apart SEED [rate [hand|probe [ink|tip]]]
A rate is 16, 32, 64, 128 or 256. Defaults are 32 hand ink. Dates are ticks.
The carry and stream commands use an initially confined middle and a warm output.
An absent event prints as -1. The stream has raw coordinates and no running scores.";

fn clock(mut d: Design, opts: &[String]) -> Result<Design, &'static str> {
    if opts.len() > 3 {
        return Err("too many options");
    }
    if let Some(s) = opts.first() {
        d.rate = match s.parse::<usize>() {
            Ok(n @ (16 | 32 | 64 | 128 | 256)) => n,
            _ => return Err("unsupported rate"),
        };
    }
    if let Some(s) = opts.get(1) {
        d.probe_first = match s.as_str() {
            "hand" => false,
            "probe" => true,
            _ => return Err("unknown road order"),
        };
    }
    if let Some(s) = opts.get(2) {
        d.inside = match s.as_str() {
            "ink" => false,
            "tip" => true,
            _ => return Err("unknown load order"),
        };
    }
    Ok(d)
}
fn seed(s: &str) -> Result<u64, &'static str> {
    s.parse().map_err(|_| "expected a nonnegative seed")
}
fn report(label: &str, d: Design, mut x: World) {
    let w = Machine::new(d).unwrap();
    let ready = x.side(d) == 0 && x.confined(d);
    let r = Watch::finish(&w, &mut x);
    println!(
        "{label:<7} ready={ready} first={} peak={:.9} swept={:.9} max_work={:.9} net={:+.9}",
        tick(r.first),
        r.peak,
        r.swept,
        r.max_work(),
        r.work(&x)
    );
    if !d.single {
        println!("        ridge={} crossings={} held={} side={} stored={} stable={:.5} in={:.9} back={:.9}",
            tick(r.first_ridge),r.crossings,tick(r.first_held),x.side(d),r.stored(),
            r.stable.saturating_sub(1) as f64/d.rate as f64,r.pen.sent,r.pen.back);
    }
}
fn histories() {
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    let a = w.warm(1206, TEMP, false);
    let mut end = a.clone();
    Watch::finish(&w, &mut end);
    let (target, n) = twin(&w, &end, 36, 16446);
    let b = rewind(&w, &target);
    report("visit", d, a);
    report("twin", d, b.clone());
    let mut y = b;
    Watch::finish(&w, &mut y);
    let gap = distance(&target, &y);
    println!("Terminal construction | {n} hidden speeds reversed | energy={:.12} | replay residual={gap:.4e}",end.energy(d));
    for dir in [-1, 1] {
        let (mut a, mut b) = (end.clone(), target.clone());
        if dir < 0 {
            a.reverse();
            b.reverse();
        }
        let date = (0..=END * d.rate).find(|i| {
            if *i > 0 {
                w.step(&mut a);
                w.step(&mut b);
            }
            local(&a)
                .iter()
                .zip(local(&b))
                .any(|(x, y)| (x - y).abs() > 1e-6)
        });
        println!(
            "Direction {dir:+} | first local difference above 1e-6 at offset {}",
            tick(date)
        );
    }
}
fn stream(w: &Machine, mut x: World) -> io::Result<()> {
    let d = w.design();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    writeln!(stdout, "tick,f,v,x,p,y,s,u,z")?;
    for i in 0..=END * d.rate {
        if i != 0 {
            w.step(&mut x);
        }
        writeln!(
            stdout,
            "{i},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
            x.f(),
            x.line.speed(aether_cradle::F),
            x.ink.q,
            x.ink.p,
            x.position(d),
            x.output.q,
            x.output.p,
            x.output_position(d)
        )?;
    }
    stdout.flush()
}
fn carry(w: &Machine, mut x: World) {
    let d = w.design();
    let plain = Machine::new(d.middle()).unwrap();
    let mut y = x.clone();
    let mut t = Trace::start(w, &x);
    let mut energy = None;
    for i in 1..=END * d.rate {
        t.advance(w, &mut x);
        plain.step(&mut y);
        if t.watch.first_ridge == Some(i) {
            energy = Some(x.output.energy());
        }
        if t.purchase == Some(i) {
            let post = x.output.energy() - energy.expect("a purchase follows a ridge");
            println!(
                "Output | since release={:+.9} since ridge={post:+.9} over middle-only={:+.9}",
                t.gain,
                x.output.energy() - y.output.energy()
            );
        }
    }
    let a = &t.watch;
    println!(
        "F | first={} last={} last_swept={} swept={:.9} max_work={:.9}",
        tick(a.first),
        tick(a.last),
        tick(a.last_swept),
        a.swept,
        a.max_work()
    );
    println!(
        "Recorder | ridge={} output={} purchase={} strict={} active_at_end={}",
        tick(a.first_ridge),
        tick(a.reader_hit),
        tick(t.purchase),
        tick(t.strict),
        t.at_end
    );
    println!(
        "Output | peak gain={:.9} final gain={:+.9} in={:.9} back={:.9}",
        t.peak_gain, t.gain, a.load.sent, a.load.back
    );
}
fn run(args: &[String]) -> Result<(), &'static str> {
    let Some((cmd, opts)) = args.split_first() else {
        println!("{USAGE}");
        return Ok(());
    };
    match cmd.as_str() {
        "--help" | "-h" if opts.is_empty() => println!("{USAGE}"),
        "twins" if opts.is_empty() => histories(),
        "bath" | "ceiling" if opts.len() == 1 => {
            let seed = seed(&opts[0])?;
            let base = Design::default();
            let (d, temp) = if cmd == "ceiling" {
                (
                    Design {
                        ridge: base.ridge / 8.,
                        ..base
                    },
                    TEMP / 64.,
                )
            } else {
                (base, TEMP)
            };
            let x = Machine::new(d)?.warm(seed, temp, false);
            let e = x.energy(d);
            println!(
                "Gibbs preparation | E={e:.12} | upper bound on |f|={:.12}",
                (2. * e).sqrt()
            );
            if cmd == "ceiling" {
                if x.side(d) != 0 || !x.confined(d) {
                    return Err("the selected draw was not initially confined in the middle");
                }
                report("fixed", base, x.clone());
            }
            report(cmd, d, x);
        }
        "carry" | "stream" if opts.len() >= 2 => {
            let name = opts[0].as_str();
            if !matches!(
                name,
                "like" | "opposite" | "heat" | "blank" | "plain" | "free" | "apart"
            ) {
                return Err("unknown treatment");
            }
            let w = Machine::new(clock(treatment(selected(), name), &opts[2..])?)?;
            let x = release(&w, seed(&opts[1])?, name, false);
            if cmd == "stream" {
                if let Err(e) = stream(&w, x) {
                    if e.kind() != io::ErrorKind::BrokenPipe {
                        return Err("could not write stream");
                    }
                }
            } else {
                carry(&w, x);
            }
        }
        name => {
            let s = scene(name).ok_or("unknown command or missing arguments")?;
            let d = clock(s.d, opts)?;
            let x = s.release(&Machine::new(d)?);
            println!(
                "{name} | {} ticks per unit | initial energy {:.12}",
                d.rate,
                x.energy(d)
            );
            for (label, load) in loads(d) {
                report(label, load, x.clone());
            }
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("notch | {reason}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
