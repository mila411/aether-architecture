#![forbid(unsafe_code)]
use aether_murmur::{
    lab::Blank,
    output::{Hardware, Machine},
    shell::{entries, tail},
    Chamber, Material, State, A,
};
use std::process::ExitCode;

const HELP: &str = "Murmur · 32 steps per unit, 222 internal masses
  murmur write like|reverse|unlike|alone|twice CUT [MASK]
  murmur blank whole|seated|bath SEED
  murmur odds
  murmur marks
CUT is 0 (intact), 16, 32, 64 or 128. After a cut, MASK from 0 to 511
reverses entire thermal columns with bit 0 at A and bit 8 at C.
A blank costs the heat left by like ends at 32. Try whole 6699,
bath 12748, then bath 0. The times below are lab observations.";

fn show(w: &Chamber, what: &str, mut z: State, time: usize) {
    let e = z.energy();
    let h = w.heat(&z);
    let marks = w.watch(&mut z, w.rate() * time);
    println!(
        "{what:16}  E {e:10.6}  internal {h:10.6}  error {:10.3e}",
        z.energy() - e
    );
    for (name, m) in ["hand", "load"].into_iter().zip(marks) {
        let at = |n: Option<usize>| {
            n.map_or("-".to_string(), |i| {
                format!("{:.5}", i as f64 / w.rate() as f64)
            })
        };
        let s = m.first.map_or(0, |(_, s)| s);
        println!(
            " {name} peak {:+10.6} at {:>10}   first {:>10} ({s:+})   quiet {:>10}   return {:>10}",
            m.peak,
            at(Some(m.when)),
            at(m.first.map(|p| p.0)),
            at(m.quiet),
            at(m.again)
        );
    }
}
fn report(w: &Chamber, z: State, time: usize) -> Result<(), &'static str> {
    println!("Two copies for {time} units. No new input.");
    show(w, "Free springs", z.clone(), time);
    let e = z.energy();
    let mut m = Machine::new(w, z, Hardware::default())?;
    let mut first = [None; 2];
    for tick in 1..=time * w.rate() {
        for (i, d) in m.step().into_iter().enumerate() {
            if d > 0. {
                first[i].get_or_insert(tick);
            }
        }
    }
    println!("With two cold masses at 1.5");
    for (i, name) in ["minus", "plus"].into_iter().enumerate() {
        let t = first[i].map_or("-".to_string(), |n| {
            format!("{:.5}", n as f64 / w.rate() as f64)
        });
        println!(
            " {name:5} first touch {t:>10}   kinetic {:12.9}   out of reach {}",
            m.travel()[i],
            m.clear()[i]
        );
    }
    println!(
        "Chamber {:.9}   contact {:.9}   budget error {:.3e}",
        m.state().energy(),
        m.contact(),
        m.energy() - e
    );
    Ok(())
}
fn dose(w: &Chamber) -> f64 {
    let mut x = w.pair(1, 1);
    w.run(&mut x, 32 * w.rate());
    w.heat(&x)
}
fn run() -> Result<(), &'static str> {
    let w = Chamber::new(Material::default(), 32, false)?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["--help"] | ["-h"] => println!("{HELP}"),
        ["marks"] => {
            for (s, a, c) in [("like", 1, 1), ("unlike", 1, -1), ("alone", 1, 0)] {
                show(&w, s, w.pair(a, c), 256);
                for stop in [16, 32, 64, 128] {
                    let mut z = w.pair(a, c);
                    w.run(&mut z, stop * w.rate());
                    w.rest(&mut z);
                    show(&w, &format!("{s} at {stop}"), z, 128);
                }
            }
        }
        ["write", src, cut, extra @ ..] if extra.len() <= 1 => {
            let mut x = match *src {
                "like" => w.pair(1, 1),
                "reverse" => w.pair(-1, -1),
                "unlike" => w.pair(1, -1),
                "alone" => w.pair(1, 0),
                "twice" => w.single(A, 20.),
                _ => return Err("unknown preparation"),
            };
            let cut = cut.parse().map_err(|_| "invalid cut")?;
            let mask: usize = extra
                .first()
                .unwrap_or(&"0")
                .parse()
                .map_err(|_| "invalid mask")?;
            if !matches!(cut, 0 | 16 | 32 | 64 | 128) || mask >= 512 || (cut == 0 && mask != 0) {
                return Err("invalid cut or mask");
            }
            if cut != 0 {
                w.run(&mut x, cut * w.rate());
                let debit = w.rest(&mut x);
                w.flip(&mut x, mask);
                println!("Cleared at {cut}   exported {debit:.9}   branch mask {mask}");
            }
            report(&w, x, if cut == 0 { 256 } else { 128 })?;
        }
        ["blank", kind, seed] => {
            let prep = match *kind {
                "whole" => Blank::Whole,
                "seated" => Blank::Seated,
                "bath" => Blank::Bath,
                _ => return Err("unknown blank"),
            };
            let z = w.sample(prep, seed.parse().map_err(|_| "invalid seed")?, dose(&w));
            report(&w, z, 128)?;
        }
        ["odds"] => {
            let e = dose(&w);
            println!("Whole chamber at E={e:.12}. Both signs. Upper bound includes all load substeps through 128.");
            for h in [0.75, 1., 1.25, 1.5] {
                let p = tail(w.size(), e, 1., h);
                let per: f64 = w
                    .tip_angles()
                    .iter()
                    .map(|&a| entries(w.size(), e, h, a))
                    .sum();
                println!(
                    "Extension {h:4}   single {p:.9e}   at least one <= {:.9e}",
                    (p + 128. * w.rate() as f64 * per).min(1.)
                );
            }
        }
        _ => return Err("unknown command or wrong argument count"),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}\n{HELP}");
            ExitCode::FAILURE
        }
    }
}
