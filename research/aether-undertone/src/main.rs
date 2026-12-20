#![forbid(unsafe_code)]
//! Field streams. The only item crossing a pipe is one signed amplitude
//! per contact. The instruments that supply time and phase are explicit.
use aether_undertone::{apparatus::*, Chain};
use std::error::Error;
use std::f64::consts::FRAC_1_SQRT_2 as B;
use std::io::{self, BufRead, Read, Write};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str =
    "undertone flash GAP [AMPLITUDE]          emit 328 contacts, gap 0 omits the second flash
undertone pass                           reflect arbitrary incident light in one cold line
undertone series HOPS [DELAY [T]]        absorb a beam and report each successive line
undertone send                           absorb a beam, wait and emit 65536 contacts
undertone via HOP [DELAY [T]]            receive a full beam, disconnect, wait, emit again
undertone receive HOP [DELAY [T]]        as via, measure the isolated response and stop
undertone ring GAPS [WINDOWS [DELAY [T]]]   e.g. ring 1,2,2 4096

The default flash amplitude is (15/8)/sqrt(2). Each line is one signed real
field per contact. HOP starts at 1 and sets only the external lamp phase.
The default guide delay is 12 and field transmission T is 0.25. A ring has
one line per gap and prints the escaped energies every eight lamp cycles.";

fn count(s: &str, lo: usize, hi: usize) -> Result<usize> {
    let x = s.parse::<usize>()?;
    if !(lo..=hi).contains(&x) {
        return Err(format!("expected an integer in {lo}..={hi}").into());
    }
    Ok(x)
}
fn optics(args: &[String]) -> Result<(usize, f64)> {
    if args.len() > 2 {
        return Err(USAGE.into());
    }
    let delay = args
        .first()
        .map(|s| count(s, 1, 4096))
        .transpose()?
        .unwrap_or(12);
    let t = args
        .get(1)
        .map(|s| s.parse::<f64>())
        .transpose()?
        .unwrap_or(0.25);
    if !(0.0..=1.).contains(&t) {
        return Err("field transmission outside [0, 1]".into());
    }
    Ok((delay, t))
}

fn beam(mut apply: impl FnMut(usize, f64) -> Result<()>) -> Result<usize> {
    let mut source = io::stdin().lock();
    let mut line = String::new();
    let mut n = 0;
    loop {
        line.clear();
        let bytes = source.by_ref().take(129).read_line(&mut line)?;
        if bytes == 0 {
            break;
        }
        let x = line
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|x| x.abs() <= 500. && bytes <= 128)
            .ok_or_else(|| format!("expected one bounded amplitude at contact {n}"))?;
        apply(n, x)?;
        n += 1;
    }
    if n == 0 {
        return Err("missing beam".into());
    }
    Ok(n)
}

fn report(out: &mut impl Write, stage: usize, r: Reading, error: f64) -> Result<()> {
    let [a, b] = r.fractions().ok_or("dark reference")?;
    writeln!(
        out,
        "{stage},{a:.14e},{b:.14e},{:.14e},{:.14e},{error:.5e}",
        r.last_in, r.last
    )?;
    Ok(())
}
const HEADER: &str = "stage,previous,fraction,incident,reflected,error";

fn emit(out: &mut impl Write, m: &mut Chain, start: usize) -> Result<()> {
    let tape = single_lamp();
    for k in 0..SPAN {
        let y = reflect(m, tape[(start + k) % PERIOD])?;
        writeln!(out, "{:.17e}", y.light.left)?;
    }
    Ok(())
}

fn source(out: &mut impl Write, series: Option<(usize, usize, f64)>) -> Result<()> {
    let mut m = Chain::cold(specimen())?;
    beam(|_, x| {
        reflect(&mut m, x)?;
        Ok(())
    })?;
    let (r, e) = illuminate(&mut m, 0)?;
    if let Some((hops, delay, t)) = series {
        writeln!(out, "{HEADER}")?;
        report(out, 0, r, e)?;
        for hop in 1..=hops {
            let next = transmit(m, delay, t, SPAN * (2 * hop - 1))?;
            report(out, hop, next.reading, next.error)?;
            m = next.child;
        }
    } else {
        emit(out, &mut m, SPAN)?;
    }
    Ok(())
}

fn receive(out: &mut impl Write, hop: usize, delay: usize, t: f64, forward: bool) -> Result<()> {
    let mut m = Chain::cold(specimen())?;
    let mut path = Guide::new(delay, t)?;
    let start = SPAN * (2 * hop - 1);
    let lamp = single_lamp();
    let mut net = 0.;
    let n = beam(|k, from| {
        if k >= SPAN {
            return Err("too many contacts for one transfer".into());
        }
        let local = if t == 1. {
            0.
        } else {
            lamp[(start + k) % PERIOD]
        };
        let j = path.couple(from, local)?;
        let exit = reflect(&mut m, j.input)?;
        net += from * from + local * local
            - exit.light.energy()
            - exit.cooled
            - j.rejected * j.rejected;
        Ok(())
    })?;
    if n != SPAN {
        return Err("incomplete transfer, expected 65536 contacts".into());
    }
    let error = (net - path.energy() - m.stock().total()).abs();
    let (r, e) = illuminate(&mut m, start + SPAN)?;
    if forward {
        emit(out, &mut m, start + 2 * SPAN)
    } else {
        writeln!(out, "{HEADER}")?;
        report(out, hop, r, e.max(error))
    }
}

fn ring(out: &mut impl Write, gaps: &str, options: &[String]) -> Result<()> {
    let windows = options
        .first()
        .map(|s| count(s, 1, 4096))
        .transpose()?
        .unwrap_or(4096);
    let (delay, t) = optics(options.get(1..).unwrap_or_default())?;
    let gaps = gaps
        .split(',')
        .map(|s| count(s, 0, EXPOSURE - 1))
        .collect::<Result<Vec<_>>>()?;
    let n = gaps.len();
    if !(1..=16).contains(&n) {
        return Err("provide 1 to 16 gaps".into());
    }
    let mut lines = Vec::new();
    for gap in gaps {
        let mut m = Chain::cold(specimen())?;
        for k in 0..EXPOSURE {
            reflect(&mut m, if k == 0 || k == gap { B * FIELD } else { 0. })?;
        }
        illuminate(&mut m, 0)?;
        lines.push(m);
    }
    let mut rig = Ring::close(lines, delay, t)?;
    let lamp = single_lamp();
    let mut lights = vec![0.; n];
    let mut escaped = vec![0.; n];
    let mut energy = vec![0.; n];
    write!(out, "end")?;
    for i in 0..n {
        write!(out, ",p{i}")?;
    }
    writeln!(out)?;
    for j in 0..windows {
        energy.fill(0.);
        let end = (j + 1) * 8 * PERIOD;
        for k in end - 8 * PERIOD..end {
            lights.fill(lamp[(SPAN + k) % PERIOD]);
            rig.step(&lights, &mut escaped)?;
            for (sum, v) in energy.iter_mut().zip(&escaped) {
                *sum += v * v;
            }
        }
        write!(out, "{end}")?;
        for v in &energy {
            write!(out, ",{v:.14e}")?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn run(out: &mut impl Write) -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => writeln!(out, "{USAGE}")?,
        [s] if s == "--help" || s == "-h" => writeln!(out, "{USAGE}")?,
        [s, g, amp @ ..] if s == "flash" && amp.len() <= 1 => {
            let gap = count(g, 0, EXPOSURE - 1)?;
            let a = amp
                .first()
                .map(|x| x.parse::<f64>())
                .transpose()?
                .unwrap_or(B * FIELD);
            if !(0.0..=500.).contains(&a.abs()) {
                return Err("invalid field".into());
            }
            for k in 0..EXPOSURE {
                let value = if k == 0 || k == gap { a } else { 0. };
                writeln!(out, "{value:.17e}")?;
            }
        }
        [s] if s == "pass" => {
            let mut m = Chain::cold(specimen())?;
            beam(|_, x| {
                writeln!(out, "{:.17e}", reflect(&mut m, x)?.light.left)?;
                Ok(())
            })?;
        }
        [s] if s == "send" => source(out, None)?,
        [s, h, rest @ ..] if s == "series" => {
            let (delay, t) = optics(rest)?;
            source(out, Some((count(h, 0, 64)?, delay, t)))?;
        }
        [s, h, rest @ ..] if s == "receive" || s == "via" => {
            let (delay, t) = optics(rest)?;
            receive(out, count(h, 1, 64)?, delay, t, s == "via")?;
        }
        [s, gaps, options @ ..] if s == "ring" => ring(out, gaps, options)?,
        _ => return Err(USAGE.into()),
    }
    out.flush()?;
    Ok(())
}

fn main() {
    if let Err(err) = run(&mut io::BufWriter::new(io::stdout().lock())) {
        eprintln!("undertone: {err}");
        std::process::exit(1);
    }
}
