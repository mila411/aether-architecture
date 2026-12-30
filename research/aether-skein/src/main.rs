#![forbid(unsafe_code)]
use aether_skein::{
    hold::{release, Reserve},
    joint::{prepare, read},
    lab::{fibre, pair, Score},
    optical,
    press::{Press, RESPONSES},
    probe::Keep,
    sight::{matched, reconstruct, PROBE},
    Chamber, Result, B,
};
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "Skein | The road after the marks are gone
skein fall [Q]                         release two opposed ends
skein trace LAW A C [Q]                CSV at 8 frames per unit
skein heat [Q]                         compare thermal preparations
skein press [Q [PERMILLE]]             read, wait or read twice
skein sight [Q [SWELL [DURATION]]]      match a hand with a finite wave
skein hold DENOM [Q [cold|hot]]        bound retention with one soft arm

Q = 2 (default), 4 or 8. Each unit has 64 Q updates.
LAW = ideal, cold, warm, swell, shrink, lag or flex. A and C = -1, 0 or 1.
PERMILLE = 900..1100 of the reference work (default 1000).
SWELL = -0.4..0.4 (default 0.375). DURATION = 1..3 (default 2).
DENOM = inverse cold rate in whole units. Zero means an ideal line.
All times and energies are in chamber units. A dash means no event in the run.";

fn value<T: std::str::FromStr>(args: &[String], i: usize, default: T) -> Result<T> {
    args.get(i)
        .map_or(Ok(default), |s| s.parse().map_err(|_| "invalid number"))
}
fn mesh(args: &[String], i: usize) -> Result<usize> {
    match value(args, i, 2)? {
        q @ (2 | 4 | 8) => Ok(q),
        _ => Err("use Q = 2, 4 or 8 for a short run"),
    }
}
fn date(n: Option<usize>, q: usize) -> String {
    n.map_or_else(
        || "-".into(),
        |x| format!("{:.5}", x as f64 / (64 * q) as f64),
    )
}
fn fall(law: &str, ends: [i8; 2], q: usize, trace: bool) -> Result<()> {
    let mut w = Chamber::new(pair(ends[0], ends[1], 0, 0., "near")?, q, [fibre(law)?; 2])?;
    let mut s = Score::new(&w);
    let mut out = io::BufWriter::new(io::stdout().lock());
    if trace {
        writeln!(
            out,
            "n,t,a,pa,b,pb,c,pc,charge,mechanical,pads,roads,loss,extension"
        )
        .map_err(|_| "trace write failed")?
    }
    for n in 0..=64 * 64 * q {
        let mut dl = 0.;
        if n > 0 {
            let u = w.advance()?;
            s.observe(n, &w, &u);
            dl = u.roads.iter().map(|p| p.extension).sum();
        }
        if n % (64 * q) == 0 {
            s.checkpoint(n, &w)?
        }
        if trace && n % (8 * q) == 0 {
            let [a, b, c] = w.heads();
            let t = w.total();
            writeln!(out,"{n},{:.3},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{dl:.10}",n as f64*w.h(),a.y,a.offset(),b.y,b.offset(),c.y,c.offset(),t.charge,t.mechanical,t.contact_heat,t.path_heat.iter().sum::<f64>(),s.audit.lost).map_err(|_|"trace write failed")?;
        }
    }
    if !trace {
        writeln!(
            out,
            "{law:>6} {:>10} {:>10} {:>10} {:>10} {:>10} {:>10.6} {:>11.6}",
            date(s.quiet, q),
            date(s.alone, q),
            date(s.hand[B].last_exit, q),
            date(s.offset[B].last_exit, q),
            date(s.first_bound, q),
            s.offset[B].peak,
            w.total().charge
        )
        .map_err(|_| "write failed")?;
    }
    out.flush().map_err(|_| "write failed")
}

fn heat(q: usize) -> Result<()> {
    println!("Warm lines at 64. Peak displacement over 8 units after a +5.5625 probe.");
    println!("past        preparation  initial heat   exported       paid    peak |p|");
    for (name, c) in [("aligned", -1), ("opposed", 1)] {
        let (w, _) = prepare(-1, c, q, "warm", 16., 64)?;
        for keep in [Keep::PathHeat, Keep::Level, Keep::Flat, Keep::None] {
            let r = read(&w, keep, 5.5625, 8)?;
            println!(
                "{name:<11} {:<12} {:>12.6} {:>10.6} {:>10.6} {:>11.7}",
                format!("{keep:?}"),
                r.cost.before - r.cost.exported,
                r.cost.exported,
                r.cost.impulse,
                r.book.offset[B].peak
            );
        }
    }
    Ok(())
}
fn press(q: usize, pm: u32) -> Result<()> {
    if !(900..=1100).contains(&pm) {
        return Err("use 900..1100 permille");
    }
    let dose = 0.5 * optical()?.powi(2) * (f64::from(pm) / 1000.);
    println!("Intact lagged paths. One probe costs {dose:.8}. Times are relative to each probe.");
    println!("past       pad     prior reads    start    slide   dry heat   peak/cap   tail/cap");
    for (name, c) in [("aligned", -1), ("opposed", 1)] {
        for response in RESPONSES {
            let (fresh, _) = response.press().write(q, "lag", [-1, c], 64)?;
            let wait = read(&fresh, Keep::Whole, 0., 64)?;
            let run = |w: &Chamber, count: usize, start: usize| -> Result<Chamber> {
                let r = read(w, Keep::Whole, Press::speed_for(w, dose)?, 64)?;
                let m = w.materials()[B];
                let e = r.after.total().mechanical;
                let tail =
                    (2. * m.shear * (e + 1e-10 * (1. + e))).sqrt() * (1. + m.weaker) / m.limit;
                println!("{name:<10} {response:<7?} {count:>11} {start:>8} {:>8} {:>10.7} {:>10.6} {tail:>10.6}",date(r.slide,q),r.slide_work,r.peak);
                Ok(r.after)
            };
            let once = run(&fresh, 0, 64)?;
            run(&wait.after, 0, 128)?;
            run(&once, 1, 128)?;
        }
    }
    Ok(())
}
fn sight(q: usize, swell: f64, time: usize) -> Result<()> {
    if !(1..=3).contains(&time) {
        return Err("use a duration of 1, 2 or 3");
    }
    let n = 64 * q * time;
    let pair = matched(q, n, swell, PROBE)?.equal_cost()?;
    let (mut a, mut b) = (pair.skin, pair.length);
    println!(
        "Same initial cost {:.9}. The extra packet costs {:.9}.",
        a.total().energy(),
        pair.prepared_energy
    );
    let mut peak = [0.0_f64; 4];
    let mut split = None;
    for i in 1..=n + 64 * q {
        let old_a = a.heads()[B];
        let old_b = b.heads()[B];
        let u = a.advance()?;
        let v = b.advance()?;
        let s = a.heads()[B];
        let t = b.heads()[B];
        if i <= n {
            let l = reconstruct(&a, old_a, u.ports.paid[B].slide != 0.);
            let r = reconstruct(&b, old_b, v.ports.paid[B].slide != 0.);
            for (p, x) in peak
                .iter_mut()
                .zip([s.y - t.y, s.v - t.v, s.e - t.e, l.drive - r.drive])
            {
                *p = p.max(x.abs())
            }
        } else if (s.y - t.y).abs() > 1e-9 {
            split.get_or_insert(i);
        }
    }
    let [y, v, e, d] = peak;
    println!("Largest gaps in {n} samples\n  hand {y:.4e}    speed {v:.4e}\n  bond {e:.6}    inferred force {d:.6}");
    println!(
        "First later hand gap above 1e-9 at step {}",
        split.map_or_else(|| "-".to_string(), |s| s.to_string())
    );
    Ok(())
}
fn run(args: &[String]) -> Result<()> {
    let Some(mode) = args.first() else {
        println!("{USAGE}");
        return Ok(());
    };
    match mode.as_str() {
        "help" | "--help" | "-h" => println!("{USAGE}"),
        "fall" if args.len() <= 2 => {
            let q = mesh(args, 1)?;
            println!("Opposed ends. Events in 64 units. Blank bound sampled once per unit.");
            println!("  road   ends off    B alone   last y-    last p-      bound   peak |p|        I64");
            for law in ["ideal", "cold", "warm", "swell", "lag", "flex"] {
                fall(law, [-1, 1], q, false)?
            }
        }
        "trace" if (4..=5).contains(&args.len()) => fall(
            &args[1],
            [value(args, 2, 0)?, value(args, 3, 0)?],
            mesh(args, 4)?,
            true,
        )?,
        "heat" if args.len() <= 2 => heat(mesh(args, 1)?)?,
        "press" if args.len() <= 3 => press(mesh(args, 1)?, value(args, 2, 1000)?)?,
        "sight" if args.len() <= 4 => {
            sight(mesh(args, 1)?, value(args, 2, 0.375)?, value(args, 3, 2)?)?
        }
        "hold" if (2..=4).contains(&args.len()) => {
            let d = value(args, 1, 0u32)?;
            let hot = match args.get(3).map(String::as_str) {
                None | Some("cold") => false,
                Some("hot") => true,
                _ => return Err("use cold or hot"),
            };
            let (w, _) = release(mesh(args, 2)?, d, hot, false)?;
            let r = Reserve::new(&w)?;
            println!(
                "At 32, I = {:.9}, mechanical energy = {:.9}",
                r.origin, r.energy
            );
            match r.guaranteed(u32::MAX - 1) {
                None => println!("No sufficient bound for a central mark at 32."),
                Some(_) if d == 0 => {
                    println!("The two ideal arms protect the central mark indefinitely.")
                }
                Some(t) => {
                    let a = r.through(t);
                    println!("At least {t} further whole units. Central minimum {:.10}, outer maximum {:.10}.",a.centre,a.ends);
                }
            }
        }
        _ => return Err("unknown command or wrong number of arguments"),
    }
    Ok(())
}
fn main() -> ExitCode {
    if let Err(e) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("skein | {e}. Run skein --help for usage.");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
