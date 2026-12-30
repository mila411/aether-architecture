#![forbid(unsafe_code)]
use aether_stylus::{
    bench::{rate, History, Watch, MARK},
    circuit::{fresh, Road},
    optical::{self, Trial},
    relay, twins,
};
use std::{env, process::ExitCode};
fn help() {
    println!(
        "stylus [trace] twins NAME [MODE] [Q]
stylus [trace] wire LOAD [Q]
stylus [trace] light level|round ROW [MODE] [Q] [bare|live|once|late]
Use 'stylus demo' for the three main comparisons.
Names   {}
Mounts  {}
Loads   {}
Paths   {}
Rows 1..3584 in level.csv or round.csv. The default mode is normal.
Q = 2, 4, 8, 16, 32, 64 or 128. Default 4. Each time unit has 64 Q steps.
Summaries use marks and marks squared. Raw CSV uses simulation units.
Zero event dates can mean initially present or never observed.",
        twins::NAMES.join(" "),
        twins::MODES.join(" "),
        relay::MODES.join(" "),
        optical::MODES.join(" ")
    )
}
fn watch(k: &str, w: Watch) {
    let [x, y, d] = w.end.y.map(|v| v / MARK);
    println!(
        "{k}   x {x:+.6}   y {y:+.6}   g {:+.6}   d {d:+.6}",
        w.end.gap() / MARK
    );
    println!("  first touch {}, release {}, next {}. Hand lost {}, back {}. Gap lost {}, back {}. Detector entered {}, lost {}.",w.first,w.open,w.next,w.x.loss,w.x.again,w.g.loss,w.g.again,w.d.first,w.d.loss);
    println!("  initial energy {:.8}, dry heat {:.8}, integration loss {:.8}, port slip {:.8}, energy residual {:.2e}",w.e0/MARK/MARK,w.dry.iter().sum::<f64>()/MARK/MARK,w.numerical/MARK/MARK,w.slip/MARK/MARK,w.residual[0]/MARK/MARK)
}
type Result<T> = std::result::Result<T, &'static str>;
fn command(args: &[&str], trace: bool) -> Result<()> {
    let get = |k, d| args.get(k).copied().unwrap_or(d);
    let mesh = |k| {
        let q = get(k, "4").parse().map_err(|_| "bad mesh")?;
        rate(q)?;
        Ok::<_, &str>(q)
    };
    match args {
        ["twins", name, ..] if args.len() <= 4 => {
            let mode = get(2, "normal");
            let q = mesh(3)?;
            if trace {
                println!("tick,x,y,g,d,j,other_x,other_y,other_g,other_d,other_j")
            }
            let r = twins::compare(name, mode, q, |i, [a, b], p| {
                if trace {
                    println!(
                        "{i},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",
                        a.y[0],
                        a.y[1],
                        a.gap(),
                        a.y[2],
                        p[0].touch,
                        b.y[0],
                        b.y[1],
                        b.gap(),
                        b.y[2],
                        p[1].touch
                    )
                }
            })?;
            if !trace {
                println!("{name} / {mode} / q={q}    peak gap difference {:.8}, gap sign differences {}, first different detector sign {}",r.max_gap/MARK,r.difference,r.first_distinct);
                watch("H", r.read[0]);
                watch("R", r.read[1]);
                println!("  static at {} and {}", r.read[0].held, r.read[1].held)
            }
        }
        ["wire", name, ..] if args.len() <= 3 => {
            let (f, l) = relay::assembly(name)?;
            let q = mesh(2)?;
            if trace {
                println!("tick,g,d,out,far,other_g,other_d,other_out,other_far")
            }
            let r = relay::compare(f, l, q, 96, |i, [a, b], p| {
                if trace {
                    println!(
                        "{i},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",
                        a.near().gap(),
                        a.near().y[2],
                        p[0].sent[0],
                        a.far().y,
                        b.near().gap(),
                        b.near().y[2],
                        p[1].sent[0],
                        b.far().y
                    )
                }
            })?;
            if !trace {
                println!(
                    "{name} / q={q}    peak gap difference {:.8}, flight {}, last {}",
                    r.errors[0] / MARK,
                    l.length * q,
                    r.last
                );
                for (k, u) in ["H", "R"].into_iter().zip(r.sides) {
                    watch(k, u.near);
                    println!("  sent, arrived, moved, back {:?}. Distant mark {:+.6}, entries {}, fixed {}, residual {:.2e}",u.dates,u.last/MARK,u.far.entries,u.fixed(),u.residual/MARK/MARK);
                }
            }
        }
        ["light", path, id, ..] if args.len() <= 6 => {
            let road = Road::parse(path)?;
            let row = id.parse().map_err(|_| "bad hardware row")?;
            let q = mesh(4)?;
            let mode = get(3, "normal");
            let h = History::parse(get(5, "bare"))?;
            let speed = fresh(h)?.0.speed;
            let t = Trial {
                road,
                row,
                q,
                speed,
                duration: if h == History::Bare && mode != "cross" {
                    192
                } else {
                    64
                },
            };
            if trace {
                println!("tick,x,y,g,d,arrival,sent,answer")
            }
            let r = t.run(mode, |i, s, f| {
                if trace {
                    println!(
                        "{i},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",
                        s.y[0],
                        s.y[1],
                        s.gap(),
                        s.y[2],
                        f.incident,
                        f.c.sent[1],
                        f.answer
                    )
                }
            })?;
            if !trace {
                println!("{path} {row} / {mode} / {} / q={q}    first incident {}, first answer {}, last {}",h.name(),r.ledger.first,r.first_answer,r.until);
                watch("C", r.ledger.c);
                if let Some(b) = r.other {
                    watch("Other C", b.c)
                }
                println!(
                    "  fixed by the closed-road bound {}. Global residual {:.2e}",
                    r.bound.is_some_and(|l| l.slack > 0.),
                    r.ledger.errors[0] / MARK / MARK
                )
            }
        }
        _ => return Err("use stylus --help"),
    }
    Ok(())
}
fn run() -> Result<()> {
    let a = env::args().skip(1).collect::<Vec<_>>();
    let args = a.iter().map(String::as_str).collect::<Vec<_>>();
    match args.as_slice() {
        [] | ["--help"] => {
            help();
            Ok(())
        }
        ["demo"] => {
            for line in [
                "wire short",
                "twins give normal",
                "twins give open",
                "light level 3327",
                "light level 3327 cut",
            ] {
                command(&line.split_whitespace().collect::<Vec<_>>(), false)?
            }
            Ok(())
        }
        ["trace", rest @ ..] => command(rest, true),
        _ => command(&args, false),
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("stylus: {e}");
            ExitCode::FAILURE
        }
    }
}
