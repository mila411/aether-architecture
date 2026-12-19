//! Keep the operator's timing and accounting outside the experiment.
use super::*;
use source::Track;

pub(super) fn quiet(law: Law) -> Result<Medium> {
    Medium::new(law, |_| Cell {
        activity: [0.5; 2],
        ..Cell::default()
    })
}

pub(super) struct Run {
    pub track: Track,
    pub received: f64,
    pub front: Option<usize>,
    pub wake: Option<usize>,
    pub finish: Option<usize>,
    pub bench: Bench,
    pub relay: Track,
    pub escaped: f64,
    pub delivered: f64,
    pub first_delivery: Option<usize>,
    pub err: f64,
    spring_err: f64,
    clips: usize,
}

pub(super) fn launch(
    sea: Medium,
    scene: Scene,
    clock: Clock,
    log: impl FnMut(usize, &Run, f64),
) -> Result<Run> {
    observe(sea, scene, clock, None, log)
}

pub(super) fn observe(
    sea: Medium,
    scene: Scene,
    clock: Clock,
    lamp: Option<Lamp>,
    mut log: impl FnMut(usize, &Run, f64),
) -> Result<Run> {
    let law = sea.law();
    let mount = Mount {
        source: 5 * law.cells / 6,
        eye: law.cells / 6,
        unit: UNIT,
    };
    let gap = law.cells / 3;
    let init = sea.budget();
    if init.light != 0. || init.stored != 0. {
        return Err("unexpected previous light");
    }
    let bench = Bench::new(sea, mount, scene.material, clock, scene.guide(law.rate)?)?;
    let bench = if let Some(c) = lamp {
        bench.with_lamp(c)?
    } else {
        bench
    };
    let initial = bench.in_flight();
    let mut out = Run {
        track: Track::default(),
        relay: Track::default(),
        escaped: 0.,
        delivered: 0.,
        first_delivery: None,
        received: 0.,
        front: None,
        wake: None,
        finish: None,
        bench,
        err: 0.,
        spring_err: 0.,
        clips: 0,
    };
    let mut mechanical = init.mechanical;
    for k in 1..=HORIZON * law.rate {
        let step = out.bench.step()?;
        let b = &out.bench;
        if let Some(t) = step.link {
            out.relay.observe(
                k,
                t.upstream,
                b.upstream().ok_or("missing upstream body")?.energy(),
            )?;
            out.escaped += t.escaped;
            out.delivered += t.arrived;
            if t.arrived > 0. {
                out.first_delivery.get_or_insert(k);
            }
        }
        let eye = b.eye();
        let amount = step.paid;
        out.track.observe(k, step.source, b.body().energy())?;
        out.received += amount;
        if amount > 0. {
            if out.track.first.is_none_or(|j| k + 1 < j + gap) {
                return Err("light travelled beyond a local front");
            }
            out.front.get_or_insert(k);
        }
        if eye.status() != Status::Waiting {
            out.wake.get_or_insert(k);
        }
        if eye.status() == Status::Full {
            out.finish.get_or_insert(k);
        }
        let budget = b.sea().budget();
        let at_eye = eye.stored() + eye.heat() + eye.clock_energy();
        for residual in [
            out.received - at_eye,
            UNIT * out.track.emitted - budget.light - at_eye,
            budget.activity - init.activity,
            UNIT * (out.track.incident - b.body().energy() - out.track.heat())
                - budget.light
                - at_eye,
        ] {
            if !residual.is_finite() {
                return Err("non-finite optical ledger");
            }
            out.err = out.err.max(residual.abs());
        }
        mechanical += step.strain.work - step.strain.heat;
        out.clips += step.strain.limited;
        out.spring_err = out.spring_err.max((mechanical - budget.mechanical).abs());
        if out.spring_err.max(out.err) > 1e-9 {
            return Err("world budget did not close");
        }
        log(k, &out, amount);
    }
    let upstream = out.bench.upstream().map_or(0., Body::energy);
    let paid = out.track.incident + upstream + out.relay.heat() + out.escaped;
    out.err = out
        .err
        .max((initial - out.bench.in_flight() - UNIT * paid).abs());
    if out.err > 1e-10 {
        return Err("guide account");
    }
    Ok(out)
}

fn heading() {
    println!("set,case,n,rate,prefix,threshold,loss,turns,shutter,source,front,wake,finish,status,bins,initial,bound,heat,emitted,flying,received,clock,spent,stored,err_source,err_total,err_strain,limited,{RECORD}");
}

fn row(set: &str, name: &str, scene: Scene, clock: Clock, r: Run) {
    let law = r.bench.sea().law();
    let e = r.bench.eye();
    println!("{set},{name},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.5e},{:.5e},{:.5e},{},{}",
        law.cells,law.rate,scene.prefix,clock.threshold,clock.loss,clock.turns,clock.shutter,mark(r.track.first),mark(r.front),mark(r.wake),mark(r.finish),e.status().name(),e.sealed(),
        UNIT*r.track.incident,UNIT*r.bench.body().energy(),UNIT*r.track.heat(),UNIT*r.track.emitted,r.bench.sea().budget().light,r.received,e.clock_energy(),e.heat(),e.stored(),r.track.err,r.err,r.spring_err,r.clips,tape(e.tape()));
}

pub(super) fn measure(scene: Scene) -> Result {
    let x = launch(
        quiet(Law::default())?,
        scene,
        Clock::default(),
        |_, _, _| {},
    )?;
    println!("{RECORD}");
    if let Some(t) = x.bench.eye().tape() {
        println!("{}", tape(Some(t)));
    }
    Ok(())
}

pub(super) fn survey(trace: bool) -> Result {
    if trace {
        println!("case,step,emitted,flying,withdrawn,pilot,heat,stored,bins,status");
        for name in ["cue", "dark", "opposite", "early"] {
            launch(
                quiet(Law::default())?,
                named(name)?,
                Clock::default(),
                |k, r, taken| {
                    if !k.is_multiple_of(4)
                        && ![r.front, r.wake, r.finish, r.track.first].contains(&Some(k))
                    {
                        return;
                    }
                    let eye = r.bench.eye();
                    println!(
                        "{name},{k},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{},{}",
                        r.track.emitted * UNIT,
                        r.bench.sea().budget().light,
                        taken,
                        eye.clock_energy(),
                        eye.heat(),
                        eye.stored(),
                        eye.sealed(),
                        eye.status().name()
                    );
                },
            )?;
        }
        return Ok(());
    }
    heading();
    let default = Clock::default();
    let trial = |set: &str, name: &str, sea: Medium, scene: Scene, clock: Clock| -> Result {
        let r = launch(sea, scene, clock, |_, _, _| {})?;
        row(set, name, scene, clock, r);
        Ok(())
    };
    for (n, lag) in GRIDS {
        let law = hosts::mesh(n, lag);
        let sea = quiet(law)?;
        for name in NAMES {
            trial("grid", name, sea.clone(), named(name)?, default)?;
        }
    }
    let law = Law::default();
    let sea = quiet(law)?;
    let rested = hosts::settled(&written(Prep::new(law), "00")?)?;
    for name in ["cue", "dark", "opposite", "early", "detuned"] {
        let base = named(name)?;
        for (set, clock) in [
            (
                "hard",
                Clock {
                    threshold: 1e-3,
                    ..default
                },
            ),
            (
                "slow",
                Clock {
                    turns: 0.4,
                    ..default
                },
            ),
            (
                "fast",
                Clock {
                    turns: 1.5,
                    ..default
                },
            ),
            (
                "wane",
                Clock {
                    loss: 0.45,
                    ..default
                },
            ),
            (
                "blind",
                Clock {
                    pilot: 0.,
                    ..default
                },
            ),
            (
                "gate",
                Clock {
                    shutter: true,
                    ..default
                },
            ),
        ] {
            trial(set, name, sea.clone(), base, clock)?;
        }
        trial(
            "later",
            name,
            sea.clone(),
            Scene { prefix: 1., ..base },
            default,
        )?;
        trial("settled", name, rested.clone(), base, default)?;
        trial(
            "moving",
            name,
            rested.clone(),
            base,
            Clock {
                shutter: true,
                ..default
            },
        )?;
    }
    Ok(())
}
