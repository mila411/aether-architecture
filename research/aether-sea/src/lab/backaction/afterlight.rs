//! Re-emission from the first eye and the optical record of a late one.
use super::*;
use aether_sea::continuity::local::afterlight::Response;

mod field;
mod hosts;
mod reader;
pub mod recall;
mod shared;
use self::field::*;

const HEADER: &str = "b1,b2,b3,b4,b5,b6,b7,b8";
const SIDES: [&str; 2] = ["direct", "reverse"];
const CASES: &[&str] = &[
    "free", "eye", "warm", "warm_eye", "reset", "quench", "locked", "half", "eighth", "loss",
];

fn setting(name: &str) -> Result<Plan> {
    let mut p = Plan::default();
    match name {
        "free" | "warm" => (),
        "eye" | "warm_eye" | "strain" | "rays" | "awake" => p.eye = true,
        "settled" | "erase" | "off" | "phase" | "level" => {
            p.eye = true;
            p.wait = 0.5;
            p.cut = match name {
                "erase" => Cut::Reset,
                "off" => Cut::Quench,
                _ => Cut::Free,
            };
        }
        _ if name.strip_prefix("host_").is_some_and(|s| ALL.contains(&s)) => {
            p.eye = true;
            p.wait = 0.5;
        }
        "alias" => p.wait = 9. / 32.,
        "reset" => p.cut = Cut::Reset,
        "quench" => p.cut = Cut::Quench,
        "locked" => p.response.turns = 0.,
        "half" => p.wait = 0.5,
        "eighth" => p.wait = 0.125,
        "loss" => {
            p.wait = 4.;
            p.response.loss = 0.125;
        }
        _ => return Err("unknown experiment"),
    }
    Ok(p)
}

fn tape_csv(x: Tape) -> String {
    x.map(|v| format!("{v:.16e}")).join(",")
}

fn step(k: Option<usize>) -> String {
    k.map(|v| v.to_string()).unwrap_or_default()
}

fn heading() {
    println!("case,n,rate,code,incident,wait,loss,captured,discarded,gap,first,detectable,last_open,bound,heat,emitted,flying,received,old_spring,work,dissipated,spring,err_budget,err_spring,limited,{HEADER}");
}

fn row(case: &str, law: Law, code: &str, side: &str, plan: Plan, x: &Record) {
    let a = x.end;
    println!("{case},{},{},{code},{side},{},{},{:.16e},{:.16e},{},{},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.5e},{:.5e},{},{}",
        law.cells, law.rate, plan.wait, plan.response.loss, x.captured,x.removed,x.gap,step(x.first),
        step(x.detectable),step(x.last_open),a.bound,a.heat,a.emitted,a.flying,a.received,
        x.initial_spring,x.work,x.dissipated,x.spring,x.error,x.spring_error,x.limited,tape_csv(x.tape));
}

fn measure(code: &str, side: &str, name: &str, course: bool) -> Result<Record> {
    if !SIDES.contains(&side) {
        return Err("choose direct or reverse");
    }
    let plan = setting(name)?;
    let law = Law::default();
    let source = written(Prep::new(law), code)?;
    let (mut body, warm) = capture(&source, side == "reverse")?;
    if matches!(name, "phase" | "level") {
        body.saturate(&hosts::ceiling(law)?, name == "level")?;
    }
    let fresh = written(Prep::new(law), "00")?;
    let sea = match name {
        "warm" | "warm_eye" => warm,
        "settled" | "erase" | "off" | "phase" | "level" => hosts::settled(&fresh)?,
        "awake" => background(&fresh, true, true)?,
        "strain" => background(&fresh, true, false)?,
        "rays" => background(&fresh, false, true)?,
        _ => match name.strip_prefix("host_") {
            Some(own) => hosts::settled(&written(Prep::new(law), own)?)?,
            None => background(&fresh, false, false)?,
        },
    };
    listen(body, sea, plan, |a| {
        if course {
            let t = a.step as f64 / law.rate as f64;
            println!("{name},{code},{side},{t},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e}",
                a.bound,a.kinetic,a.cross,a.heat,a.emitted,a.flying,a.received,a.aperture);
        }
    })
}

fn course() -> Result {
    println!("case,code,incident,t,bound,kinetic,cross,heat,emitted,flying,received,aperture");
    for &name in CASES
        .iter()
        .chain(&["strain", "rays", "awake", "settled", "erase", "off"])
    {
        for side in SIDES {
            measure("+-", side, name, true)?;
        }
    }
    Ok(())
}

fn trials(waits: bool) -> Result {
    heading();
    let base = Law::default();
    let mut groups = vec![("free", Prep::new(base))];
    if !waits {
        for (name, n, lag) in [("coarse", 160, 1), ("step", 240, 2), ("fine", 480, 1)] {
            groups.push((
                name,
                Prep::new(Law {
                    cells: n,
                    radius: n / 2,
                    rate: n * lag,
                    lag,
                    ..base
                }),
            ));
        }
        for (name, impulse) in [("weaker", 0.072), ("stronger", 0.088)] {
            groups.push((
                name,
                Prep {
                    impulse,
                    ..Prep::new(base)
                },
            ));
        }
        for (name, ripple) in [("lower", 0.0199), ("higher", 0.0201)] {
            groups.push((
                name,
                Prep {
                    ripple,
                    ..Prep::new(base)
                },
            ));
        }
    }
    for (group, prep) in groups {
        let law = prep.law;
        let fresh = cold(law)?;
        for code in ALL {
            let source = written(prep, code)?;
            for side in SIDES {
                let (body, warm) = capture(&source, side == "reverse")?;
                let test = |case: &str, plan: Plan| -> Result {
                    let shell = if case.starts_with("warm") {
                        &warm
                    } else {
                        &fresh
                    };
                    let x = listen(body.clone(), shell.clone(), plan, |_| {})?;
                    row(case, law, code, side, plan, &x);
                    Ok(())
                };
                if waits {
                    for i in 0..=16 {
                        test(
                            "hold",
                            Plan {
                                wait: i as f64 / 32.,
                                ..Plan::default()
                            },
                        )?;
                    }
                    for wait in [0., 1., 2., 4., 8., 16., 32., 64., 128.] {
                        let response = Response {
                            loss: 0.125,
                            ..Response::default()
                        };
                        test(
                            "cool",
                            Plan {
                                wait,
                                response,
                                ..Plan::default()
                            },
                        )?;
                    }
                } else if group == "free" {
                    for &name in CASES {
                        test(name, setting(name)?)?;
                    }
                } else {
                    test(group, Plan::default())?;
                }
            }
        }
    }
    Ok(())
}

pub fn run(args: &[String]) -> Check {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    match words.as_slice() {
        ["measure", code, side, rest @ ..] if rest.len() <= 1 => {
            let x = measure(
                code,
                side,
                rest.first().copied().unwrap_or("settled"),
                false,
            )?;
            println!("{HEADER}\n{}", tape_csv(x.tape));
        }
        ["read", rest @ ..] if rest.len() <= 3 => reader::read(rest)?,
        ["calibrate", rest @ ..] if rest.len() <= 1 => {
            reader::calibrate(rest.first().copied().unwrap_or("docs"))?
        }
        ["scores", rest @ ..] if rest.len() <= 1 => {
            reader::scores(rest.first().copied().unwrap_or("docs"))?
        }
        ["report", rest @ ..] if rest.len() <= 1 => replay::compile(
            rest.first().copied().unwrap_or("docs"),
            include_str!("afterlight/observatory.html"),
            &[
                "afterlight/envelope",
                "afterlight/shutters",
                "afterlight/calibration",
                "afterlight/course",
                "afterlight/shared",
                "afterlight/gates",
            ],
            |p, n| {
                let data = replay::table(p, n, None)?;
                if n != "afterlight/course" {
                    return Ok(data);
                }
                // The ledger follows the ordinary incident direction only.
                let mut direct = String::new();
                for (i, line) in data.lines().enumerate() {
                    if i == 0 || line.split(',').nth(2) == Some("direct") {
                        direct.push_str(line);
                        direct.push('\n');
                    }
                }
                Ok(direct)
            },
        )?,
        ["course"] => course()?,
        ["hosts"] => hosts::trials()?,
        ["shared"] => shared::run()?,
        ["gates"] => shared::gates()?,
        ["late", code, light, response] => {
            let x = shared::measure(code, light, response)?;
            println!("{HEADER}\n{}", tape_csv(x.tape));
        }
        ["power"] => hosts::power()?,
        ["shutters"] => hosts::shutters()?,
        ["envelope"] => hosts::envelope()?,
        ["transfer"] => hosts::transfer()?,
        ["tails"] => hosts::tails()?,
        ["trials"] => trials(false)?,
        ["waits"] => trials(true)?,
        _ => return Err("unknown afterlight command or arguments, see sea help".into()),
    }
    Ok(())
}
