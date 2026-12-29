#![forbid(unsafe_code)]
//! The worker, two restricted readers and a native process experiment.
mod exhibit;
use aether_coil::{
    lab::{narrow, source_price, Bench},
    Geometry, Reading, Setup, Sum,
};
use std::{
    env, fs,
    io::{self, BufRead, Write},
    path::Path,
    process::{Command, ExitCode, Stdio},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str = "coil run|light|strip CASE [CUT [N [bare]]]
coil wait [THRESHOLD]  |  coil dial  |  coil clients NEW_DIRECTORY
CASE = loop, pair, edge, first, far, short, long, fixed, or tap-FRACTION";

fn setup(case: &str, n: usize, bare: bool) -> Result<Setup> {
    let mut s = Setup {
        n,
        ..Setup::default()
    };
    match case {
        "loop" => (),
        "pair" | "edge" => {
            s.opening = Some(narrow());
            if case == "pair" {
                s.drag = 96.
            }
        }
        "first" => s.taps = [1., 0.],
        "far" => {
            s.arms = [26.; 2];
            s.taps = [0., 1.]
        }
        "short" => s.arms = [9.; 2],
        "long" => s.arms = [11.; 2],
        "fixed" => s.geometry = Geometry::Fixed,
        _ => {
            let q = case.strip_prefix("tap-").ok_or(USAGE)?.parse()?;
            s.taps = [q; 2];
        }
    }
    if bare {
        s.drag = 0.;
    }
    Ok(s)
}

/// One illuminated cross-section per line. No zeros are sent for a
/// silent interval. No visit number, timestamp, work or terminal symbol.
fn light(out: &mut impl Write, r: &Reading) -> Result<()> {
    for (port, field) in ["A", "B", "a", "b"]
        .iter()
        .zip(r.escaped.iter().chain(&r.missed))
    {
        if field.is_empty() {
            continue;
        }
        write!(out, "{port}")?;
        for v in field {
            write!(out, " {:016x}", v.to_bits())?
        }
        writeln!(out)?;
        out.flush()?;
    }
    Ok(())
}

/// A conventional client with a single outstanding operation. An
/// accumulated exposure can wake it once. EOF never causes a wake.
fn wait(input: impl BufRead, threshold: f64, mut out: impl Write) -> Result<()> {
    if !(threshold.is_finite() && threshold > 0.) {
        return Err("expected positive threshold".into());
    }
    let mut total = Sum::default();
    let mut waiting = true;
    for line in input.lines() {
        let line = line?;
        let mut fields = line.split_whitespace();
        if !matches!(fields.next(), Some("A" | "B" | "a" | "b")) {
            return Err("unknown optical port".into());
        }
        let mut plane = Sum::default();
        for raw in fields {
            if raw.len() != 16 || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("invalid optical sample".into());
            }
            let x = f64::from_bits(u64::from_str_radix(raw, 16)?);
            if !(0. ..=1.).contains(&x) {
                return Err("invalid optical energy".into());
            }
            plane.add(x);
        }
        if plane.get() <= 0. {
            return Err("empty optical plane".into());
        }
        total.add(plane.get());
        if waiting && total.get() >= threshold {
            writeln!(out, "WAKE")?;
            out.flush()?;
            waiting = false;
        }
    }
    Ok(())
}

/// Exterior work reader. A blank record denotes the first idle sample
/// after a payment. Long silent intervals have no representation.
fn strip(out: &mut impl Write, r: &Reading, active: &mut bool) -> Result<()> {
    let n = r.band.len() / 2;
    let mut any = false;
    for (i, &(j, w)) in r.band.iter().enumerate() {
        if w > 0. {
            let x = (i as f64 + 0.5 - n as f64) / n as f64;
            writeln!(out, "{x} {j} {w}")?;
            any = true;
        }
    }
    if !any && *active {
        writeln!(out)?;
        out.flush()?
    }
    *active = any;
    Ok(())
}

fn dial(input: impl BufRead, mut out: impl Write) -> Result<()> {
    let (mut work, mut moment, mut push) = (Sum::default(), Sum::default(), Sum::default());
    let mut first = None;
    let mut done = false;
    for line in input.lines() {
        let line = line?;
        if line.is_empty() {
            if work.get() <= 0. {
                return Err("missing transfer".into());
            }
            let mark = (moment.get() / work.get(), push.get());
            if !done {
                if let Some(a) = first {
                    if let Some(v) = aether_coil::lab::read_centres(a, mark) {
                        writeln!(out, "{v:.9}")?;
                    } else {
                        writeln!(out, "UNREADABLE")?
                    }
                    out.flush()?;
                    done = true;
                } else {
                    first = Some(mark)
                }
            }
            (work, moment, push) = Default::default();
            continue;
        }
        let fields: Vec<_> = line.split_whitespace().collect();
        let [a, b, c] = fields.as_slice() else {
            return Err("invalid strip".into());
        };
        let (x, j, w) = (a.parse::<f64>()?, b.parse::<f64>()?, c.parse::<f64>()?);
        if !(x.abs() < 1. && w > 0. && w.is_finite() && j.is_finite()) {
            return Err("invalid transfer".into());
        }
        work.add(w);
        moment.add(w * x);
        push.add(j);
    }
    Ok(())
}

fn run(case: &str, mode: &str, cut: usize, s: Setup, mut out: impl Write) -> Result<Bench> {
    let mut b = Bench::new(s)?;
    let mut active = false;
    for _ in 0..cut * s.n {
        let r = b.step()?;
        match mode {
            "light" => light(&mut out, &r)?,
            "strip" => strip(&mut out, &r, &mut active)?,
            _ => (),
        }
    }
    let v = b.audit()?;
    if mode == "run" {
        writeln!(
            out,
            "{case}  n={}  cut={cut}  resting flight={}  source price={:.12}",
            s.n,
            s.rest_flight(),
            source_price(s.dose)
        )?;
        for (i, m) in b.marks.whole.iter().take(b.count()).enumerate() {
            writeln!(
                out,
                "{:>3}  [{:.6},{:.6})  impulse={:+.6e}  work={:.8e}  x={:+.8}  core={:.6e}",
                i + 1,
                m.start as f64 / s.n as f64,
                m.end as f64 / s.n as f64,
                m.impulse.get(),
                m.work.get(),
                m.centre(),
                m.core.get()
            )?;
        }
        writeln!(
            out,
            "visits={}  closed={}  open={}  middle={:?}  flight reading={:?}",
            b.visits(),
            b.count(),
            b.marks.whole.len() - b.count(),
            b.marks.closed_middle(b.tick),
            b.marks.estimate(b.tick)
        )?;
        writeln!(
            out,
            "light={:.10e}  escaped={:.10e}  last escape tick={:?}  span={:.8}",
            v.light(),
            b.balance.escape(),
            b.last_escape,
            v.width
        )?;
        writeln!(out,"skins={:.10e}  guides={:.10e}  work={:.10e}  energy error={:.3e}  momentum error={:.3e}",v.skin(),v.guides(),b.balance.work.get(),b.balance.de,b.balance.dp)?;
        if b.balance.rounded_away.get() > 0. {
            writeln!(
                out,
                "warning: nominal work with no change in stored motion = {:.6e}",
                b.balance.rounded_away.get()
            )?;
        }
        writeln!(
            out,
            "quiet forever on this lattice={}  (false leaves the future open)",
            b.ended() || b.quiet_period()?.is_some()
        )?;
    }
    out.flush()?;
    Ok(b)
}

fn child(args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
    let mut p = Command::new(env::current_exe()?)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    p.stdin.take().unwrap().write_all(input)?;
    let result = p.wait_with_output()?;
    if !result.status.success() {
        return Err("reader or worker failed".into());
    }
    Ok(result.stdout)
}

/// Every invocation is a real child. Collect stdout before replaying
/// the same bytes into each restricted client. An output is a wake,
/// never an acknowledgement from the receiver.
fn clients(out: &Path) -> Result<()> {
    use std::fmt::Write as _;
    fs::create_dir(out)?;
    let mut table=String::from("case,cut,n,load,visits,closed,work,escaped,planes,octets,prefix,identical,exhausted,wake,dial\n");
    for (name, cut) in [
        ("pair", 11),
        ("pair", 15),
        ("pair", 24),
        ("pair", 40),
        ("edge", 40),
        ("loop", 35),
        ("first", 35),
        ("far", 35),
        ("short", 19),
        ("long", 19),
        ("tap-0.05", 15),
        ("tap-0.05", 19),
        ("tap-0.05", 35),
        ("tap-0.14", 19),
        ("tap-0.32", 19),
    ] {
        let time = cut.to_string();
        let n = 64;
        let collect = |mode: &str, bare: bool| {
            let mut args = vec![mode, name, &time, "64"];
            if bare {
                args.push("bare");
            }
            child(&args, &[])
        };
        let live = collect("light", false)?;
        let silent = collect("light", true)?;
        let prefix = live.iter().zip(&silent).take_while(|(a, b)| a == b).count();
        for (bare, bytes) in [(false, &live), (true, &silent)] {
            let s = setup(name, n, bare)?;
            let mut reference = Vec::new();
            let b = run(name, "light", cut, s, &mut reference)?;
            if &reference != bytes {
                return Err("worker differs from simulation".into());
            }
            let wake = child(&["wait", "0.125"], bytes)?;
            let expected_wake = if b.balance.escape() >= 0.125 {
                "WAKE\n"
            } else {
                ""
            };
            if wake != expected_wake.as_bytes() {
                return Err("wake differs from escaped energy".into());
            }
            let strip = collect("strip", bare)?;
            let position = String::from_utf8(child(&["dial"], &strip)?)?;
            // The reader only has the work stream. Compare its raw answer
            // to the laboratory, including silence when the last stroke
            // is still open. Never use the reference to supply an answer.
            let expected_position = if b.count() < 2 {
                String::new()
            } else if let Some(value) = b.marks.estimate(b.tick) {
                format!("{value:.9}\n")
            } else {
                "UNREADABLE\n".into()
            };
            if position != expected_position {
                return Err("dial differs from the two completed strokes".into());
            }
            let label = if position.is_empty() {
                "pending"
            } else {
                position.trim()
            };
            let planes = bytes.iter().filter(|&&v| v == b'\n').count();
            writeln!(
                table,
                "{name},{cut},{n},{},{},{},{:.16e},{:.16e},{planes},{},{prefix},{},{},{},{label}",
                (!bare) as u8,
                b.visits(),
                b.count(),
                b.balance.work.get(),
                b.balance.escape(),
                bytes.len(),
                (live == silent) as u8,
                (b.world().inventory().light() == 0.) as u8,
                (!wake.is_empty()) as u8
            )?;
        }
    }
    fs::write(out.join("clients.csv"), table)?;
    exhibit::collect(out)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut dispatch = || -> Result<()> {
        let a = args.as_slice();
        match a {
            [mode] if mode == "wait" => wait(io::stdin().lock(), 0.125, &mut out),
            [mode, q] if mode == "wait" => wait(io::stdin().lock(), q.parse()?, &mut out),
            [mode] if mode == "dial" => dial(io::stdin().lock(), &mut out),
            [mode, dir] if mode == "clients" => clients(Path::new(dir)),
            [mode, name, rest @ ..] if matches!(mode.as_str(), "run" | "light" | "strip") => {
                let opt = |i: usize, default: usize| rest.get(i).map_or(Ok(default), |v| v.parse());
                let cut = opt(0, 35)?;
                let n = opt(1, 64)?;
                if !(1..=8192).contains(&cut)
                    || rest.len() > 3
                    || rest.get(2).is_some_and(|v| v != "bare")
                {
                    return Err(USAGE.into());
                }
                run(name, mode, cut, setup(name, n, rest.len() == 3)?, &mut out)?;
                Ok(())
            }
            _ => Err(USAGE.into()),
        }
    };
    match dispatch() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
