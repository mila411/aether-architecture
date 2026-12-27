#![forbid(unsafe_code)]
//! The two process boundaries carry only local measurements.
use aether_chime::{
    arm::Light,
    drive::Lamps,
    duet::{self, Catch, NAMES},
    wire::{self, Meter},
    Result, MARGIN,
};
use std::io::{self, BufRead, BufWriter, Read, Write};

const USAGE:&str="chime arm|expose MODEL ROUTE N | read MODEL N echo|change|bill|need|budget PITCH | duet|line ++|+-|-+|-- GAP GAIN N | catch";
fn num<T: std::str::FromStr>(s: &str) -> Result<T> {
    s.parse().map_err(|_| "invalid number")
}
fn emit(out: &mut impl Write, s: &str) -> Result<()> {
    writeln!(out, "{s}")
        .and_then(|_| out.flush())
        .map_err(|_| "event output failed")
}
fn rows<const N: usize>(mut step: impl FnMut([f64; N]) -> Result<()>) -> Result<()> {
    let mut input = io::stdin().lock();
    let mut line = String::new();
    loop {
        line.clear();
        let n = input
            .by_ref()
            .take(513)
            .read_line(&mut line)
            .map_err(|_| "failed input")?;
        if n == 0 {
            return Ok(());
        }
        if n > 512 || !line.ends_with('\n') {
            return Err("long or incomplete strip");
        }
        let mut fields = line.split_whitespace();
        let mut v = [0.; N];
        for x in &mut v {
            *x = num(fields.next().ok_or("missing component")?)?;
        }
        if fields.next().is_some() {
            return Err("extra component");
        }
        step(v)?;
    }
}
fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut out = BufWriter::new(io::stdout().lock());
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [op @ ("arm" | "expose"), name, route, n] => {
            let spec = wire::prepare(name, route)?;
            let lamps = Lamps::new(num(n)?)?;
            if *op == "expose" {
                spec.stream(&lamps, |i, s| {
                    let [a, b, c, x, y, z] = s.right.channels();
                    let dial = lamps.dial()[i + 1];
                    writeln!(out, "{a:e} {b:e} {c:e} {x:e} {y:e} {z:e} {dial:e}")
                        .map_err(|_| "light output failed")
                })?;
            } else {
                let p = spec.run(&lamps, |_, _| {})?;
                let a = p.hands;
                writeln!(out,"closure={:?} stroke={:?} shaft={:.10} upper={:.10} outcome={:?}\nincident={:.10} reflected={:.10} removed={:.10} stored={:.10} waste={:.10} residual={:.3e}",
                a.closure,a.stroke[0],a.shaft[0],p.upper(),p.outcome(),a.spring_in,a.spring_back,p.load.removed(),p.load.stored(),a.waste,p.residual()).map_err(|_|"summary output failed")?;
            }
        }
        ["read", model, n, rule, pitch] => {
            let mut meter = Meter::new(
                num(n)?,
                wire::calibrate(model)?,
                wire::rule(rule)?,
                num(pitch)?,
            )?;
            rows(|[a, b, c, x, y, z, dial]| {
                let light = Light {
                    sent: [a, b, c],
                    received: [x, y, z],
                };
                if let Some(s) = meter.hear(light, dial)? {
                    emit(&mut out, s)?;
                }
                Ok(())
            })?;
        }
        [op @ ("duet" | "line"), signs, gap, gain, n] => {
            let totals = duet::drive(num(n)?, signs, num(gap)?, num(gain)?, |h, [u, v]| {
                if *op == "line" {
                    writeln!(out, "{h:e} {u:e} {v:e}").map_err(|_| "velocity output failed")?;
                }
                Ok(())
            })?;
            if *op == "duet" {
                for (name, r) in NAMES.into_iter().zip(totals) {
                    writeln!(
                        out,
                        "{name} work={:.10} live={:.10} bounded_total={:?} residual={:.3e}",
                        r.load.removed(),
                        r.live(),
                        r.count(MARGIN),
                        r.residual()
                    )
                    .map_err(|_| "summary output failed")?;
                }
            }
        }
        ["catch"] => {
            let mut pair = [Catch::default(); 2];
            rows(|[h, u, v]| {
                let mut next = pair;
                let fire = [next[0].hear(h, u)?, next[1].hear(h, v)?];
                pair = next;
                for (name, hit) in NAMES.into_iter().zip(fire) {
                    if hit {
                        emit(&mut out, name)?;
                    }
                }
                Ok(())
            })?;
        }
        _ => return Err(USAGE),
    }
    out.flush().map_err(|_| "output failed")
}
fn main() {
    if let Err(why) = run() {
        eprintln!("chime: {why}");
        std::process::exit(2);
    }
}
