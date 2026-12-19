//! Independently prepared receivers. Treat the diagonal of a fully
//! crossed experiment as a confound, never as the optical-only result.
use super::*;

/// One half unit is the longest flight in every mesh tested. Clear
/// rounding residue in the moving sums by rebuilding from verified zeros.
pub(super) fn settled(fresh: &Medium) -> Result<Medium> {
    let mut dark = background(fresh, true, true)?;
    let law = dark.law();
    let mut spring = dark.budget().mechanical;
    for _ in 0..law.rate / 2 {
        let x = dark.step(&[])?;
        spring += x.work - x.heat;
        let b = dark.budget();
        if b.light != 0.
            || b.stored != 0.
            || (spring - b.mechanical).abs() > 1e-9
            || (b.activity - 1.).abs() > 1e-9
        {
            return Err("independent eye failed to settle in darkness");
        }
    }
    let state = dark.state();
    if state.history.iter().flatten().any(|&x| x != 0.) || !state.other.is_empty() {
        return Err("old signal still in flight");
    }
    Medium::restore(law, state)
}

fn hosts(law: Law) -> Result<Vec<(String, Medium)>> {
    let fresh = written(Prep::new(law), "00")?;
    let empty = background(&fresh, false, false)?;
    let rested = settled(&fresh)?;
    let mut options = vec![
        ("eye".into(), empty.clone()),
        ("strain".into(), background(&fresh, true, false)?),
        ("rays".into(), background(&fresh, false, true)?),
        ("awake".into(), background(&fresh, true, true)?),
        ("settled".into(), rested.clone()),
        ("erase".into(), rested.clone()),
        ("off".into(), rested),
        ("alias".into(), empty),
    ];
    if law == Law::default() {
        for code in ALL {
            let own = written(Prep::new(law), code)?;
            options.push((format!("host_{code}"), settled(&own)?));
        }
    }
    Ok(options)
}

pub(super) const MESHES: [(usize, usize); 4] = [(160, 1), (240, 1), (240, 2), (480, 1)];

pub(super) fn mesh(n: usize, lag: usize) -> Law {
    Law {
        cells: n,
        radius: n / 2,
        rate: n * lag,
        lag,
        ..Law::default()
    }
}

pub(super) fn trials() -> Result {
    heading();
    for (n, lag) in MESHES {
        let law = mesh(n, lag);
        let options = hosts(law)?;
        for code in ALL {
            let source = written(Prep::new(law), code)?;
            for side in SIDES {
                let (body, _) = capture(&source, side == "reverse")?;
                for (name, shell) in &options {
                    let plan = setting(name)?;
                    let out = listen(body.clone(), shell.clone(), plan, |_| {})?;
                    row(name, law, code, side, plan, &out);
                }
            }
        }
    }
    Ok(())
}

pub(super) fn tails() -> Result {
    println!("case,n,rate,incident,until,captured,emitted,bound,peak,received,tail,flying,err_budget,err_spring,limited,{HEADER}");
    for (n, lag) in MESHES {
        let law = mesh(n, lag);
        let source = written(Prep::new(law), "+-")?;
        let host = written(Prep::new(law), "00")?;
        for (name, sea) in [
            ("free", background(&host, false, false)?),
            ("settled", settled(&host)?),
        ] {
            let plan = Plan {
                extended: true,
                ..setting(name)?
            };
            for side in SIDES {
                let (body, _) = capture(&source, side == "reverse")?;
                let x = listen(body, sea.clone(), plan, |_| {})?;
                let a = x.end;
                println!("{name},{n},{},{side},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.5e},{:.5e},{},{}",
                    law.rate,a.step/law.rate,x.captured,a.emitted,a.bound,x.peak,a.received,x.tail,
                    a.flying,x.error,x.spring_error,x.limited,tape_csv(x.tape));
            }
        }
    }
    Ok(())
}

const RETAIN: [f64; 7] = [0., 0.0625, 0.125, 0.25, 0.5, 0.75, 1.];

fn retain(retained: f64) -> Result<Plan> {
    let mut plan = setting("settled")?;
    if retained == 0. {
        plan.cut = Cut::Quench;
    } else {
        // A half unit of loss at amplitude rate -ln(f)
        // leaves fraction f of the original energy.
        plan.hold_loss = Some(-retained.ln());
    }
    Ok(plan)
}

pub(super) fn shutters() -> Result {
    let law = Law::default();
    let host = settled(&written(Prep::new(law), "00")?)?;
    let (body, _) = capture(&written(Prep::new(law), "+-")?, false)?;
    println!("retained,step,aperture,received,emitted");
    for f in RETAIN {
        let plan = Plan {
            every_tick: true,
            ..retain(f)?
        };
        listen(body.clone(), host.clone(), plan, |s| {
            println!(
                "{f},{},{:.14e},{:.14e},{:.14e}",
                s.step, s.aperture, s.received, s.emitted
            );
        })?;
    }
    Ok(())
}

pub(super) fn power() -> Result {
    println!("n,rate,code,incident,retained,captured,heat,bound,emitted,flying,received,first,last_open,open,gaps,reopen,longest,err_budget,err_spring,limited,{HEADER}");
    for (n, lag) in MESHES {
        let law = mesh(n, lag);
        let host = settled(&written(Prep::new(law), "00")?)?;
        for code in ALL {
            if law != Law::default() && code != "+-" {
                continue;
            }
            let source = written(Prep::new(law), code)?;
            for side in SIDES {
                let (body, _) = capture(&source, side == "reverse")?;
                for retained in RETAIN {
                    let plan = retain(retained)?;
                    let x = listen(body.clone(), host.clone(), plan, |_| {})?;
                    let a = x.end;
                    println!("{n},{},{code},{side},{retained},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{},{},{},{},{:.5e},{:.5e},{},{}",
                        law.rate,x.captured,a.heat,a.bound,a.emitted,a.flying,a.received,step(x.first),
                        step(x.last_open),x.open,x.gaps,x.reopen,x.longest,x.error,x.spring_error,x.limited,
                        tape_csv(x.tape));
                }
            }
        }
    }
    Ok(())
}

/// Only the sender changes here. Gain is applied later to the measured
/// tape. The two timing variations keep the age of the receiver fixed.
pub(super) fn transfer() -> Result {
    heading();
    let law = Law::default();
    let host = settled(&written(Prep::new(law), "00")?)?;
    for name in [
        "faint", "strong", "low", "high", "gentle", "heavy", "early", "late", "outside",
    ] {
        let mut prep = Prep::new(law);
        let mut plan = setting("settled")?;
        match name {
            "faint" => prep.impulse *= 0.95,
            "strong" => prep.impulse *= 1.05,
            "low" => prep.ripple -= 0.0001,
            "high" => prep.ripple += 0.0001,
            "gentle" => prep.law.damping *= 0.99,
            "heavy" => prep.law.damping *= 1.01,
            "early" => plan.wait -= law.dt(),
            "late" => plan.wait += law.dt(),
            _ => (),
        }
        for code in ALL {
            let outsider = name == "outside";
            if outsider && code != "+0" {
                continue;
            }
            let source = if outsider {
                let run = prep.prepare(code, [false, false])?;
                if !optics::active_pair(&run, Cell::intensity) {
                    return Err("missing outsider pair");
                }
                run.sea
            } else {
                written(prep, code)?
            };
            for side in SIDES {
                let (body, _) = capture(&source, side == "reverse")?;
                let x = listen(body, host.clone(), plan, |_| {})?;
                row(
                    name,
                    law,
                    if outsider { "X0" } else { code },
                    side,
                    plan,
                    &x,
                );
            }
        }
    }
    Ok(())
}

/// A separate set of ordinary exposures supplies one common passive
/// ceiling. No scale factor learned from a later response is used.
pub(super) fn ceiling(law: Law) -> Result<Vec<f64>> {
    let mut caps = vec![f64::INFINITY; law.cells];
    for code in ALL {
        let source = written(Prep::new(law), code)?;
        let (body, _) = capture(&source, false)?;
        for (limit, m) in caps.iter_mut().zip(body.modes()) {
            *limit = limit.min(m.energy());
        }
    }
    Ok(caps)
}

pub(super) fn envelope() -> Result {
    println!("case,n,rate,code,incident,wait,reset,pixels,captured,heat,retained,short,err_map,emitted,bound,flying,received,open,reopen,last_open,limited,err_budget,err_spring,{HEADER}");
    for (n, lag) in MESHES {
        let law = mesh(n, lag);
        let caps = ceiling(law)?;
        let pixels = caps.iter().filter(|&&x| x > 0.).count();
        let fresh = written(Prep::new(law), "00")?;
        let eyes = [
            ("phase", settled(&fresh)?),
            ("fixed", background(&fresh, false, false)?),
        ];
        for code in ALL {
            let source = written(Prep::new(law), code)?;
            for side in SIDES {
                let (initial, _) = capture(&source, side == "reverse")?;
                let captured = initial.energy();
                let short = initial
                    .modes()
                    .iter()
                    .zip(&caps)
                    .filter(|(m, c)| m.energy() < **c)
                    .count();
                for reset in [false, true] {
                    let mut body = initial.clone();
                    let heat = body.saturate(&caps, reset)?;
                    let error = body
                        .modes()
                        .iter()
                        .zip(&caps)
                        .map(|(m, limit)| (m.energy() - limit).abs())
                        .fold(0., f64::max);
                    for (name, sea) in &eyes {
                        let plan = Plan {
                            eye: *name == "phase",
                            wait: 0.5,
                            ..Plan::default()
                        };
                        let x = listen(body.clone(), sea.clone(), plan, |_| {})?;
                        let err = x.error.max((captured - heat - x.captured).abs());
                        if err > 1e-9 {
                            return Err("energy lost in saturation");
                        }
                        let a = x.end;
                        println!("{name},{n},{},{code},{side},{},{reset},{pixels},{captured:.16e},{heat:.16e},{:.16e},{short},{error:.5e},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{},{},{err:.5e},{:.5e},{}",
                             law.rate,plan.wait,x.captured,a.emitted,a.bound,a.flying,a.received,
                             x.open,x.reopen,step(x.last_open),x.limited,x.spring_error,tape_csv(x.tape));
                    }
                }
            }
        }
    }
    Ok(())
}
