//! One initial-value problem spans all four questions. Change physical
//! coefficients before launch. No rescaling of the returned records.
use super::{drift, Check, Dials, Schedule, Trial, World, COUNT, PER_TURN};
use aether_sea::continuum::{Gravity, Reservoir};

#[derive(Clone, Copy)]
struct Change {
    mass: f64,
    gravity: f64,
    charge: f64,
    heat: f64,
    flash: f64,
}
impl Change {
    const SAME: Self = Self {
        mass: 1.,
        gravity: 1.,
        charge: 1.,
        heat: 1.,
        flash: 1.,
    };
}
struct Voyage {
    world: World,
    log: Dials,
    total: f64,
    torque: f64,
    pool: f64,
    residual: f64,
}
fn voyage(mut t: Trial, k: Change, seed: u64, schedule: Schedule) -> Check<Voyage> {
    let s = t.k.shear.as_mut().unwrap();
    s.density *= k.mass;
    s.rigidity *= k.mass;
    t.amplitude *= k.flash;
    t.model.gravity = Gravity::Contrast(0.008 * k.gravity);
    let mut w = t.build(true)?;
    let mut bath = Reservoir::new(0.01 * k.heat, seed)?;
    let field = w.field_pulse([-t.wind, 0.], 0.65 * k.charge, 0.18)?;
    let torque = field.magnetic_torque + field.electric_torque;
    // The external field pulse ends before the closed energy ledger begins.
    let total = w.budget()?.energy + bath.energy();
    let (log, b) = drift(
        &mut w,
        t.ticks * 16,
        1. / t.ticks as f64,
        schedule,
        Some(&mut bath),
    )?;
    let residual = (w.budget()?.energy + bath.energy() - total - b.work) / total;
    Ok(Voyage {
        world: w,
        log,
        total,
        torque,
        pool: bath.energy(),
        residual,
    })
}

fn trials() -> [(&'static str, Trial, u64); 4] {
    let base = Trial {
        offset: 6.,
        ..Trial::default()
    };
    [
        ("original", base, 211),
        (
            "held_out",
            Trial {
                offset: -4.,
                wind: -0.38,
                amplitude: 0.001,
                ..base
            },
            73,
        ),
        ("refined", Trial { ticks: 32, ..base }, 211),
        ("carried", base.carried(), 211),
    ]
}

fn changes() -> [(&'static str, Change); 7] {
    let heavier = Change {
        mass: 4.,
        ..Change::SAME
    };
    let grav = Change {
        gravity: 0.25,
        ..heavier
    };
    let electric = Change {
        charge: 0.5,
        ..grav
    };
    let compensated = Change {
        heat: 4.,
        ..electric
    };
    [
        ("reference", Change::SAME),
        ("rigidity_density", heavier),
        ("add_gravity", grav),
        ("add_charge", electric),
        ("add_heat", compensated),
        (
            "external_flash_energy",
            Change {
                flash: 0.5,
                ..compensated
            },
        ),
        // Not a power of two: exact field equality can fail in f64.
        (
            "triple",
            Change {
                mass: 3.,
                gravity: 1. / 3.,
                charge: 1. / 3_f64.sqrt(),
                heat: 3.,
                flash: 1.,
            },
        ),
    ]
}

pub(super) fn record(name: &str, trial: &str, schedule: Schedule) -> Check {
    let (_, t, seed) = trials()
        .into_iter()
        .find(|a| a.0 == trial)
        .ok_or("unknown voyage trial")?;
    let (_, k) = changes()
        .into_iter()
        .find(|a| a.0 == name)
        .ok_or("unknown material change")?;
    super::print_dials(&voyage(t, k, seed, schedule)?.log)
}

pub(in crate::lab::paradox) fn identity(extended: bool) -> Check {
    println!(
        "trial,case,mass_ratio,rigidity_ratio,gravity_ratio,charge_ratio,bath_ratio,flash_ratio,mean_density,\
          initial_energy,torque,final_bath,relative_residual,state_equal,raw_dials_equal,\
          compared,different,remote_different,maximum_bins"
    );
    for (label, t, seed) in trials() {
        if !extended && label != "original" {
            continue;
        }
        let a = voyage(t, Change::SAME, seed, Schedule::Even)?;
        let x = a.log.expose(1e-9, PER_TURN, COUNT)?;
        for (name, k) in changes() {
            if label != "original"
                && !matches!(
                    name,
                    "reference" | "add_heat" | "external_flash_energy" | "triple"
                )
            {
                continue;
            }
            let target = if name == "reference" {
                None
            } else {
                Some(voyage(t, k, seed, Schedule::Even)?)
            };
            let b = target.as_ref().unwrap_or(&a);
            let y = b.log.expose(1e-9, PER_TURN, COUNT)?;
            let d = x.compare(&y)?;
            let remote = x.b.iter().zip(&y.b).filter(|(a, b)| a != b).count();
            let mean = b.world.density().iter().sum::<f64>() / b.world.mesh().cells() as f64;
            println!(
                "{label},{name},{},{},{},{},{},{},{mean:.10e},{:.10e},{:.10e},{:.10e},\
                {:.10e},{},{},{},{},{remote},{}",
                k.mass,
                k.mass,
                k.gravity,
                k.charge,
                k.heat,
                k.flash,
                b.total,
                b.torque,
                b.pool,
                b.residual,
                a.world.freeze() == b.world.freeze(),
                a.log.a == b.log.a && a.log.b == b.log.b,
                d.compared,
                d.differing,
                d.maximum
            );
        }
    }
    Ok(())
}

// Compare the same observation under a different machine, a different
// event schedule, and a different material with a fixed schedule.
pub(super) fn schedule() -> Check {
    println!("case,ticks,first_residual,second_residual,state_equal,raw_dials_equal,compared,different,remote_different,maximum_bins");
    let matched = changes()
        .into_iter()
        .find(|(name, _)| *name == "add_heat")
        .unwrap()
        .1;
    for (_, t, seed) in trials()
        .into_iter()
        .filter(|r| matches!(r.0, "original" | "refined"))
    {
        let one = |s, k| voyage(t, k, seed, s);
        let peer = one(Schedule::Peers(211), Change::SAME)?;
        let exposure = peer.log.expose(1e-9, PER_TURN, COUNT)?;
        for (tag, s, k) in [
            ("same_events", Schedule::Audit(211), Change::SAME),
            ("other_events", Schedule::Audit(73), Change::SAME),
            ("even", Schedule::Even, Change::SAME),
            ("rescaled", Schedule::Peers(211), matched),
        ] {
            let r = one(s, k)?;
            let e = r.log.expose(1e-9, PER_TURN, COUNT)?;
            let d = exposure.compare(&e)?;
            let remote = exposure.b.iter().zip(e.b).filter(|(a, b)| *a != b).count();
            println!(
                "{tag},{},{:.10e},{:.10e},{},{},{},{},{remote},{}",
                t.ticks,
                peer.residual,
                r.residual,
                peer.world.freeze() == r.world.freeze(),
                peer.log.a == r.log.a && peer.log.b == r.log.b,
                d.compared,
                d.differing,
                d.maximum
            );
        }
    }
    Ok(())
}
