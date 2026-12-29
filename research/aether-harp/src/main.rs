#![forbid(unsafe_code)]
//! The cut belongs to the experimenter. The passive reader accepts only
//! a local state of the original source. Silence never authorizes a claim.
mod split;
use aether_harp::{
    lab::{Control, Lab},
    rig::{duet_signal, early_signal, prepare, SPIN_MARK, TRIP},
    Harp, Intervention, Lamp, Reading, Setup, Spring,
};
use split::Wheels;
use std::{
    env,
    io::{self, BufRead, Write},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str = "harp run NAME UNTIL [N] [keep|replace|loose|q|p|both]
harp lamp NAME UNTIL [N] | harp read
harp spin NAME UNTIL [N] | harp trip
harp mark NAME UNTIL [N]
harp beam NAME UNTIL [N] | harp listen
harp beam NAME UNTIL [N] | harp early  (fitted at N=64)
harp wheels NAME UNTIL [N] | harp compare  (two rotor pairs)
harp wheels NAME UNTIL [N] | harp level    (correct for recoil)
harp bench wheels once|late UNTIL [N] | harp compare
harp bench beam once|late UNTIL [N] | harp listen
The bench lifts or fits a slack stop after the first excursion past its gap.
NAME = eight, sixteen, free, catch, assist, return, pad, bare,
       open, narrow, full, dim, bright, live, slack, leaky, faint, strong,
       duet, unguarded, slipped or slipped-bare
UNTIL = 1..96 whole time units. N = 8..256 in steps of 8 (default 64).
Branches at time 6 on duet, unguarded and both slipped roads, 16 otherwise.
Use pad/bare at N=64 for read, live/slack for trip, duet/unguarded for listen.";

fn extent(fields: &[String]) -> Result<(usize, usize)> {
    if !(1..=2).contains(&fields.len()) {
        return Err(USAGE.into());
    }
    let t = fields[0].parse::<usize>()?;
    let n = fields.get(1).map_or(Ok(64), |x| x.parse::<usize>())?;
    if !(1..=96).contains(&t) || !(8..=256).contains(&n) || n % 8 != 0 {
        return Err(USAGE.into());
    }
    Ok((n, t * n))
}

fn rig(fields: &[String]) -> Result<(Setup, usize)> {
    let (name, rest) = fields.split_first().ok_or(USAGE)?;
    let (n, end) = extent(rest)?;
    let (name, narrow) = match name.as_str() {
        "slipped" => ("duet", true),
        "slipped-bare" => ("unguarded", true),
        name => (name, false),
    };
    let mut s = prepare(name, n).ok_or(USAGE)?;
    if narrow {
        s.gap = Some((0.012, 0.002));
    }
    Ok((s, end))
}

fn lamp(s: Setup, until: usize, spin: bool, mut out: impl Write) -> Result<()> {
    let sample = |w: &Harp| if spin { w.lamp().spin } else { w.lamp().axial };
    let mut w = Harp::new(s)?;
    let mut last = sample(&w);
    for _ in 0..until {
        w.step()?;
        let p = sample(&w);
        if p != last {
            writeln!(out, "{:016x}", p.to_bits())?;
            out.flush()?;
            last = p;
        }
    }
    Ok(())
}
fn read(input: impl BufRead, mut out: impl Write, mark: f64) -> Result<()> {
    let mut previous = f64::NEG_INFINITY;
    for word in input.lines() {
        let w = word?;
        let p = decode(&w)?;
        if p <= previous {
            return Err("expected increasing lamp readings".into());
        }
        // The mark tests the current measurement. The previous word
        // is for stream validation and printing a rising edge only.
        if previous < mark && p >= mark {
            writeln!(out, "TOUCH")?;
            out.flush()?;
        }
        previous = p;
    }
    Ok(())
}

fn decode(word: &str) -> Result<f64> {
    if word.len() != 16 || !word.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("bad lamp sample".into());
    }
    let v = f64::from_bits(u64::from_str_radix(word, 16)?);
    if !v.is_finite() {
        return Err("nonfinite measurement".into());
    }
    Ok(v)
}

// The natural preparation and the laboratory controls share this port.
// No date, stroke, bench action or end marker goes into either stream.
fn sample(
    source: &mut Option<Wheels>,
    lamp: Lamp,
    plane: &Reading,
    n: usize,
    out: &mut impl Write,
) -> Result<()> {
    if let Some(rotors) = source {
        let flux = rotors.receive(plane, n)?;
        rotors.check(lamp);
        if flux > 0. {
            writeln!(
                out,
                "{:016x} {:016x} {:016x} {:016x}",
                rotors.axial.to_bits(),
                rotors.reference.to_bits(),
                rotors.moving.to_bits(),
                flux.to_bits()
            )?;
            out.flush()?;
        }
    } else {
        let power = plane.absorbed_power(n);
        if power > 0. {
            writeln!(out, "{:016x} {:016x}", lamp.spin.to_bits(), power.to_bits())?;
            out.flush()?;
        }
    }
    Ok(())
}

fn stream(s: Setup, until: usize, split: bool, mut out: impl Write) -> Result<()> {
    let mut w = Harp::new(s)?;
    let mut source = split.then(|| Wheels::launch(w.lamp()));
    for _ in 0..until {
        let plane = w.step()?;
        sample(&mut source, w.lamp(), &plane, s.n, &mut out)?;
    }
    Ok(())
}

/// Repeat a lifetime control in one world. Only the laboratory watches
/// the gap, including its empty location in the late installation trial.
/// Both the lamp and the strip keep their motion across the change.
fn bench(
    history: &str,
    n: usize,
    until: usize,
    split: bool,
    mut out: impl Write,
) -> Result<Option<usize>> {
    let mut s = prepare("duet", n).ok_or(USAGE)?;
    let Spring::Guarded { omega, gap, pad } = s.load.spring else {
        return Err("duet needs a guarded spring".into());
    };
    let late = match history {
        "once" => false,
        "late" => true,
        _ => return Err(USAGE.into()),
    };
    if late {
        s.load.spring = Spring::Harmonic { omega };
    }
    let mut l = Lab::new(s);
    let mut source = split.then(|| Wheels::launch(l.world().lamp()));
    let mut crossed = false;
    let mut changed = None;
    for _ in 0..until {
        let plane = l.step();
        sample(&mut source, l.world().lamp(), &plane, n, &mut out)?;
        if changed.is_none() {
            if l.world().pairs().iter().any(|x| x.q > gap) {
                crossed = true;
            } else if crossed {
                l = if late {
                    l.fit_slack_stop(gap, pad)?
                } else {
                    l.control(Control::Lift)?
                };
                changed = Some(l.tick);
            }
        }
    }
    l.audit();
    Ok(changed)
}

fn listen(input: impl BufRead, mut out: impl Write, accepts: fn(f64, f64) -> bool) -> Result<()> {
    // A single illuminated sample suffices. Suppress duplicate messages.
    let mut said = false;
    for line in input.lines() {
        let line = line?;
        let (a, b) = line.split_once(' ').ok_or("expected rotor and power")?;
        let (spin, power) = (decode(a)?, decode(b)?);
        if power <= 0. || spin <= 0. {
            return Err("requires a positive measurement".into());
        }
        if !said && accepts(spin, power) {
            writeln!(out, "TOUCH")?;
            out.flush()?;
            said = true;
        }
    }
    Ok(())
}
fn compare(input: impl BufRead, mut out: impl Write, level: bool) -> Result<()> {
    let mut said = false;
    for line in input.lines() {
        let line = line?;
        let mut words = line.split(' ');
        let mut next = || decode(words.next().ok_or("short wheel reading")?);
        let pair = Wheels {
            axial: next()?,
            reference: next()?,
            moving: next()?,
        };
        let flux = next()?;
        if words.next().is_some() {
            return Err("long wheel reading".into());
        }
        if pair.accepts(flux, level)? && !said {
            writeln!(out, "PRESS")?;
            out.flush()?;
            said = true
        }
    }
    Ok(())
}

fn mark(s: Setup, until: usize) -> Result<()> {
    if !matches!(s.load.spring, Spring::Wells { .. }) {
        return Err("mark requires catch, assist or return".into());
    }
    let mut w = Harp::new(s)?;
    for _ in 0..until {
        w.step()?;
    }
    let x = w.pairs()[s.n - 1];
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "{}",
        match s.load.confined(x) {
            -1 => "LEFT",
            1 => "RIGHT",
            _ => "UNBOUND",
        }
    )?;
    Ok(())
}

fn run(s: Setup, until: usize, control: &str, cut: usize) -> Result<()> {
    let mode = match control {
        "keep" => Intervention::Untouched,
        "replace" => Intervention::Replace,
        "loose" => Intervention::Disconnect,
        "q" => Intervention::ReverseQ,
        "p" => Intervention::ReverseP,
        "both" => Intervention::ReverseBoth,
        _ => return Err(USAGE.into()),
    };
    if mode != Intervention::Untouched && until <= cut * s.n {
        return Err(format!("the intervention needs a cut after {cut}").into());
    }
    if matches!(
        mode,
        Intervention::ReverseQ | Intervention::ReverseP | Intervention::ReverseBoth
    ) && !matches!(
        s.load.spring,
        Spring::Harmonic { .. } | Spring::Guarded { .. }
    ) {
        return Err("phase controls need a harmonic receiver".into());
    }
    let mut l = Lab::new(s);
    let mut baseline = 0.;
    let mut onset = None;
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "n={} launch={} price={:.12e} tap={} gear={} load={:?} branch={control}",
        s.n,
        s.dose,
        s.price(),
        s.tap,
        s.load.gear,
        s.load.spring
    )?;
    writeln!(out,"t      held          net change    centre q      centre p      side  in flight     lamp momentum")?;
    while l.tick < until {
        if l.tick == cut * s.n && mode != Intervention::Untouched {
            l = l.try_branch(mode)?;
            baseline = l.world().receiver_energy();
            writeln!(
                out,
                "control at {cut} with {:.9e} set aside",
                l.carried.get()
            )?;
        }
        l.step();
        if matches!(s.load.spring, Spring::Pad { .. } | Spring::Guarded { .. })
            && onset.is_none()
            && l.world()
                .pairs()
                .iter()
                .any(|v| s.load.pad_density(v.q) > 0.)
        {
            onset = Some(l.tick)
        }
        let t = l.tick / s.n;
        if l.tick == until
            || (l.tick % s.n == 0
                && (matches!(t, 8 | 11 | 12 | 13 | 16 | 20 | 21 | 24 | 28) || t % 8 == 5))
        {
            let v = l.audit();
            let p = l.world().pairs()[s.n - 1];
            let side = match s.load.confined(p) {
                -1 => "L",
                1 => "R",
                _ => {
                    if s.load.barrier().is_some() {
                        "?"
                    } else {
                        "-"
                    }
                }
            };
            writeln!(
                out,
                "{t:2}  {:>13.6e} {:>13.6e} {:>13.6e} {:>13.6e}    {side}   {:>13.6e} {:>15.9e}",
                v.receiver,
                v.receiver - baseline,
                p.q,
                p.p,
                v.light(),
                v.source.axial
            )?;
            baseline = v.receiver;
        }
    }
    let v = l.audit();
    writeln!(
        out,
        "visits={} escapes={:.9e} absorbed={:.9e} held={:.9e} removed={:.9e}",
        l.visits,
        l.lost.get(),
        l.received.get(),
        v.receiver,
        l.carried.get()
    )?;
    if let Some(k) = onset {
        writeln!(out, "first pad compression on section {k}")?;
    }
    for event in &l.contacts {
        writeln!(
            out,
            "gain [{}, {})  deposit={:.9e} refund={:.9e} net={:+.9e}",
            event.start,
            event.end,
            event.deposit.get(),
            event.refund.get(),
            event.net()
        )?;
    }
    writeln!(
        out,
        "audit energy={:.3e} momentum={:.3e} work={:.3e} unresolved={:.3e}",
        l.balance_error,
        l.momentum_error,
        l.work_error,
        l.unresolved.get()
    )?;
    Ok(())
}
fn main() -> Result<()> {
    let a: Vec<_> = env::args().skip(1).collect();
    match a.as_slice() {
        [verb] if verb == "listen" || verb == "early" => listen(
            io::stdin().lock(),
            io::stdout().lock(),
            if verb == "listen" {
                duet_signal
            } else {
                early_signal
            },
        ),
        [verb] if verb == "read" || verb == "trip" => read(
            io::stdin().lock(),
            io::stdout().lock(),
            if verb == "trip" { SPIN_MARK } else { TRIP },
        ),
        [verb] if matches!(verb.as_str(), "compare" | "level") => {
            compare(io::stdin().lock(), io::stdout().lock(), verb == "level")
        }
        [verb, port, history, tail @ ..] if verb == "bench" => {
            let split = match port.as_str() {
                "wheels" => true,
                "beam" => false,
                _ => return Err(USAGE.into()),
            };
            let (n, end) = extent(tail)?;
            bench(history, n, end, split, io::stdout().lock())?;
            Ok(())
        }
        [verb, tail @ ..] if verb == "run" && tail.len() == 4 => {
            let (s, end) = rig(&tail[..3])?;
            let cut = if matches!(
                tail[0].as_str(),
                "duet" | "unguarded" | "slipped" | "slipped-bare"
            ) {
                6
            } else {
                16
            };
            run(s, end, &tail[3], cut)
        }
        [verb, rest @ ..]
            if ["run", "lamp", "spin", "mark", "beam", "wheels"].contains(&verb.as_str()) =>
        {
            let (s, end) = rig(rest)?;
            match verb.as_str() {
                "run" => run(s, end, "keep", 16),
                "beam" | "wheels" => stream(s, end, verb == "wheels", io::stdout().lock()),
                "mark" => mark(s, end),
                _ => lamp(s, end, verb == "spin", io::stdout().lock()),
            }
        }
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_first_return_below_clearance_reproduces_the_two_world_bench() {
        // This table is an independent comparison, never an input to bench.
        let archive = include_str!("../../../docs/harp/split.csv");
        let mut count = 0;
        for line in archive.lines().filter(|l| l.starts_with("base,")) {
            let fields: Vec<_> = line.split(',').collect();
            let n: usize = fields[1].parse().unwrap();
            for (history, index) in [("once", 16), ("late", 17)] {
                let time = bench(history, n, 12 * n, true, io::sink()).unwrap();
                assert_eq!(time, Some(fields[index].parse().unwrap()), "{history} {n}");
                count += 1;
            }
        }
        assert_eq!(count, 64);
        assert_eq!(bench("once", 64, 685, false, io::sink()).unwrap(), None);
        assert_eq!(bench("late", 64, 727, false, io::sink()).unwrap(), None);
    }

    #[test]
    fn silence_and_end_of_file_do_not_speak() {
        for v in ["", "bfa0000000000000\n"] {
            let mut out = Vec::new();
            read(v.as_bytes(), &mut out, TRIP).unwrap();
            assert!(out.is_empty());
        }
    }
    #[test]
    fn malformed_or_nonfinite_samples_do_not_authorize_a_touch() {
        for v in [
            "bad\n",
            "7ff0000000000000\n",
            "7ff8000000000000\n",
            "bfa0000000000000\nbfa0000000000000\n",
        ] {
            let mut out = Vec::new();
            assert!(read(v.as_bytes(), &mut out, TRIP).is_err());
            assert!(out.is_empty());
        }
    }
}
