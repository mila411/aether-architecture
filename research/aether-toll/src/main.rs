#![forbid(unsafe_code)]
use aether_toll::{
    instrument::{alarm, cavity, feed, repeat, touch, twins, TWIN_HORIZON},
    lab::{run, Pulse},
    loopback::End,
    observer::{Arrest, Eye, Light, Preparation, Scene, UNTIL},
    width, Result,
};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::process::{Command, Stdio};

const HELP:&str="toll run repeat|dump|alarm|veto N | twin toward|away N light|blows | launch WORD DELAY N | strike N | field N | arrest | touch WORD N PRIOR PHASE | feel | expose HISTORY N START | listen | retry HISTORY N START";
fn number<T: std::str::FromStr>(s: &str) -> Result<T> {
    s.parse().map_err(|_| "bad argument")
}
fn emit(w: &mut impl Write, x: &str) -> Result<()> {
    writeln!(w, "{x}")
        .and_then(|_| w.flush())
        .map_err(|_| "output failed")
}
fn rows<const N: usize>(mut use_row: impl FnMut([f64; N]) -> Result<()>) -> Result<()> {
    for row in io::stdin().lock().lines() {
        let line = row.map_err(|_| "read failed")?;
        let mut words = line.split_whitespace();
        let mut data = [0.; N];
        for v in &mut data {
            *v = number(words.next().ok_or("short strip")?)?;
        }
        if words.next().is_some() {
            return Err("extra component");
        }
        use_row(data)?;
    }
    Ok(())
}
fn listener(n: usize, name: &str, at: f64) -> Result<(Scene, usize)> {
    let h = width(n)?;
    if !((0.0..UNTIL).contains(&at) && (at / h).fract() == 0.) {
        return Err("unresolved start");
    }
    Ok((Scene::new(n, Preparation::parse(name)?), (at / h) as usize))
}

// This adapter is a laboratory instrument. The peer receives W or T only.
// Its reply powers a new physical lamp from the following strip onward.
fn retry(scene: Scene, start: usize, out: &mut impl Write) -> Result<()> {
    let path = std::env::current_exe()
        .map_err(|_| "no executable location")?
        .with_file_name("ebb");
    let mut child = Command::new(path)
        .args(["standby", "1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "build the sibling aether-ebb binary")?;
    let mut tx = child.stdin.take().ok_or("missing input pipe")?;
    let mut rx = BufReader::new(child.stdout.take().ok_or("missing output pipe")?);
    let mut eye = Eye::default();
    let mut received = 0;
    let trial = scene.run(|s| {
        let i = received;
        received += 1;
        if i < start {
            return Ok(false);
        }
        if let Some(word) = eye.read(s)? {
            emit(&mut tx, word)?;
            let mut answer = String::new();
            rx.read_line(&mut answer).map_err(|_| "failed response")?;
            let reply = answer.trim();
            if !matches!(reply, "copy" | "duplicate" | "original" | "wait") {
                return Err("unknown response");
            }
            emit(out, &format!("{word} {reply}"))?;
            return Ok(reply == "copy");
        }
        Ok(false)
    });
    drop(tx);
    if !child.wait().map_err(|_| "wait failed")?.success() {
        return Err("standby failed");
    }
    let v = trial?;
    emit(
        out,
        &format!(
            "laboratory strikes={} useful={} copies={} illumination={:.9}",
            v.log.strikes.len(),
            scene.useful(&v),
            v.retries.len(),
            v.source
        ),
    )
}

fn dispatch() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut w = BufWriter::new(io::stdout().lock());
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["run", name, n] => {
            let mut spec = repeat();
            let mut drive = vec![Pulse::new(0., 0.25, 1.)];
            match *name {
                "repeat" => {}
                "dump" => spec.end = End::DUMP,
                "alarm" | "veto" => {
                    spec = alarm();
                    drive[0].value = 21. / 32.;
                    if *name == "veto" {
                        drive.push(Pulse::new(4., 0.25, -0.25));
                    }
                }
                _ => return Err(HELP),
            }
            let r = run(spec, number(n)?, 32., &drive, |_, _| {})?;
            for e in &r.strikes {
                emit(
                    &mut w,
                    &format!("strike {:.9} energy {:.9}", e.time, e.energy),
                )?;
            }
            let (x, energy) = r.before_return.ok_or("no return section")?;
            emit(&mut w,&format!("first_seat={:?} before_return=({},{}) flight={:.10} live={:.9} bounded={} residual={:.2e}",r.seats.first().map(|e|e.time),x.x,x.v,energy,r.live(),r.bounded(spec.law),r.residual()))?;
        }
        ["twin", direction @ ("toward" | "away"), n, mode @ ("light" | "blows")] => {
            let (spec, start, pulse) = twins(*direction == "toward");
            let n = number(n)?;
            let mut cell = spec.start(n, start)?;
            let h = width(n)?;
            for i in 0..TWIN_HORIZON * n {
                let t = i as f64 * h;
                let strip = cell.step(pulse.at(t))?;
                if *mode == "light" {
                    let [a, r] = strip.incident;
                    let [b, s] = strip.step.out;
                    writeln!(w, "{a:e} {r:e} {b:e} {s:e}").map_err(|_| "light output failed")?;
                } else if let Some(hit) = strip.step.die {
                    emit(
                        &mut w,
                        &format!("strike {:.12} energy {:.12}", t + hit.offset, hit.energy),
                    )?;
                }
            }
        }
        ["launch", word, delay, n] => feed(number(n)?, word, number(delay)?, |x| {
            writeln!(w, "{x:e}").map_err(|_| "launch failed")
        })?,
        ["strike", n] => {
            let mut load = cavity().make(number(n)?)?;
            rows(|[a]| {
                if load.step(a)?.step.die.is_some() {
                    emit(&mut w, "strike")?;
                }
                Ok(())
            })?;
        }
        ["field", n] => {
            let mut load = cavity().make(number(n)?)?;
            rows(|[a]| {
                let b = load.step(a)?.step.out[0];
                writeln!(w, "{a:e} {b:e}").map_err(|_| "field output failed")
            })?;
        }
        ["arrest"] => {
            let mut eye = Arrest::default();
            rows(|[sent, back]| {
                if eye.read(Light { sent, back })? {
                    emit(&mut w, "edge")?;
                }
                Ok(())
            })?;
        }
        ["touch", word, n, prior, phase] => {
            touch(number(n)?, word, number(prior)?, number(phase)?, |u| {
                writeln!(w, "{:e} {:e}", u.sent, u.back).map_err(|_| "optical output failed")
            })?;
        }
        ["feel"] => {
            let mut previous = 0.;
            rows(|[sent, back]| {
                if !(-32.0..=32.).contains(&sent) || !(-64.0..=64.).contains(&back) {
                    return Err("invalid field");
                }
                let u = (sent + back).abs();
                if u > 1. / 1024. && previous <= 1. / 1024. {
                    emit(&mut w, "motion")?;
                }
                previous = u;
                Ok(())
            })?;
        }
        ["expose", name, n, at] => {
            let (scene, start) = listener(number(n)?, name, number(at)?)?;
            let mut received = 0;
            scene.run(|s| {
                if received >= start {
                    writeln!(w, "{:e} {:e}", s.sent, s.back).map_err(|_| "exposure failed")?;
                }
                received += 1;
                Ok(false)
            })?;
        }
        ["listen"] => {
            let mut eye = Eye::default();
            rows(|[sent, back]| {
                if let Some(event) = eye.read(Light { sent, back })? {
                    emit(&mut w, event)?;
                }
                Ok(())
            })?;
        }
        ["retry", name, n, at] => {
            let (scene, start) = listener(number(n)?, name, number(at)?)?;
            retry(scene, start, &mut w)?;
        }
        _ => return Err(HELP),
    }
    w.flush().map_err(|_| "output failed")
}
fn main() {
    if let Err(msg) = dispatch() {
        eprintln!("toll: {msg}");
        std::process::exit(2);
    }
}
