#![forbid(unsafe_code)]
use aether_trestle::{
    bench::{fresh, other, preset, History, Reading, CASES, COMMON, MARK, RETURNS},
    bound::{compare, hull, quiet_margin},
    scale::{Charge, Scales},
};
use std::{env, process::ExitCode};
fn help() {
    println!(
        "trestle run|trace CASE [Q] [live|once|late|bare] [DURATION]
trestle scale rise|fall [Q] [SCALE_STIFFNESS]
Q = steps per section, one of 2,4,8,16,32,64,128. Defaults are 4, bare and 64 time units.
Cases: {}
Return experiments: {}
Equal supports at C and mass controls: {}
The omit, only, flip, no_retreat, level_only and level_omit controls use a positive strike.
Motion is in simulation units in trace. Readout summaries use marks.",
        CASES.join(", "),
        RETURNS.join(", "),
        COMMON.join(", ")
    )
}
fn run() -> Result<(), &'static str> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args == ["--help"] {
        help();
        return Ok(());
    }
    if args.len() < 2 || args.len() > 5 {
        return Err("use --help");
    }
    let case = args[1].as_str();
    let q = match args.get(2) {
        Some(x) => x.parse::<usize>().map_err(|_| "bad mesh")?,
        None => 4,
    };
    if !matches!(q, 2 | 4 | 8 | 16 | 32 | 64 | 128) {
        return Err("bad mesh");
    }
    let trace = match args[0].as_str() {
        "scale" => {
            if args.len() > 4 {
                return Err("too many arguments");
            }
            let k = match args.get(3) {
                Some(x) => x.parse::<f64>().map_err(|_| "bad stiffness")?,
                None => 1.,
            };
            let charge = match case {
                "rise" => Charge::Empty,
                "fall" => Charge::Loaded,
                _ => return Err("select rise or fall"),
            };
            let mut a = Scales::new(charge, k, 64 * q)?;
            println!("tick,hand1,ruler1,gap1,hand2,ruler2,gap2");
            for i in 0..=6 * 64 * q {
                if i > 0 {
                    a.advance()?
                }
                let [x, y] = a.state;
                println!(
                    "{i},{:e},{:e},{:e},{:e},{:e},{:e}",
                    x.y[0],
                    x.y[1],
                    x.gap(),
                    y.y[0],
                    y.y[1],
                    y.gap()
                );
            }
            return Ok(());
        }
        "run" => false,
        "trace" => true,
        _ => return Err("use --help"),
    };
    let history = History::parse(args.get(3).map_or("bare", String::as_str))?;
    let (strike, _) = fresh(history)?;
    let mut t = preset(case, q, strike.speed)?;
    if let Some(n) = args.get(4) {
        t.duration = n.parse().map_err(|_| "bad duration")?
    }
    if trace {
        println!(
            "tick,B_hand_rel,B_scale_rel,B_foot,C_hand_rel,C_scale_rel,C_foot,inlet,direct,beam,sent,foot_push"
        )
    }
    let mut gap = [Reading::default(); 3];
    let (w, r) = t.record(|i, w, x| {
        let y = w.sites();
        for (a, s) in gap.iter_mut().zip(y) {
            a.see(i, other(s))
        }
        if trace {
            let [_, b, c] = y;
            println!(
                "{i},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",
                b.y[0],
                b.y[1],
                b.origin,
                c.y[0],
                c.y[1],
                c.origin,
                x.incoming[1][0],
                x.incoming[2][0],
                x.incoming[2][2],
                x.sent,
                x.flow[1].push()
            )
        }
    })?;
    if trace {
        return Ok(());
    }
    println!(
        "{} {case} q={q} optical tick={} launch speed={:e}",
        history.name(),
        strike.tick,
        t.launch.speed
    );
    println!("Mechanical ticks from impact. Zero dates denote absence. Positions in marks.");
    println!(
        "release={} lift={} first direct terminal={} coupled={} first support arrival={}",
        t.release, t.lift, r.dates[1], r.dates[4], r.dates[3]
    );
    for (i, label) in ["A", "B", "C"].iter().enumerate() {
        let a = r.read[i];
        let s = r.end[i];
        println!("{label}  first={} blank={} hand-foot={:+.8} hand-ruler={:+.8} foot={:+.8} first gap={} gap blank={}",a.first,a.blank,s.y[0]/MARK,s.gap()/MARK,s.origin/MARK,gap[i].first,gap[i].blank)
    }
    let [dry, slip, num, removed, impulse] = r.bills;
    println!("dry={dry:e} slip={slip:e} numerical={num:e} removed={removed:e} diverted impulse={impulse:e}");
    println!(
        "initial E,P={:?} final E,P={:?} residuals={:?}",
        r.initial,
        r.final_totals,
        r.balance()
    );
    let horizon = t.rate() * t.duration;
    if matches!(case, "only" | "level_only") {
        if r.win.valid() && horizon >= r.win.blank + t.layout.flight(t.rate()) {
            println!(
                "C quiet margin with continued interception={:?}",
                quiet_margin(&w)
            );
        }
    } else if horizon
        >= t.release
            .max(t.lift)
            .max(if RETURNS.contains(&case) { 21 } else { 8 } * t.rate())
    {
        let b = compare(&w)?;
        println!(
            "With no further input, B and C bands={:?}, {:?}, C stick margin={:?}, joint stick={}",
            b.band(1, MARK),
            b.band(2, MARK),
            b.c_margin,
            hull(&w).is_some_and(|v| v.holds())
        );
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(s) => {
            eprintln!("trestle: {s}");
            ExitCode::FAILURE
        }
    }
}
