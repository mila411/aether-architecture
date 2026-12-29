#![forbid(unsafe_code)]
use aether_drum::{
    apparatus::{belt, write, Exposure, Waiting, BIN, DOSE},
    drum::{Bridge, Profile},
    field::Grid,
    lab::{pair, read, trial},
    marks::{infer, Recorder},
    Result,
};
use std::io::{self, BufRead, Write};

const HELP: &str = "drum order <gap> | read | listen
drum marks <gap> <shift> | infer
drum inspect <gap> <shift> <cut>
drum exchange <extra-flight>";

fn number(s: &str) -> Result<f64> {
    s.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or("expected a finite number")
}
fn energies([a, b]: [f64; 2]) {
    println!("{a} {b}")
}
fn observations(cmd: &str) -> Result<()> {
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|_| "input failed")?;
        let mut parts = line.split_whitespace();
        let [Some(a), Some(b), None] = [parts.next(), parts.next(), parts.next()] else {
            return Err("expected two numbers");
        };
        let (a, b) = (number(a)?, number(b)?);
        if cmd == "infer" {
            let (gap, shift) = infer(a, b)?;
            println!("gap={gap:.6} shift={shift:.6}");
        } else {
            let tag = read([a, b], BIN)?;
            if cmd == "listen" {
                println!("{}", if tag == "tie" { "T" } else { "W" })
            } else {
                println!("{tag}")
            }
        }
    }
    Ok(())
}
fn show(rec: &Recorder, g: Grid) {
    for m in &rec.marks {
        println!(
            "begin={} end={} position={} work={} width={}",
            m.begin as f64 * g.h(),
            m.end as f64 * g.h(),
            m.centre,
            m.work,
            m.width
        );
    }
    if rec.open() {
        println!("mark_in_progress=true")
    }
}
fn run(args: &[&str]) -> Result<()> {
    let grid = Grid::new(64)?;
    match args {
        ["order", gap] => {
            let gap = number(gap)?;
            let f = pair(grid, 1., gap, DOSE, 1.)?;
            energies(trial(f, Profile::Cosine, Bridge::default(), gap.abs() + 1.)?.ports)
        }
        [cmd @ ("read" | "listen" | "infer")] => observations(cmd)?,
        ["marks", g, s] | ["inspect", g, s, _] => {
            let source = Exposure::balanced(number(g)?, number(s)?);
            let cut = if let Some(t) = args.get(3) {
                number(t)?
            } else {
                18.
            };
            let (r, rec) = write(grid, source, belt(), cut)?;
            if args[0] == "marks" {
                let [first, second, ..] = &rec.marks[..] else {
                    return Err("two completed marks required");
                };
                println!("{} {}", first.centre, second.centre);
            } else {
                show(&rec, grid);
                println!(
                    "cost={} left={} right={} work={} de={} dp={}",
                    r.charge.price, r.ports[0], r.ports[1], r.work, r.de, r.dp
                )
            }
        }
        ["exchange", path] => {
            let flight = number(path)?;
            if !(0.25..=16.).contains(&flight) {
                return Err("extra flight outside 0.25..16");
            }
            grid.steps(flight)?;
            let state = Waiting::launch(grid, Exposure::balanced(1., 0.), belt())?;
            energies(state.run.ports);
            io::stdout().flush().map_err(|_| "output failed")?;
            if let Some(line) = io::stdin().lock().lines().next() {
                let line = line.map_err(|_| "input failed")?;
                let (r, rec) = state.finish(line.trim(), flight)?;
                let [first, second, ..] = &rec.marks[..] else {
                    return Err("too few marks");
                };
                println!(
                    "one={} two={} count={} open={} work={} extra_cost={} de={} dp={}",
                    first.centre,
                    second.centre,
                    rec.marks.len(),
                    rec.open(),
                    r.work,
                    r.charge.price,
                    r.de,
                    r.dp
                );
            }
        }
        _ => return Err(HELP),
    }
    Ok(())
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(2)
    }
}
