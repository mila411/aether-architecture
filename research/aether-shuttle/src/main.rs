#![forbid(unsafe_code)]
mod commands;
mod history;
use aether_shuttle::{
    clock::{Clock, Dials},
    combined::{joint, Method},
    echo::{balance, circulate, infer, Mirror, Pulse, Reading, Train},
    flight::Span,
    Result,
};
use std::{
    env,
    io::{self, BufRead},
    process::ExitCode,
};
const HELP:&str="shuttle race U [PRICE FEE [N]]
shuttle card left|right U [FEE] | shuttle judge left|right
shuttle history U GAIN BEND [FEE [MARKS [N]]] | shuttle judge left [FEE]
shuttle end left|right U PITCH [FEE]
shuttle stream raw|return left|right U PITCH [FEE]
shuttle span RIG INPUT HALF_TRIP ports|joined PRICE FEE [N]
shuttle dark keep|reverse|relight
shuttle meter U one|two MARKS GAIN BEND | shuttle weigh
shuttle tip MIRROR | shuttle far 0.5
shuttle clock U G [N]
shuttle marks left|right U G
shuttle read G < local-positions
shuttle probe MIRROR SHARE | shuttle infer SHARE
shuttle ring MIRROR | shuttle infer 0.5
shuttle balance MIRROR [REFLECTION]
shuttle joint MIRROR ring|servo PITCH
shuttle wire MIRROR PITCH
Race defaults are PRICE=0.375, FEE=0.015625, PITCH=3, N=256. End and stream take pitches 1-4.
RIG includes whorl, angles, free, damped, moving and fixed.
INPUT is level, reversed, closed, clipped or crossed. N must resolve both flights.
MIRROR is moving, twin, soft or brake. A stepped layer is available for probe.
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
fn print_meter(d: Reading) {
    let [a, b, c, d] = d.values();
    println!("{a} {b} {c} {d}");
}
fn infer_pipe(share: f64) -> Result<()> {
    if !(share > 0. && share <= 1.) {
        return Err("no optical sample");
    }
    let mut rs = vec![];
    for line in io::stdin().lock().lines() {
        if rs.len() >= 64 {
            return Err("too many optical samples");
        }
        let l = line.map_err(|_| "cannot read echo")?;
        let v = l.split_whitespace().map(real).collect::<Result<Vec<_>>>()?;
        let [launch, expense, stroke, paid] =
            v.try_into().map_err(|_| "expected four local readings")?;
        rs.push(Reading {
            launch,
            expense,
            stroke,
            paid,
        });
        match infer(&rs, share) {
            Some(r) if r.accepted() => println!(
                "samples={} drift={:.9} mobility={:.9} residual={:.3e}",
                rs.len(),
                r.drift,
                r.mobility,
                r.residual
            ),
            Some(r) => println!("samples={} rejected residual={:.9}", rs.len(), r.residual),
            None => println!("samples={} unresolved", rs.len()),
        }
    }
    Ok(())
}
fn job(a: &[String]) -> Result<()> {
    match a.first().map(String::as_str) {
        None | Some("--help") => println!("{HELP}"),
        Some("read") if a.len() == 2 => read(real(&a[1])?)?,
        Some("card" | "history") => history::send(a)?,
        Some("judge") if matches!(a.len(), 2 | 3) => {
            history::judge(&a[1], a.get(2).map(|s| real(s)).transpose()?)?
        }
        Some("infer") if a.len() == 2 => infer_pipe(real(&a[1])?)?,
        Some("probe") if a.len() == 3 => {
            let m = Mirror::named(&a[1])?;
            let mut t = Train::default();
            for pulse in [Pulse::FIRST, Pulse::CHALLENGE, Pulse::THIRD] {
                print_meter(m.send(&mut t, pulse, real(&a[2])?)?.meter);
            }
        }
        Some("ring") if a.len() == 2 => {
            for b in circulate(Mirror::named(&a[1])?, 0.5, 12)? {
                print_meter(b.echo.meter)
            }
        }
        Some("balance") if matches!(a.len(), 2 | 3) => {
            let r = a.get(2).map(|x| real(x)).transpose()?.unwrap_or(0.5);
            let xs = balance(Mirror::named(&a[1])?, r, 1. / 128., 36)?;
            let v = xs.last().unwrap();
            println!(
                "launches={} expense={:.7} intensity={:.9} mismatch={:.3e} drift={}",
                xs.len(),
                xs.len() as f64 / 64.,
                v.intensity,
                v.difference,
                show(v.inference)
            );
        }
        Some("joint") if a.len() == 4 => {
            let j = joint(
                Mirror::named(&a[1])?,
                Method::named(&a[2])?,
                a[3].parse().map_err(|_| "bad mark")?,
                256,
            )?;
            let c = j.local;
            println!(
                "reading={} sent={:.9} remote={:.9} midpoint={:.9} drift={} assigned={}",
                j.mark,
                c.past,
                c.far,
                c.midpoint,
                show(c.estimate),
                show(c.assigned)
            );
            println!("audit actual={:.9} start={:.8} estimate_at={} read_at={:.8} stroke_at={} work={:.9} reserve={:.9}",j.actual,j.start,show(j.ready),j.read_at,show(j.work_at),j.accumulated,j.reserve);
        }
        Some("wire") if a.len() == 3 => {
            let j = joint(
                Mirror::named(&a[1])?,
                Method::Ring,
                a[2].parse().map_err(|_| "bad mark")?,
                256,
            )?;
            for s in j.wire()?.chars() {
                println!("{s}")
            }
        }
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
            if r.uncertain[i] && r.ticks[i].len() < 8 {
                return Err("unresolved pitch crossing");
            }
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
            if r.uncertain.iter().any(|x| *x) {
                println!("unresolved crossings={:?}", r.uncertain);
            }
            if let (Some(l), Some(s)) = (r.ticks[0].get(7), r.ticks[1].get(7)) {
                println!(
                    "mark=8 skew={:.9} left={} right={}",
                    s.age - l.age,
                    show(l.dials.compare(c.through).map(|x| x.fraction)),
                    show(s.dials.compare(c.through).map(|x| x.fraction))
                );
            }
        }
        _ => commands::bridge(a)?,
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
