#![forbid(unsafe_code)]
mod process;
use aether_accord::service::Mode;
use aether_accord::{circuit::Circuit, Accord, Ray};
use std::io::{self, BufRead, Write};

fn pair(line: &str) -> io::Result<[Ray; 2]> {
    let mut values = [0.; 8];
    let mut words = line.split_whitespace();
    let bad = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected eight bounded quadratures",
        )
    };
    for x in &mut values {
        *x = words
            .next()
            .ok_or_else(bad)?
            .parse::<f64>()
            .map_err(|_| bad())?;
        if !x.is_finite() || x.abs() > 64. {
            return Err(bad());
        }
    }
    if words.next().is_some() {
        return Err(bad());
    }
    let [a, b, c, d, e, f, g, h] = values;
    Ok([
        Ray::from_components([a, b, c, d]),
        Ray::from_components([e, f, g, h]),
    ])
}

fn ports(mut read: impl FnMut([Ray; 2]) -> [Ray; 2]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let [plus, exit] = read(pair(&line?)?);
        let [a, b, c, d] = plus.components();
        let [e, f, g, h] = exit.components();
        writeln!(out, "{a:e} {b:e} {c:e} {d:e} {e:e} {f:e} {g:e} {h:e}")?;
        out.flush()?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("processes") => process::processes(true),
        Some("local") => process::processes(false),
        Some("--lamp") => process::actor(None),
        Some(name) if Mode::ALL.iter().any(|m| m.name() == name) => {
            process::actor(Mode::ALL.into_iter().find(|m| m.name() == name))
        }
        Some("ports") => {
            let mut pair = Circuit::default();
            ports(|x| {
                let r = pair.contact(x);
                [r.plus, r.minus]
            })
        }
        Some("write") => {
            let mut register = Accord::default();
            ports(|x| {
                let r = register.contact(x);
                [r.ports.plus, r.escaped]
            })
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "accord ports | write | processes | local",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dark_encounter_is_eight_zeros() {
        assert_eq!(pair("0 0 0 0 0 0 0 0").unwrap(), [Ray::default(); 2]);
        for bad in [
            "",
            "0 0",
            "NaN 0 0 0 0 0 0 0",
            "0 0 0 0 0 0 0 0 1",
            "0 0 inf 0 0 0 0 0",
        ] {
            assert!(pair(bad).is_err());
        }
    }
}
