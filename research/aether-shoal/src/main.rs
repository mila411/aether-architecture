#![forbid(unsafe_code)]
mod process;
mod strip;
use aether_shoal::{bench::*, light::*, *};
use std::io::{self, BufRead, Write};

fn demo() {
    println!("first,second,onsets,pulses,answer,transmitted");
    for a in [false, true] {
        for b in [false, true] {
            let lamps = Lamps::standard(a, b).with_vertical_pilot();
            let mut s = Sheet::new(SAMPLES, Medium::default(), Boundary::Open);
            let mut r = Counter::default();
            let mut output = 0.;
            let mut starts = Vec::new();
            for t in 0..=LAST {
                let (_, bucket) = lamps.receive(&mut s, t);
                let y = bucket.selected;
                output += y;
                if !r.receiving && y > 0. {
                    starts.push(t.to_string());
                }
                r.listen(y);
            }
            let name = |back| if back { "BF" } else { "FB" };
            println!(
                "{},{},{},{},{},{output:.9}",
                name(a),
                name(b),
                starts.join("+"),
                r.pulses,
                r.answer()
            );
        }
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput,
    "shoal [demo|line N|ring N|local|processes], 3 <= N <= 4096, one front per line 'base [site radius amplitude]...', amplitudes in [-64,64]")
}

fn decode(line: &str, n: usize) -> io::Result<(Beam, Vec<Patch>)> {
    let mut words = line.split_whitespace();
    let beam = |raw: Option<&str>| -> io::Result<Beam> {
        let x: f64 = raw.ok_or_else(invalid)?.parse().map_err(|_| invalid())?;
        if !x.is_finite() || x.abs() > 64. {
            return Err(invalid());
        }
        Ok(Beam::new(H * x.abs(), x < 0.))
    };
    let base = beam(words.next())?;
    let mut patches = Vec::new();
    while let Some(c) = words.next() {
        let center = c.parse().map_err(|_| invalid())?;
        let radius = words
            .next()
            .ok_or_else(invalid)?
            .parse()
            .map_err(|_| invalid())?;
        if center >= n || radius >= n {
            return Err(invalid());
        }
        patches.push(Patch {
            center,
            radius,
            beam: beam(words.next())?,
        });
    }
    Ok((base, patches))
}

fn stream(edge: Boundary, n: usize) -> io::Result<()> {
    let mut s = Sheet::new(n, Medium::default(), edge);
    let mut counter = Counter::default();
    let mut out = io::stdout().lock();
    for row in io::stdin().lock().lines() {
        let (base, patches) = decode(&row?, n)?;
        let mut lit = Vec::new();
        let mut bill = s.contact(
            |i| {
                patches
                    .iter()
                    .find(|p| distance(i, p.center, n, edge) <= p.radius)
                    .map_or(base, |p| p.beam)
            },
            |i, y| {
                let e = y.through.energy();
                if e > 0. {
                    lit.push((i, e));
                }
            },
        );
        bill.add(s.advance());
        counter.listen(bill.transmitted);
        write!(
            out,
            "{:e} {:e} {:e} {:e} {:e} {:e} {}",
            bill.input,
            bill.transmitted,
            bill.returned,
            bill.heat,
            bill.escaped,
            s.energy(),
            counter.pulses
        )?;
        for (i, e) in lit {
            write!(out, " {i}={e:e}")?;
        }
        writeln!(out)?;
        out.flush()?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [arg] if arg == "processes" => process::run(true),
        [arg] if arg == "local" => process::run(false),
        [arg, n] if arg == "--strip" => strip::serve(n.parse().map_err(|_| invalid())?),
        [] => {
            demo();
            Ok(())
        }
        [arg] if arg == "demo" => {
            demo();
            Ok(())
        }
        [edge, count] if edge == "line" || edge == "ring" => {
            let n = count.parse().map_err(|_| invalid())?;
            if !(3..=4096).contains(&n) {
                return Err(invalid());
            }
            stream(
                if edge == "line" {
                    Boundary::Open
                } else {
                    Boundary::Ring
                },
                n,
            )
        }
        _ => Err(invalid()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_and_face_are_explicit() {
        let (x, p) = decode("0 20 3 -2", 64).unwrap();
        assert_eq!(x, Beam::OFF);
        assert_eq!(p[0].beam, Beam::new(H * 2., true));
        for row in [
            "",
            "NaN",
            "-inf",
            "0 1 1",
            "0 64 3 1",
            "0 0 64 2",
            "0 2 3 -65",
        ] {
            assert!(decode(row, 64).is_err());
        }
    }
}
