#![forbid(unsafe_code)]
use aether_foam::*;
use std::io::{self, BufRead, Write};

mod native;
mod process;

fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput,
 "use foam demo | local | processes | [emit] line|ring 3..4096 odd|one|two|lost. Input per front is '.' or repeated 'site amplitude load' triples")
}
fn material(kind: &str) -> io::Result<Material> {
    match kind {
        "odd" => Ok(Material::default()),
        "one" => Ok(Material::engine()),
        "two" => Ok(Material {
            quantum: 9. / 64.,
            ..Material::engine()
        }),
        "lost" => Ok(Material {
            restitution: 0.,
            ..Material::engine()
        }),
        _ => Err(bad()),
    }
}
fn flash(a: f64) -> Beam {
    Beam::new(H * a.abs(), a < 0.)
}
fn size(s: &str) -> io::Result<usize> {
    s.parse()
        .ok()
        .filter(|n| (3..=4096).contains(n))
        .ok_or_else(bad)
}
fn front(line: &str, n: usize) -> io::Result<Vec<(f64, bool)>> {
    let mut out = vec![(0., true); n];
    if line.trim() == "." {
        return Ok(out);
    }
    let mut seen = vec![false; n];
    let mut words = line.split_whitespace().peekable();
    if words.peek().is_none() {
        return Err(bad());
    }
    while let Some(i) = words.next() {
        let i: usize = i.parse().map_err(|_| bad())?;
        let x: f64 = words.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
        let on = match words.next() {
            Some("0") => false,
            Some("1") => true,
            _ => return Err(bad()),
        };
        if !x.is_finite() || x.abs() > 64. || i >= n || seen[i] {
            return Err(bad());
        }
        seen[i] = true;
        out[i] = (x, on)
    }
    Ok(out)
}
fn play(s: &mut Water, data: &[(f64, bool)], emit: bool, out: &mut impl Write) -> io::Result<()> {
    let law = s.material;
    let mut row = Vec::new();
    let bill = s.step(
        |i| (flash(data[i].0), data[i].1),
        |i, y| {
            if let Some(m) = law.eject(y) {
                if emit {
                    writeln!(row, "{} {}", m.x, m.y).unwrap()
                } else {
                    write!(row, " {i}=({},{})", m.x, m.y).unwrap()
                }
            }
        },
    );
    if !emit {
        write!(
            out,
            "{} {} {} {} {}",
            bill.input,
            bill.emitted,
            bill.work,
            bill.recoil,
            s.energy()
        )?;
        row.push(b'\n')
    }
    out.write_all(&row)?;
    out.flush()
}
fn run(edge: &str, n: &str, kind: &str, emit: bool) -> io::Result<()> {
    let b = match edge {
        "line" => Boundary::Open,
        "ring" => Boundary::Ring,
        _ => return Err(bad()),
    };
    let n = size(n)?;
    let mut s = Water::new(n, material(kind)?, b);
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        play(&mut s, &front(&line?, n)?, emit, &mut out)?
    }
    Ok(())
}
fn demo() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for (case, kind, n, edge) in [
        ("Two arrivals", "odd", 64, Boundary::Open),
        ("Ring, lost recoil", "lost", 32, Boundary::Ring),
        ("Ring, returned recoil", "one", 32, Boundary::Ring),
        ("Two actions", "two", 64, Boundary::Open),
    ] {
        writeln!(
            out,
            "{case} / input light work recoil motion [site=(vx,vy)]"
        )?;
        let mut s = Water::new(n, material(kind)?, edge);
        for t in 0..=8 {
            let lamp = match (t, kind) {
                (0, "odd") => "19 4 1",
                (8, "odd") => "35 4 1",
                (0, "two") => "16 4 1 48 -4 1",
                (0, _) => "8 4 1",
                _ => ".",
            };
            play(&mut s, &front(lamp, n)?, false, &mut out)?
        }
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let v: Vec<_> = std::env::args().skip(1).collect();
    match v.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["demo"] => demo(),
        ["processes"] => process::print(true),
        ["local"] => process::print(false),
        ["emit", edge, n, k] => run(edge, n, k, true),
        ["--strip", n, k] => native::serve(size(n)?, material(k)?),
        [edge, n, k] => run(edge, n, k, false),
        _ => Err(bad()),
    }
}
