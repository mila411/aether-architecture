#![forbid(unsafe_code)]
use aether_felt::{
    bench::{standard, Cut, Window, MARK},
    source::fresh,
};
use aether_harp::Result;
use aether_witness::bench::History;
use std::{env, process::ExitCode};

const HELP: &str =
    "felt run|trace live|once|late|bare plain|hold|echo|shed|pair|fork PREPARATION [q]
PREPARATION = main|empty|reverse or, on a single branch, tail|both|opposite|later|mirror
Copy the positive retreat in shed with omit|keep|before|after|flip|strict|mute.
q = 2, 4 (default), 8, 16, 32, 64, 128 or 256 steps per section after impact.";

fn run() -> Result<()> {
    let a: Vec<_> = env::args().skip(1).collect();
    if matches!(a.first().map(String::as_str), Some("-h" | "--help")) {
        println!("{HELP}");
        return Ok(());
    }
    if !(4..=5).contains(&a.len()) || !matches!(a[0].as_str(), "run" | "trace") {
        return Err(HELP);
    }
    let history = History::parse(&a[1])?;
    let device = &a[2];
    let case = &a[3];
    let q = a
        .get(4)
        .map_or(Ok(4), |s| s.parse().map_err(|_| "invalid q"))?;
    let cut = Cut::ALL
        .into_iter()
        .find(|c| c.name() == case)
        .unwrap_or(Cut::Intact);
    if cut != Cut::Intact && device != "shed" {
        return Err("use shed for copy controls");
    }
    let (strike, press) = fresh(history)?;
    if strike.tick == 0 {
        return Err("no first strike");
    }
    let t = standard(
        device,
        if cut == Cut::Intact { case } else { "main" },
        q,
        strike.speed,
    )?;
    let window = if cut == Cut::Intact {
        None
    } else {
        Some(Window::new(t, &t.run()?)?)
    };
    let trace = a[0] == "trace";
    if trace {
        println!("tick,section,A,padA,B,padB,C,padC,into_A,into_B,into_padB,into_C,sent,removed")
    }
    let r = t.observe(
        |j| window.map_or(1., |w| w.factor(cut, j)),
        |j, f, z| {
            if !trace {
                return;
            }
            print!("{j},{}", j as f64 / q as f64);
            for y in f.sites() {
                print!(",{:e},{:e}", y.x[0] / MARK, y.x[1] / MARK)
            }
            for a in z.incoming {
                print!(",{a:e}")
            }
            println!(",{:e},{:e}", z.sent, z.removed)
        },
    )?;
    if trace {
        return Ok(());
    }
    println!("{} {device} {case}   q={q}   press section={}   optical strike tick={} / 256   delivered speed={:.10e}",history.name(),press.unwrap_or_default(),strike.tick,t.speed);
    if let Some(w) = window {
        println!(
            "bench window ({},{}]   branch flight={} ticks",
            w.peak, w.blank, w.flight
        )
    }
    println!("Mechanical ticks from impact, zero date means absent. Displacement in marks.");
    for (i, name) in ["A", "B", "C"].into_iter().enumerate() {
        let m = r.marks[i];
        let y = r.end[i];
        println!("{name}  first={}  first_blank={}  entries={}  last_motion={}  min={:.8}  max={:.8}  end={:+.8}  pad={:+.8}",m.start,m.leave,m.entries,m.active,m.low/MARK,m.high/MARK,y.x[0]/MARK,y.x[1]/MARK)
    }
    println!("A return={}  B arrival={}  C arrival={}  certified fixed={}  A exact reset before return={}",r.near,r.far,r.first_arrival,r.fixed,r.former_reset);
    println!("initial={:.9e}  stored={:.9e}  dry={:.9e}  slip={:.9e}  numerical={:.9e}  removed={:.9e}  balance={:.3e}",r.initial,r.stored,r.dry,r.slip,r.numerical,r.removed,r.residual);
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(s) => {
            eprintln!("{s}");
            ExitCode::FAILURE
        }
    }
}
