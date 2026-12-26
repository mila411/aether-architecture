#![forbid(unsafe_code)]
use aether_selvage::{
    arc::{overlap, wind, View},
    experiment::{horizon, listen, rig, wire, MARGIN},
    load::Installation,
    solver::{Curve, Sampling},
    source::{Source, Stroke},
    Pair, Result,
};
use aether_whorl::light::Past;
const HELP:&str="selvage ports|drag|wire RIG plus|minus STROKE [COST [ALPHA BETA [AMPLITUDE WITNESS]]]
RIG     whorl paths divider twist angles aligned free damped moving twin still held copy fixed fixed-copy
STROKE  level reversed closed clipped crossed
COST    optical energy per completed stroke (default zero)
ALPHA BETA  absolute initial angles in radians (default belongs to rig)
AMPLITUDE WITNESS  later field magnitude and radius on Whorl (default 0.125 0)
wire    drag installation, one external tick at age 60, anonymous paid arrivals
Additional experiments\n    selvage film moving|twin U ROTATION STRENGTH TAPER N DIGITS\n    selvage replay U N DIGITS\n    selvage infer < positions
    selvage curve SOURCE U all|gaps|motion N DIGITS SCALE_B SCALE_C [SPAN]
    SOURCE moving twin replay taper ramp crossed closed closed-minus clipped level reversed
    selvage recoil < positions-with-extensions
    selvage overlap < positions-with-extensions
    selvage ruler GAIN KNEE < positions-with-extensions
Examples
    selvage ports moving plus level
    selvage ports twin plus level
    selvage ports damped plus level 0 0.7853981633974483 0
    selvage drag free minus reversed 0.03125
    selvage wire free plus reversed 0.03125";
fn parse(s: &str) -> Result<f64> {
    s.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or("expected a finite number")
}
fn time(x: Option<f64>) -> String {
    x.map_or("NA".to_owned(), |v| format!("{v:.8}"))
}
fn show<const N: usize>(data: impl Iterator<Item = [f64; N]>) -> Result<()> {
    use std::io::Write;
    let mut w = std::io::BufWriter::new(std::io::stdout().lock());
    for frame in data {
        for (j, x) in frame.iter().enumerate() {
            let sep = if j == 0 { "" } else { " " };
            write!(w, "{sep}{x}").map_err(|_| "output error")?;
        }
        writeln!(w).map_err(|_| "output error")?;
    }
    w.flush().map_err(|_| "output error")
}

fn read<const N: usize, T>(limit: usize, view: impl Fn([f64; N]) -> Result<T>) -> Result<Vec<T>> {
    use std::io::BufRead;
    let mut snapshots = vec![];
    for line in std::io::stdin().lock().lines() {
        if snapshots.len() >= limit {
            return Err("too many samples");
        }
        let v = line
            .map_err(|_| "input error")?
            .split_whitespace()
            .map(parse)
            .collect::<Result<Vec<_>>>()?;
        snapshots.push(view(
            v.try_into().map_err(|_| "wrong number of positions")?,
        )?);
    }
    Ok(snapshots)
}
fn job() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--help"] || args.is_empty() {
        println!("{HELP}");
        return Ok(());
    }
    if args.first().map(String::as_str) == Some("ruler") && args.len() == 3 {
        let gain = parse(&args[1])?;
        let knee = parse(&args[2])?;
        let curve = read(16385, View::from_values)?;
        let scaled = curve
            .into_iter()
            .map(|v| v.graduated(gain, knee))
            .collect::<Result<Vec<_>>>()?;
        return show(scaled.into_iter().map(View::values));
    }
    if args == ["overlap"] {
        let curve = read(16385, View::from_values)?;
        match overlap(&curve) {
            Some(result) if result.accepted() => println!(
                "illuminated={} inferred={:.9} spread={:.5e}",
                result.samples,
                result.median,
                result.high - result.low
            ),
            Some(result) => println!(
                "rejected illuminated={} spread={:.5e}",
                result.samples,
                result.high - result.low
            ),
            None => println!("unresolved"),
        }
        return Ok(());
    }
    if args == ["recoil"] {
        let curve = read(16385, View::from_values)?;
        if let Some(hit) = wind(&curve) {
            println!(
                "rows={} inferred={:.9} mobility={:.8?} independence={:.4e} residual={:.4e}",
                hit.used, hit.drift, hit.mobility, hit.independence, hit.residual
            );
        } else {
            println!("unresolved")
        }
        return Ok(());
    }
    if args.first().map(String::as_str) == Some("curve") && matches!(args.len(), 8 | 9) {
        let setup = Curve {
            sampling: match args[3].as_str() {
                "all" => Sampling::All,
                "gaps" => Sampling::Gaps,
                "motion" => Sampling::Motion,
                _ => return Err(HELP),
            },
            n: args[4].parse().map_err(|_| "bad sample count")?,
            decimals: args[5].parse().map_err(|_| "bad precision")?,
            scale: Pair(parse(&args[6])?, parse(&args[7])?),
            span: if args.len() == 9 {
                args[8].parse().map_err(|_| "bad duration")?
            } else {
                5
            },
        };
        let curve = setup.expose(&args[1], parse(&args[2])?)?;
        return show(curve.into_iter().map(View::values));
    }
    if args == ["infer"] {
        let poses = read(5121, aether_selvage::eye::Pose::from_values)?;
        if let Some(hit) = aether_selvage::eye::infer(&poses) {
            println!(
                "samples={} arm={} inferred={:.9}",
                hit.samples,
                if hit.arm == 0 { "B" } else { "C" },
                hit.drift
            );
        } else {
            println!("unresolved")
        }
        return Ok(());
    }
    if args.first().map(String::as_str) == Some("replay") && args.len() == 4 {
        let mut m = aether_selvage::experiment::CARRIAGE;
        m.drift = parse(&args[1])?;
        let n = args[2].parse().map_err(|_| "bad sample count")?;
        let (stationary, score) = aether_selvage::solver::compose(m, 0.713, n)?;
        let movie = score.play(
            stationary,
            n,
            args[3].parse().map_err(|_| "bad precision")?,
            |_| {},
        )?;
        return show(movie.into_iter().map(aether_selvage::eye::Pose::values));
    }
    if args.first().map(String::as_str) == Some("film") && args.len() == 8 {
        let mut m = aether_selvage::experiment::CARRIAGE;
        m.drift = parse(&args[2])?;
        match args[1].as_str() {
            "moving" => (),
            "twin" => m = m.stationary_twin()?,
            _ => return Err(HELP),
        }
        let l = Source::calibration(512, parse(&args[4])?, parse(&args[5])?, parse(&args[3])?)?;
        let data = aether_selvage::solver::film(
            &l,
            m,
            args[6].parse().map_err(|_| "bad sample count")?,
            args[7].parse().map_err(|_| "bad precision")?,
        )?;
        return show(data.into_iter().map(aether_selvage::eye::Pose::values));
    }
    if !matches!(args.len(), 4 | 5 | 7 | 9) {
        return Err(HELP);
    }
    let mut device = match args[0].as_str() {
        "ports" => Installation::SEPARATE,
        "drag" | "wire" => Installation::JOINED,
        _ => return Err(HELP),
    };
    let mut m = rig(&args[1])?;
    let past = match args[2].as_str() {
        "plus" => Past::Positive,
        "minus" => Past::Negative,
        _ => return Err(HELP),
    };
    let stroke = match args[3].as_str() {
        "level" => Stroke::Level,
        "reversed" => Stroke::Reversed,
        "closed" => Stroke::Closed,
        "clipped" => Stroke::Clipped,
        "crossed" => Stroke::Crossed,
        _ => return Err(HELP),
    };
    let mut src = Source {
        past,
        stroke,
        ..Source::LEVEL
    };
    if args.len() >= 5 {
        device.report = parse(&args[4])?;
    }
    if args.len() >= 7 {
        m.start = Pair(parse(&args[5])?, parse(&args[6])?);
    }
    if args.len() == 9 {
        if !matches!(stroke, Stroke::Level | Stroke::Reversed) {
            return Err("choose an inquiry for an amplitude");
        }
        src.amplitude = parse(&args[7])?;
        src.witness = parse(&args[8])?;
    }
    let light = src.prepare(256)?;
    let cut = if src.amplitude < 0.125 {
        4096.
    } else {
        horizon(stroke)
    };
    let (r, ear) = listen(&light, m, device, cut, 256, |_| {})?;
    if args[0] == "wire" {
        for ch in wire(r, &ear, 60.)?.chars() {
            println!("{ch}")
        }
        return Ok(());
    }
    let x = r.end;
    let y = x.ledger;
    println!(
        "cut={cut} outcome={} reserve={:.4e} peak_balance_error={:.4e}",
        r.outcome(MARGIN)?,
        r.remaining,
        r.peak_error
    );
    println!(
        "extension={:.8?} angles={:.8?} kinetic={:.8}",
        x.motion.stretch,
        x.motion.angle,
        x.motion.kinetic(m)
    );
    println!(
        "received={:.8} reflected={:.8} support={:.8} drag={:.8} brake={:.8} output={:.8}",
        y.received.sum(),
        y.reflected.sum(),
        y.support.sum(),
        y.drag.sum(),
        y.brake.sum(),
        y.loads.sum()
    );
    let p = x.payment;
    for (i, (work, sent)) in [(p.work.0, p.sent.0), (p.work.1, p.sent.1)]
        .into_iter()
        .enumerate()
    {
        println!(
            "{} work={work:.8} sent={sent:.8} first={} arrival={}",
            device.load.names()[i],
            time(r.marks.0[i]),
            time(ear.arrivals[i])
        );
    }
    Ok(())
}
fn main() -> std::process::ExitCode {
    match job() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
