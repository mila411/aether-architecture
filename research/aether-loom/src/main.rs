#![forbid(unsafe_code)]
//! The portable interface is 12 rows of x y a b. Only the preparation
//! knows a launch geometry. The free run needs no experiment metadata.
use aether_loom::{
    cross::{trace, AFTER},
    flight::{exchange, prior, replay, Cord, Windows, N},
    lab::{date, survey, Ring, END, RATE, READ, SPEED},
    probe::check,
    recoil::{first, follow},
    shuttle::{middle, selected, Launch, Trial, WINDOW},
    Motion, Point,
};
use std::io::{self, Read};
const HELP: &str = "loom thermal SEED
loom recoil SEED
loom twins SEED
loom carry SEED DENOM
loom emit SEED DENOM +|-
loom prepare SEED DENOM +|-
loom run < initial.txt
DENOM sets T = 1/DENOM (1 to 1000000), or 0 for a cold line.
Example: loom emit 12331 256 + | loom run";
fn seed(s: &str) -> Result<u64, &'static str> {
    s.parse().map_err(|_| "expected an unsigned seed")
}
fn temperature(s: &str) -> Result<f64, &'static str> {
    match seed(s)? {
        0 => Ok(0.),
        n @ 1..=1_000_000 => Ok(1. / n as f64),
        _ => Err("invalid temperature denominator"),
    }
}
fn direction(s: &str) -> Result<usize, &'static str> {
    match s {
        "+" => Ok(0),
        "-" => Ok(1),
        _ => Err("select + or -"),
    }
}
fn prepare(w: Cord) -> String {
    let m = Motion::new(selected().speed, RATE).unwrap();
    state(prior(&m, w, RATE * WINDOW / READ))
}
fn state(w: Cord) -> String {
    let mut s = String::new();
    for Point { x, y, a, b } in w.0 {
        s += &format!("{x:.17e} {y:.17e} {a:.17e} {b:.17e}\n");
    }
    s
}
fn parse(s: &str) -> Result<Cord, &'static str> {
    let mut w = Cord::straight();
    let mut lines = s.lines();
    let msg = "expected 12 rows of four finite numbers";
    for p in &mut w.0 {
        let mut v = lines.next().ok_or(msg)?.split_whitespace();
        let mut field = || {
            v.next()
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|n| n.is_finite())
                .ok_or(msg)
        };
        *p = Point {
            x: field()?,
            y: field()?,
            a: field()?,
            b: field()?,
        };
        if v.next().is_some() {
            return Err(msg);
        }
    }
    if lines.next().is_some() {
        return Err(msg);
    }
    if w.energy() > 256. || w.sums().iter().any(|s| s.abs() > 1e-9) {
        return Err("expected a closed line with zero momenta and energy at most 256");
    }
    Ok(w)
}
fn run(w: Cord) {
    println!("time,place,side,origin,energy");
    let r = aether_loom::reader::read(w, |t, w, board, quiet| {
        let time = |k: usize| k as f64 / READ as f64;
        if quiet == READ / 2 + 1 {
            println!(
                "{},none,0,{},{:.9}",
                time(t),
                time(t - READ / 2),
                w.energy()
            );
        }
        for (i, r) in board.spot.iter().enumerate() {
            if r.fresh && r.run == READ + 1 {
                println!(
                    "{},{i},{},{},{:.9}",
                    time(t),
                    r.side,
                    time(r.since),
                    w.energy()
                );
            }
        }
    });
    eprintln!(
        "First two records · {}, gap bound {:.6}, gain {:.6}",
        r.result(),
        r.lower,
        r.gain
    );
}
fn twins(n: u64) {
    let Some(s) = first(n, SPEED, RATE) else {
        println!("No new one-unit hold");
        return;
    };
    if s.first.ties > 1 {
        println!("Simultaneous records, no unique source");
        return;
    }
    let r = trace(s, SPEED, RATE, AFTER);
    println!(
        "Source {} side {:+} at {:.4}, next disjoint hold {:?}",
        s.first.i,
        s.first.side,
        s.first.t as f64 / 16.,
        r.later.far
    );
    let Some(p) = r.pair else {
        println!("No matched height at the same energy");
        return;
    };
    println!(
        "Paired release, dates in sixteenths. Old site lost by {} and {}, joint gap ends at {}.",
        date(r.later.collapse),
        date(p.other_collapse),
        date(p.quiet)
    );
    if let Some(f) = p.meet[1] {
        if f.ties > 1 {
            println!("Tied destinations");
            return;
        }
        let c = check(s, p, SPEED, RATE).unwrap();
        println!(
            "Common site {} at +{:.4}, signs {:+} {:+}, first gap lower bound {:.8}",
            f.i,
            f.t as f64 / 16.,
            f.a,
            f.b,
            c.bound
        );
        println!(
            "Minimum earlier and later reserves {:.8} {:.8}, old absent at handoff {}",
            c.previous, c.after, c.absent
        );
    } else {
        println!("No common disjoint record within 48 units");
    }
}
fn carry(n: u64, temp: f64) {
    let c = selected();
    let mid = middle::<N>(c, n, temp, Launch::Both);
    let r = Trial::calculate(c, mid, RATE);
    println!(
        "T={temp}, outcome {}, both gains at least 0.5 and signs distinct {}, both records first on each arm {}",
        r.why, r.paid, r.first
    );
    if !r.paid {
        return;
    }
    let m = Motion::new(c.speed, RATE).unwrap();
    for (j, w) in mid.into_iter().enumerate() {
        let t = Windows::of(r, j, RATE);
        let start = prior(&m, w, t.zero);
        let f = replay(&m, start, t, |_, _| {});
        let (flipped, _) = exchange(&m, f.at_zero, t);
        let time = |k: usize| k as f64 / RATE as f64;
        println!(
            "{} ({:+}) at {:.4}..{:.4} -> {} ({:+}) at {:.4}..{:.4}",
            t.old,
            t.sign,
            time(t.begin),
            time(t.source()),
            t.new,
            t.next,
            time(t.target()),
            time(t.end)
        );
        println!(
            "Replay {}, gap bound {:.6}, gain {:.6} ({:+.6} {:+.6}), reversed after swap {}",
            f.passed(),
            f.bound,
            f.gain,
            f.left,
            f.right,
            flipped > 0.
        );
    }
}
fn execute(args: &[&str]) -> Result<(), &'static str> {
    match args {
        ["--help"] | ["-h"] | [] => println!("{HELP}"),
        ["thermal", s] => {
            let v = survey(Ring::thermal(seed(s)?, 1.), SPEED, RATE, END);
            println!(
                "At release {} places, {} births, longest new hold {:.4} units",
                v.initial,
                v.births,
                v.max_span as f64 / 16.
            );
            println!(
                "First one-unit hold {:?}, shape lost at {}/16 (-1 if unseen)",
                v.first,
                date(v.gone)
            );
        }
        ["recoil", s] => {
            if let Some(v) = first(seed(s)?, SPEED, RATE) {
                if v.first.ties != 1 {
                    println!("No unique first place");
                    return Ok(());
                }
                println!("site,side,arm,loose_tick,lost_tick,work_at_loss,work_total");
                for (kind, k) in [("free", 0), ("early", RATE / 4), ("off", 8 * RATE)] {
                    let a = follow(v, SPEED, RATE, 1., k, 8, |_| {});
                    println!(
                        "{},{},{kind},{},{},{:.9},{:.9}",
                        v.first.i,
                        v.first.side,
                        date(a.loose),
                        date(a.collapse),
                        a.at_loss,
                        a.bill
                    );
                }
            } else {
                println!("No one-unit hold");
            }
        }
        ["twins", s] => twins(seed(s)?),
        ["carry", s, d] => carry(seed(s)?, temperature(d)?),
        ["emit", s, d, a] => {
            let n = seed(s)?;
            let w = middle::<N>(selected(), n, temperature(d)?, Launch::Both)[direction(a)?];
            print!("{}", state(w.rotated((n % N as u64) as usize)));
        }
        ["prepare", s, d, a] => {
            let w = middle::<N>(selected(), seed(s)?, temperature(d)?, Launch::Both)[direction(a)?];
            print!("{}", prepare(w));
        }
        ["run"] => {
            let mut s = String::new();
            io::stdin()
                .take(4097)
                .read_to_string(&mut s)
                .map_err(|_| "could not read initial motion")?;
            if s.len() > 4096 {
                return Err("maximum input length is 4096 bytes");
            }
            run(parse(&s)?);
        }
        _ => return Err(HELP),
    }
    Ok(())
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(e) = execute(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_preparation_needs_only_the_displacements_and_velocities() {
        for w in middle::<N>(selected(), 8192, 1. / 4096., Launch::Both) {
            let p = prepare(w);
            assert_eq!(p.split_whitespace().count(), 48);
            let mut back = parse(&p).unwrap();
            aether_loom::lab::advance(&Motion::new(1., RATE).unwrap(), &mut back, 24 * RATE);
            assert!(back.difference(&w) < 1e-9);
        }
    }
    #[test]
    fn bad_geometry_and_extra_fields_do_not_enter_the_chamber() {
        let s = "0 0 0 0\n".repeat(12);
        assert_eq!(parse(&s), Ok(Cord::straight()));
        for q in ["1", "inf", "NaN", "0 0", ""] {
            assert!(parse(&s.replacen('0', q, 1)).is_err());
        }
        assert!(parse(&(s + "0 0 0 0")).is_err());
        assert!(temperature("1000001").is_err());
        assert!(direction("2").is_err());
    }
}
