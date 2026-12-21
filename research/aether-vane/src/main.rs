#![forbid(unsafe_code)]
mod process;
mod worker;
use aether_vane::*;
use std::io::{self, BufRead, Write};

/// One contact per line. The three input mouths have identical status.
fn stream(gain: f64) -> io::Result<()> {
    let mut b = Vane::new(gain);
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        let bad = || {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected twelve finite quadratures in [-64,64]",
            )
        };
        let mut raw = line.split_whitespace();
        let mut a = [[0f64; 4]; 3];
        for v in a.iter_mut().flatten() {
            *v = raw.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
            if !v.is_finite() || v.abs() > 64. {
                return Err(bad());
            }
        }
        if raw.next().is_some() {
            return Err(bad());
        }
        let y = b.contact(a.map(Ray::from_components));
        for z in y.light {
            for v in z.components() {
                write!(out, "{v:e} ")?;
            }
        }
        writeln!(out, "{:e}", y.heat)?;
        out.flush()?;
    }
    Ok(())
}

/// A supply and a meter outside the operating junction. Never reset it.
fn demo() {
    println!("first,second,second_output,first_return,last_return,final_gap");
    for i in [1, 2] {
        for j in [1, 2] {
            let mut b = Vane::new(-1.);
            let mut output = 0.;
            for first in [i, j] {
                output = 0.;
                for n in 0..1033 {
                    let mut x = QUIET;
                    if n == 0 {
                        x[first] = H * 8.;
                    }
                    if n == 8 {
                        x[3 - first] = H * 8.;
                    }
                    output += b.contact(x).light[0].energy();
                }
            }
            let mut readings = [0.; 512];
            for r in &mut readings {
                for n in 0..512 {
                    *r += b
                        .contact(if n == 0 { [H, DARK, DARK] } else { QUIET })
                        .light[0]
                        .energy();
                }
            }
            println!(
                "{i},{j},{output:.8},{:.8},{:.8},{:.8}",
                readings[0],
                readings[511],
                b.mouths[1].q - b.mouths[2].q
            );
        }
    }
}

fn main() -> io::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--body") => worker::actor(),
        Some("processes") => process::processes(true),
        Some("local") => process::processes(false),
        Some("ports") => stream(-1.),
        Some("demo") | None => {
            demo();
            Ok(())
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "vane [demo|ports|local|processes]",
        )),
    }
}
