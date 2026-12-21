#![forbid(unsafe_code)]
use aether_spindrift::{bench::*, *};
use std::io::{self, BufRead, Write};
mod native;
mod process;

fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput,
    "use spindrift demo | local | processes | record BITS | recover | read|count BITS clear|lean|mist|bare | ring SIZE HOPS SINE|pass STOCK. Stock is a comma-separated list of sites, one dose per entry or - for none. Supply . or triples of site amplitude load per contact.")
}

struct Scope {
    out: io::BufWriter<io::Stdout>,
}
impl Scope {
    fn new() -> Self {
        Self {
            out: io::BufWriter::new(io::stdout()),
        }
    }
    fn tick(
        &mut self,
        s: &mut Sheet,
        t: usize,
        front: impl Fn(usize) -> (Beam, bool),
    ) -> io::Result<()> {
        let mut jobs = Vec::new();
        let mut hits = Vec::new();
        s.step(
            front,
            |i, e| {
                if e.paid() {
                    jobs.push(i)
                }
            },
            |i, a| {
                if a.amount > 0 {
                    hits.push((i, a.amount))
                }
            },
        );
        let z = s.state();
        writeln!(
            self.out,
            "{t} paid {jobs:?} deposited by {} {hits:?} loose {} flying {} motion {} heat {}",
            t + 1,
            z.loose,
            z.flying,
            z.motion,
            z.heat
        )?;
        self.out.flush()
    }
}
// This instrument receives only a prepared sheet and the uniform drive.
// It can count the work but cannot re-evaluate the supplied word.
fn count(mut field: Sheet, drive: Comb) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "lag,paid,received_parts,off_phase")?;
    let step = drive.interval();
    let (mut hits, mut extra) = (0, 0);
    for t in 0..=step * (field.sites.len() / drive.pitch + 2) {
        let (mut paid, mut next) = (0, 0);
        field.step(
            |i| {
                if t == 0 {
                    drive.pulse(i)
                } else {
                    (Beam::OFF, true)
                }
            },
            |_, e| paid += usize::from(e.paid()),
            |_, k| next += k.amount,
        );
        if t % step == 0 {
            writeln!(out, "{},{paid},{hits},{extra}", t / step)?;
            extra = 0;
            hits = 0;
        } else {
            extra += paid;
        }
        hits += next;
    }
    out.flush()
}
fn read(bits: &str, name: &str, totals: bool) -> io::Result<()> {
    if !(2..=64).contains(&bits.len()) || !bits.bytes().all(|i| i == b'0' || i == b'1') {
        return Err(bad());
    }
    let drive = Comb::clear(12);
    let c = match name {
        "clear" => drive,
        "lean" => Comb {
            amplitude: 16.,
            sine: 0.125,
            ..drive
        },
        "mist" => Comb {
            amplitude: 32.,
            spread: 1. / 4096.,
            ..drive
        },
        "bare" => Comb {
            spread: 0.125,
            ..Comb::clear(32)
        },
        _ => return Err(bad()),
    };
    let word: Vec<_> = bits.bytes().map(|i| i == b'1').collect();
    let mut s = c.sheet(&word);
    if totals {
        return count(s, c);
    }
    let mut scope = Scope::new();
    for t in 0..=c.interval() * (2 + word.len()) {
        scope.tick(&mut s, t, |i| {
            if t == 0 {
                c.pulse(i)
            } else {
                (Beam::OFF, true)
            }
        })?;
    }
    Ok(())
}
fn front(line: &str, n: usize) -> io::Result<Vec<(Beam, bool)>> {
    let mut x = vec![(Beam::OFF, true); n];
    if line.trim() == "." {
        return Ok(x);
    }
    let mut used = vec![false; n];
    let mut w = line.split_whitespace().peekable();
    if w.peek().is_none() {
        return Err(bad());
    }
    while let Some(i) = w.next() {
        let j: usize = i.parse().map_err(|_| bad())?;
        let a: f64 = w.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
        let on = match w.next() {
            Some("1") => true,
            Some("0") => false,
            _ => return Err(bad()),
        };
        if j >= n || used[j] || !a.is_finite() || a.abs() > 64. {
            return Err(bad());
        }
        used[j] = true;
        x[j] = (Beam::new(H * a.abs(), a < 0.), on);
    }
    Ok(x)
}
fn ring(size: &str, hops: &str, mix: &str, stock: &str) -> io::Result<()> {
    let n = size
        .parse::<usize>()
        .ok()
        .filter(|n| (3..=4096).contains(n))
        .ok_or_else(bad)?;
    let hops = hops
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=8).contains(n))
        .ok_or_else(bad)?;
    let capture = if mix == "pass" {
        Capture::Pass
    } else {
        Capture::Mix(
            mix.parse::<f64>()
                .ok()
                .filter(|z| z.abs() <= 1.)
                .ok_or_else(bad)?,
        )
    };
    let mut s = Sheet::new(
        n,
        Law {
            hops,
            capture,
            ..Law::default()
        },
        0,
    );
    if stock != "-" {
        for item in stock.split(',') {
            let i = item.parse::<usize>().map_err(|_| bad())?;
            s.sites.get_mut(i).ok_or_else(bad)?.loose += DOSE;
        }
    }
    let mut scope = Scope::new();
    for (t, line) in io::stdin().lock().lines().enumerate() {
        let x = front(&line?, n)?;
        scope.tick(&mut s, t, |i| x[i])?;
    }
    Ok(())
}
fn record(bits: &str) -> io::Result<()> {
    if !(4..=19).contains(&bits.len()) || !bits.bytes().all(|b| matches!(b, b'0' | b'1')) {
        return Err(bad());
    }
    let word = bits.bytes().map(|b| b == b'1').collect::<Vec<_>>();
    let key = readout::record(&word);
    let (hits, stock) = key.split_at(bits.len() + 4);
    writeln!(
        io::stdout().lock(),
        "{} {}",
        readout::digits(hits.iter().copied()),
        readout::digits(stock.iter().copied())
    )
}

fn recover() -> io::Result<()> {
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    let fields: Vec<_> = line.split_whitespace().collect();
    let [hits, stock] = fields.as_slice() else {
        return Err(bad());
    };
    let n = stock.len() / 2;
    if !(4..=19).contains(&n) || stock.len() != 2 * n || hits.len() != n + 4 {
        return Err(bad());
    }
    let key: Vec<_> = hits
        .chars()
        .chain(stock.chars())
        .map(|ch| {
            ch.to_digit(32)
                .filter(|&x| x <= n as u32)
                .map(|x| x as u8)
                .ok_or_else(bad)
        })
        .collect::<io::Result<_>>()?;
    let found = readout::candidates(n, &key);
    let mut out = io::stdout().lock();
    writeln!(out, "compatible shapes {}", found.len())?;
    for word in found {
        writeln!(out, "{word:0n$b}")?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["__strip"] => native::worker(),
        ["record", bits] => record(bits),
        ["recover"] => recover(),
        ["local"] => process::run(false),
        ["processes"] => process::run(true),
        ["demo"] => {
            let mut s = prepare("pair");
            let mut scope = Scope::new();
            for t in 0..=18 {
                scope.tick(&mut s, t, |i| input("pair", i, t))?;
            }
            Ok(())
        }
        ["read", bits, kind] => read(bits, kind, false),
        ["count", bits, kind] => read(bits, kind, true),
        ["ring", n, h, z, stock] => ring(n, h, z, stock),
        _ => Err(bad()),
    }
}
