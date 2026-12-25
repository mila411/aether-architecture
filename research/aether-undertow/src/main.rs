#![forbid(unsafe_code)]
use aether_undertow::exchange::{self, Past};
use aether_undertow::rotor::{Material, Medium};
use aether_undertow::{Bend, Launch, Mouth, Profile, Reading, Sheet};
use std::io::{self, Read};
use std::process::ExitCode;

const USAGE: &str = "undertow commands
    demo
    frame LABEL X T
    draw X T U...
    capture LABEL
    resume X FLIGHT [COLUMN]
    bend LABEL X T RATE
    port LABEL X TICK|off WORK
    send LABEL X TICK|off WORK PRICE
    exchange cold|prepared COUPLING|critical TROUGH_MULTIPLE
    rotor SIGN DIRECTIONS RATE FREQUENCY
LABEL is A, B, P, Q, S or D";

fn number(s: &str) -> Result<f64, &'static str> {
    s.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && v.abs() <= 4096.)
        .ok_or("expected a finite number of magnitude at most 4096")
}
fn launch(s: &str) -> Result<Profile, &'static str> {
    Ok(match s {
        "A" => Launch::A,
        "B" => Launch::B,
        "P" => Launch::P,
        "Q" => Launch::Q,
        "S" => Launch::S,
        "D" => Launch::D,
        _ => return Err("unknown launch"),
    }
    .profile())
}
fn display(r: Reading) {
    println!("light,flux,optical,internal,total,energy_flux");
    println!(
        "{:.15},{:.15},{:.15},{:.15},{:.15},{:.15}",
        r.light,
        r.flux,
        r.optical(),
        r.internal(),
        r.energy,
        r.energy_flux
    )
}
fn show(p: Profile, x: &str, t: &str) -> Result<(), &'static str> {
    let (x, t) = (number(x)?, number(t)?);
    if t < 0. {
        return Err("use a non-negative age");
    }
    display(p.read(x, t));
    Ok(())
}

fn run(args: &[&str]) -> Result<(), &'static str> {
    match args {
        ["port", l, x, t, g] | ["send", l, x, t, g, _] => {
            let p = launch(l)?;
            let m = Mouth {
                x: number(x)?,
                tick: if *t == "off" { None } else { Some(number(t)?) },
                work: number(g)?,
            };
            let r = m.run(&p)?;
            if args[0] == "send" {
                for c in r.wire(number(args[5])?)?.chars() {
                    println!("{c}")
                }
            } else {
                println!("start,end,channel,incoming,returned,net");
                for e in &r.transfers {
                    println!(
                        "{:.15},{:.15},{},{:.15},{:.15},{:.15}",
                        e.window.from,
                        e.window.to,
                        e.window.channel.letter(),
                        e.into,
                        e.back,
                        e.net()
                    );
                }
                eprintln!(
                    "clear {:.12}  clock {:.12}  load {:.12}  total {:.12}",
                    r.clear,
                    r.clock,
                    r.load,
                    r.energy()
                );
            }
        }
        ["exchange", past, coupling, flight] => {
            let m = match *coupling {
                "critical" => exchange::Material::critical(),
                s => exchange::Material::new(number(s)?)?,
            };
            let p = match *past {
                "cold" => Past::Cold,
                "prepared" => Past::Prepared,
                _ => return Err("use cold or prepared"),
            };
            let ratio = number(flight)?;
            if !(0. ..=8.).contains(&ratio) {
                return Err("expected a multiple in [0,8]");
            }
            let t = m.trough() * ratio;
            let v = m.cut(p, t, 128);
            println!("coupling,age,light,flux,variance,odd,local,local_rate,signed_local,curvature,total,standing,stream_gap,local_gap,density_gap");
            println!("{:.15},{:.15},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
             m.coupling(),t,v.light,v.flux,v.variance,v.odd,v.local,v.local_rate,v.signed_local,v.curvature,v.total,v.standing,v.stream_gap,v.local_gap,v.density_gap);
        }
        ["rotor", s, n, r, w] => {
            let r = r.parse::<usize>().map_err(|_| "invalid step count")?;
            let mut world = Medium::new(
                s.parse().map_err(|_| "invalid sign")?,
                n.parse().map_err(|_| "invalid directions")?,
                r,
                Material {
                    frequency: number(w)?,
                    ..Material::default()
                },
            )?;
            println!("age,optical,internal,mechanical,total,radius_zero,radius_one,peak");
            for j in 0..=2 * r {
                if j > 0 {
                    world.advance()?
                }
                if (j * 16) % r != 0 && j % r != 0 {
                    continue;
                }
                let b = world.budget();
                println!(
                    "{:.8},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                    j as f64 / r as f64,
                    b.optical,
                    b.internal,
                    b.mechanical,
                    b.total(),
                    world.rotors()[0].radius(),
                    world.rotors()[world.width() / 2].radius(),
                    b.peak_radius
                )
            }
        }
        ["bend", label, x, t, w] => {
            let t = number(t)?;
            if t < 0. {
                return Err("use a non-negative age");
            }
            let b = Bend { rate: number(w)? };
            display(b.read(&launch(label)?, number(x)?, t));
        }
        ["demo"] => {
            println!("launch,time,site,light,all_optical,all_internal,all_energy");
            for (l, x, times) in [
                (Launch::A, 7., [2.5, 4., 5., 5.5]),
                (Launch::B, 7., [2.5, 4., 5., 5.5]),
                (Launch::P, 2., [0., 4., 6., 8.]),
                (Launch::Q, 2., [0., 4., 6., 8.]),
            ] {
                let p = l.profile();
                for t in times {
                    let e = p.optical(t);
                    println!(
                        "{l:?},{t},{x},{:.12},{:.12},{:.12},{:.12}",
                        p.light(x, t),
                        e,
                        p.energy() - e,
                        p.energy()
                    );
                }
            }
        }
        ["draw", x, t, values @ ..] => show(
            Profile::new(values.iter().map(|v| number(v)).collect::<Result<_, _>>()?)?,
            x,
            t,
        )?,
        ["frame", label, x, t] => show(launch(label)?, x, t)?,
        ["capture", label] => {
            let sheet = Sheet::capture(&launch(label)?);
            for row in sheet.samples().chunks_exact(sheet.width()) {
                println!(
                    "{}",
                    row.iter().map(f64::to_string).collect::<Vec<_>>().join(" ")
                );
            }
        }
        ["resume", x, s, opts @ ..] if opts.len() <= 1 => {
            let (x, s) = (number(x)?, number(s)?);
            let mut bytes = String::new();
            const LIMIT: u64 = 8 * 1024 * 1024;
            io::stdin()
                .lock()
                .take(LIMIT + 1)
                .read_to_string(&mut bytes)
                .map_err(|_| "invalid sheet")?;
            if bytes.len() as u64 > LIMIT {
                return Err("sheet too large");
            }
            let mut rows = bytes.lines();
            let n = rows
                .next()
                .ok_or("missing angular sheet")?
                .split_whitespace()
                .count();
            if !(2..=512).contains(&n)
                || rows.count() != n
                || bytes.lines().any(|r| r.split_whitespace().count() != n)
            {
                return Err("invalid sheet shape");
            }
            let mut sheet = Sheet::from_samples(
                bytes
                    .split_whitespace()
                    .map(number)
                    .collect::<Result<_, _>>()?,
            )?;
            if let [column] = opts {
                let slot = column
                    .parse::<usize>()
                    .ok()
                    .filter(|&j| j < n)
                    .ok_or("invalid column")?;
                sheet = sheet.repeat_column(slot);
            }
            display(sheet.fly(x, s))
        }
        _ => return Err(USAGE),
    }
    Ok(())
}
fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
