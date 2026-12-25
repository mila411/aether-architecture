#![forbid(unsafe_code)]
use aether_riffle::{
    bed::{spent, Bed, Reaction},
    contact::Encounters,
    continuous::Streams,
    four::{Eye, Mirror, Ring, A, DARK, MAX_STEPS},
    hand::{Hand, Pool},
    shell::{lamp, Frame, Layout},
    Field, Mixer, FOUR, SIX,
};
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

const USAGE: &str = "riffle commands
  collisions flight|pause QQQQ [INDEX ...]
  lamp
  contact QQQQ [CENTER]
  streams RATE TIME [RETAINED_AT_DARK]
  field a|b|dark
  scatter STATE
  fly STATE INDEX
  movie frame|energy|site|intensity STEPS
  stream mirror|match|quiet STEPS
  watch
  bind|glow three|either|two|four STATE [INDEX ...]
  read
  hand old|other|inverse|dark right|left|still STEPS [BACKGROUND]
QQQQ encodes four local sums. STATE holds four or six pairs of plus and minus counts.";

fn steps(s: &str, max: usize) -> Result<usize, &'static str> {
    s.parse::<usize>()
        .ok()
        .filter(|&v| v <= max)
        .ok_or("step count outside bounds")
}
fn show<const N: usize>(
    s: &str,
    branch: Option<&str>,
    layout: [isize; 4],
) -> Result<(), &'static str> {
    let field = s.parse::<Field<N>>()?;
    let mixer = Mixer::new(layout);
    if let Some(index) = branch {
        println!(
            "{}",
            mixer.branch(field, index.parse().map_err(|_| "use a branch number")?)?
        );
    } else {
        let outcomes = mixer.scatter(field);
        println!("field,ways,total,light_eighths,hidden_eighths");
        for (s, n) in outcomes.rows {
            let [k, h, _] = s.energy();
            println!("{s},{n},{},{k},{h}", outcomes.denominator);
        }
    }
    Ok(())
}
fn movie(eye: &str, n: &str) -> Result<(), &'static str> {
    let eye = match eye {
        "frame" => Eye::Frame,
        "energy" => Eye::Energy,
        "site" => Eye::Site,
        "intensity" => Eye::Intensity,
        _ => return Err(USAGE),
    };
    let limit = steps(n, MAX_STEPS)?;
    let law = Ring::default();
    println!("step,numerator,denominator,probability");
    for j in 0..=limit {
        let r = law.mimic(eye, j)?;
        println!("{j},{},{},{:.12e}", r.0, r.1, r.value());
    }
    Ok(())
}
fn stream(kind: &str, n: &str) -> Result<(), &'static str> {
    if !matches!(kind, "mirror" | "match" | "quiet") {
        return Err(USAGE);
    }
    let mut mirror = Mirror::cold().step();
    let mut field = DARK;
    let gas = Mixer::new(FOUR);
    for t in 1..=steps(n, MAX_STEPS)? {
        mirror = mirror.step();
        match kind {
            "mirror" => field = mirror.field(),
            "match" | "quiet" => {
                // Deliberate witnesses of support, not random samples.
                let next = if kind == "match" && t % 2 == 1 {
                    A
                } else {
                    DARK
                };
                if gas.scatter(field).count(next) == 0 {
                    return Err("impossible observation");
                }
                field = next;
            }
            _ => return Err(USAGE),
        }
        println!("{}", field.0[0].sum());
    }
    Ok(())
}

// The child gets one signed observation at a time and knows the phase of
// the cut. The compatible mirror and the mixed histories play different
// roles. A reader may reject the mirror but never identify a past at D.
fn watch() -> Result<(), &'static str> {
    let chain = Ring::default();
    let mut law = chain.at(DARK)?;
    let mut mirror = Mirror::cold().step();
    let mut consistent = true;
    let mut writer = io::stdout().lock();
    for input in io::stdin().lock().lines() {
        let level = input
            .map_err(|_| "observation failed")?
            .trim()
            .parse::<i8>()
            .map_err(|_| "use a signed observation")?;
        mirror = mirror.step();
        consistent &= level == mirror.field().0[0].sum();
        chain.advance(&mut law, |s| s.0[0].sum() == level)?;
        let like = law.total();
        if like.0 == 0 {
            return Err("impossible observation");
        }
        let decision = if consistent { "both" } else { "mixed" };
        writeln!(writer, "{decision} {like}")
            .and_then(|_| writer.flush())
            .map_err(|_| "report failed")?;
    }
    Ok(())
}

fn react(mode: &str, law: &str, state: &str, branches: &[&str]) -> Result<(), &'static str> {
    let reaction = match law {
        "three" => Reaction::Three,
        "two" => Reaction::Two,
        "either" => Reaction::EitherThree,
        "four" => Reaction::Four,
        _ => return Err(USAGE),
    };
    let mixer = Mixer::new(SIX);
    let (mut bed, first) = Bed::new(state.parse()?, reaction);
    // A batch replay has all its choices up front. Check the entire
    // path before a downstream client can act on its first transfer.
    let mut events = first.count_ones();
    for &j in branches {
        events += bed
            .step(&mixer, j.parse().map_err(|_| "use a branch number")?)?
            .count_ones();
    }
    let mut out = io::stdout().lock();
    if mode == "bind" {
        for _ in 0..events {
            writeln!(out, "W")
                .and_then(|_| out.flush())
                .map_err(|_| "wire failed")?;
        }
    } else {
        let [a, b, c, d, e, f] = bed.active().light();
        writeln!(out, "{a} {b} {c} {d} {e} {f}").map_err(|_| "wire failed")?;
    }
    Ok(())
}

fn read() -> Result<(), &'static str> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let frame = line
            .map_err(|_| "read failed")?
            .split_ascii_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<i8>, _>>()
            .map_err(|_| "use signed levels")?;
        let done = spent(frame.try_into().map_err(|_| "expected six sites")?)?;
        writeln!(out, "{}", if done { "spent" } else { "open" })
            .and_then(|_| out.flush())
            .map_err(|_| "wire failed")?;
    }
    Ok(())
}

fn collisions(layout: &str, frame: &str, ordinals: &[&str]) -> Result<(), &'static str> {
    let law = match layout {
        "flight" => Layout::Flight,
        "pause" => Layout::Pause,
        _ => return Err(USAGE),
    };
    let mut s = frame.parse::<Frame>()?;
    let mut path = vec![s];
    for k in ordinals {
        s = law.branch(s, k.parse().map_err(|_| "use a choice number")?)?;
        path.push(s);
    }
    let show = |t: usize, s: Frame, n: u32| {
        let [a, b, c, d] = s.light();
        println!("{t},{s},{a},{b},{c},{d},{n}");
    };
    println!("step,frame,a,b,c,d,ways");
    if ordinals.is_empty() {
        for (next, n) in law.distribute(s) {
            show(1, next, n)
        }
    } else {
        for (i, t) in path.into_iter().enumerate() {
            show(i, t, 1);
        }
    }
    Ok(())
}

fn listen() -> Result<(), &'static str> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let m = line
            .map_err(|_| "read failed")?
            .trim()
            .parse()
            .map_err(|_| "use one signed level")?;
        writeln!(out, "{}", if lamp(m)? { "lit" } else { "dark" })
            .and_then(|_| out.flush())
            .map_err(|_| "wire failed")?;
    }
    Ok(())
}

fn run(args: &[&str]) -> Result<(), &'static str> {
    match args {
        ["collisions", layout, s, ordinals @ ..] => collisions(layout, s, ordinals)?,
        ["lamp"] => listen()?,
        ["contact", code, more @ ..] if more.len() <= 1 => {
            let f = code.parse()?;
            let law = Encounters::default();
            let row = if let Some(site) = more.first() {
                law.at(f, steps(site, 3)?)?
            } else {
                law.row(f)
            };
            let total = row.values().sum::<u32>();
            println!("frame,a,b,c,d,ways,total");
            for (s, n) in row {
                let [a, b, c, d] = s.light();
                println!("{s},{a},{b},{c},{d},{n},{total}");
            }
        }
        ["streams", rate, age, more @ ..] if more.len() <= 1 => {
            let gas = Streams::new(rate.parse().map_err(|_| USAGE)?)?;
            let t = age.parse().map_err(|_| USAGE)?;
            let s = if let Some(r) = more.first() {
                gas.dark(t, r.parse().map_err(|_| USAGE)?)?
            } else {
                gas.cold(t)?
            };
            println!("light,flux,energy_mode,energy_flux");
            println!(
                "{:.15e},{:.15e},{:.15e},{:.15e}",
                s.light, s.flux, s.ripple, s.transport
            );
        }
        ["field", launch] => {
            let outgoing = match *launch {
                "a" => A,
                "b" => A.inverted(),
                "dark" => DARK,
                _ => return Err(USAGE),
            };
            let state = if *launch == "dark" {
                outgoing
            } else {
                let out = Mixer::new(FOUR).scatter(outgoing);
                if out.rows.len() != 1 {
                    return Err("launch has several successors");
                }
                out.rows[0].0
            };
            println!("{state}");
        }
        ["scatter", s] | ["fly", s, _] => {
            let ord = args.get(2).copied();
            match s.len() {
                8 => show::<4>(s, ord, FOUR)?,
                12 => show::<6>(s, ord, SIX)?,
                _ => return Err(USAGE),
            }
        }
        ["movie", eye, n] => movie(eye, n)?,
        ["stream", kind, n] => stream(kind, n)?,
        ["watch"] => watch()?,
        [mode @ ("bind" | "glow"), law, state, branches @ ..] => react(mode, law, state, branches)?,
        ["read"] => read()?,
        ["hand", start, law, n, more @ ..] if more.len() <= 1 => {
            let hand = match *law {
                "right" => Hand::Right,
                "left" => Hand::Left,
                "still" => Hand::Still,
                _ => return Err(USAGE),
            };
            let mut state = match *start {
                "old" => Pool::RETURN,
                "other" => Pool::OTHER,
                "inverse" => Pool::OTHER.inverted(),
                "dark" => Pool::DARK,
                _ => return Err(USAGE),
            }
            .background(steps(more.first().copied().unwrap_or("0"), 10000)? as u16)?;
            let limit = steps(n, 128)?;
            println!("age,population,u0,u1,u2,optical");
            for j in 0..=limit {
                let [x, y, z] = state.light();
                println!("{j},{state},{x},{y},{z},{:.12}", state.optical());
                state = state.step(hand)?;
            }
        }
        _ => return Err(USAGE),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run(&std::env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
