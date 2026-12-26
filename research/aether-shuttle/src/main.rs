#![forbid(unsafe_code)]
use aether_shuttle::{
    clock::{Clock, Dials},
    flight::Span,
    Result,
};
use std::{
    env,
    io::{self, BufRead},
    process::ExitCode,
};
const HELP:&str="shuttle clock U G [N]
shuttle marks left|right U G
shuttle read G < local-positions
U selects a support speed on a family of bridges with round trip 2.
G is the amplitude retained by the contact. G=1 leaves the meters dark.
The clock cut is 64. The marks pipe stops at the eighth local mark or the cut. Default resolution is 256 cells per time unit.";
fn real(s: &str) -> Result<f64> {
    s.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or("expected a finite number")
}
fn show(x: Option<f64>) -> String {
    x.map(|v| format!("{v:.9}")).unwrap_or_else(|| "NA".into())
}
fn read(g: f64) -> Result<()> {
    if !(0.0..=1.).contains(&g) {
        return Err("invalid optical fraction");
    }
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|_| "cannot read positions")?;
        let v = line
            .split_whitespace()
            .map(real)
            .collect::<Result<Vec<_>>>()?;
        let [here, once, twice, thrice] = v.try_into().map_err(|_| "expected four positions")?;
        let d = Dials {
            here,
            once,
            twice,
            thrice,
        };
        if let Some(q) = d.compare(g) {
            println!(
                "mark={here:.4} past={:.8} far={:.8} fraction={:.9}",
                q.sent, q.remote, q.fraction
            );
        } else {
            println!("mark={here:.4} unresolved");
        }
    }
    Ok(())
}
fn job(a: &[String]) -> Result<()> {
    match a.first().map(String::as_str) {
        None | Some("--help") => println!("{HELP}"),
        Some("read") if a.len() == 2 => read(real(&a[1])?)?,
        Some("marks") if a.len() == 4 => {
            let i = match a[1].as_str() {
                "left" => 0,
                "right" => 1,
                _ => return Err(HELP),
            };
            let c = Clock {
                span: Span::family(1., real(&a[2])?),
                through: real(&a[3])?,
                ..Clock::default()
            };
            let r = c.run(256, 64., |_, _, _| {})?;
            for m in r.ticks[i].iter().take(8) {
                let [x, y, z, w] = m.dials.values();
                println!("{x} {y} {z} {w}");
            }
        }
        Some("clock") if matches!(a.len(), 3 | 4) => {
            let n = a
                .get(3)
                .map(|s| s.parse().map_err(|_| "bad grid"))
                .transpose()?
                .unwrap_or(256);
            let c = Clock {
                span: Span::family(1., real(&a[1])?),
                through: real(&a[2])?,
                ..Clock::default()
            };
            let r = c.run(n, 64., |_, _, _| {})?;
            println!(
                "laboratory flights={:?} coast={:.9} limits={:?}",
                c.span.times()?,
                c.coast_speed()?,
                c.travel_limit()
            );
            println!(
                "positions=({:.9}, {:.9}) ticks=({}, {}) road={:.9} paid={:.9} balance={:.2e}",
                r.left.dials.here,
                r.right.dials.here,
                r.ticks[0].len(),
                r.ticks[1].len(),
                r.road,
                r.left.metered + r.right.metered,
                r.peak
            );
            if let (Some(l), Some(s)) = (r.ticks[0].get(7), r.ticks[1].get(7)) {
                println!(
                    "mark=8 skew={:.9} left={} right={}",
                    s.age - l.age,
                    show(l.dials.compare(c.through).map(|x| x.fraction)),
                    show(s.dials.compare(c.through).map(|x| x.fraction))
                );
            }
        }
        _ => return Err(HELP),
    }
    Ok(())
}
fn main() -> ExitCode {
    match job(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
