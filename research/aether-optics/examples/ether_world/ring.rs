//! Controlled interventions. Readers never see the laboratory columns.
use super::Result;
use aether_optics::ether::{
    recorder::{Reception, Recorder, Side, PERIOD, READ, SETTLE, STEP, WRITE},
    Cell, Constitution, World,
};

const TEXT: &str = "101.0";
const OTHER: &str = "010.1";

fn prepare(word: &str, k: Constitution, angle: f64, time: usize, ticks: usize) -> Result<Recorder> {
    let mut r = Recorder::with_material(word.len(), k)?;
    r.expose(word, angle)?;
    r.advance(time * ticks, 1. / ticks as f64)?;
    Ok(r)
}

fn emit(name: &str, r: &Recorder, side: Side, angle: f64) -> Result<Reception> {
    let mut trial = Recorder::resume(World::thaw(&r.world().freeze())?)?;
    let b = r.world().balance();
    let max = r
        .world()
        .cells()
        .iter()
        .map(|c| c.disorder)
        .fold(0., f64::max);
    let sum = r.world().cells().iter().map(|c| c.disorder).sum::<f64>();
    let result = trial.read(side, angle)?;
    let after = trial.world().balance();
    let a = trial
        .world()
        .cells()
        .iter()
        .zip(r.world().cells())
        .map(|(u, v)| (u.disorder - v.disorder).abs())
        .sum::<f64>();
    println!("{name},{side:?},{angle},{},{:.10e},{max:.8e},{sum:.8e},{:.8e},{:.8e},{:.8e},{:.8e},{a:.8e}",
        result.symbols(),result.separation(),b.light,b.motion,b.heat,after.light);
    Ok(result)
}

pub fn controls() -> Result {
    let k = Recorder::material();
    let written = prepare(TEXT, k, WRITE, 240, 12)?;
    let alternate = prepare(OTHER, k, WRITE, 240, 12)?;
    let fresh = Cell::rotating(1., k.internal.binding)?;
    println!("case,from,probe,heard,separation,max_phase,phase_sum,light,motion,heat,after_light,phase_l1_change");
    emit("original", &written, Side::Left, READ)?;
    emit("reverse", &written, Side::Right, READ)?;
    emit("no_probe", &written, Side::Left, 0.)?;
    emit("alternate", &alternate, Side::Left, READ)?;
    for op in [
        "phase_only",
        "no_phase",
        "swap_phase",
        "pilots_swapped",
        "pilots_gone",
        "centre_only",
        "near_only",
        "far_only",
        "no_rest",
        "no_light",
        "no_rotors",
        "no_optical_read",
    ] {
        let mut law = k;
        if op == "no_optical_read" {
            law.internal.coupling = 0.;
        }
        let w = World::new(written.world().shape(), 1., law, |p| {
            let [x, _, _] = p;
            let mut c = *written.world().at(p).unwrap();
            let d = (x % PERIOD).abs_diff(PERIOD / 2);
            let phase = c.disorder;
            match op {
                "phase_only" => {
                    c = Cell {
                        disorder: phase,
                        ..fresh
                    }
                }
                "no_phase" => c.disorder = 0.,
                "swap_phase" => c.disorder = alternate.world().at(p).unwrap().disorder,
                "pilots_swapped" if x / PERIOD == 1 || x / PERIOD == 2 => {
                    let other = if x / PERIOD == 1 {
                        x + PERIOD
                    } else {
                        x - PERIOD
                    };
                    c.disorder = written.world().cells()[other].disorder;
                }
                "pilots_gone" if x / PERIOD < 3 => c.disorder = 0.,
                "centre_only" => {
                    c = Cell {
                        disorder: if d == 0 { phase } else { 0. },
                        ..fresh
                    }
                }
                "near_only" => {
                    c = Cell {
                        disorder: if d <= 2 { phase } else { 0. },
                        ..fresh
                    }
                }
                "far_only" => {
                    c = Cell {
                        disorder: if d > 2 { phase } else { 0. },
                        ..fresh
                    }
                }
                "no_rest" => c.rest = [0.; 3],
                "no_light" => {
                    c.site.w = 0.;
                    c.site.rate = 0.;
                }
                "no_rotors" => {
                    c.site.q = fresh.site.q;
                    c.site.p = fresh.site.p;
                }
                _ => {}
            }
            c
        })?;
        emit(op, &Recorder::resume(w)?, Side::Left, READ)?;
    }
    let mut disabled = k;
    disabled.internal.coupling = 0.;
    emit(
        "no_optical_coupling",
        &prepare(TEXT, disabled, WRITE, 240, 12)?,
        Side::Left,
        READ,
    )?;
    emit(
        "cold_bath",
        &prepare(TEXT, Constitution::default(), WRITE, 240, 12)?,
        Side::Left,
        READ,
    )?;
    for delta in [-0.10, 0.10] {
        let mut r = written.clone();
        r.heat(delta)?;
        r.advance(SETTLE, STEP)?;
        emit(
            if delta < 0. { "cool" } else { "warm" },
            &r,
            Side::Left,
            READ,
        )?;
        r.expose(OTHER, WRITE)?;
        r.advance(SETTLE, STEP)?;
        emit(
            if delta < 0. {
                "rewrite_cooled"
            } else {
                "rewrite_warmed"
            },
            &r,
            Side::Left,
            READ,
        )?;
    }
    for (name, power) in [("weak", READ), ("strong", WRITE), ("overdrive", 1.2)] {
        let mut r = written.clone();
        emit(name, &r, Side::Left, power)?;
        r.read(Side::Left, power)?;
        emit(&format!("{name}_immediate"), &r, Side::Right, READ)?;
        r.advance(SETTLE, STEP)?;
        emit(&format!("{name}_late"), &r, Side::Right, READ)?;
    }
    Ok(())
}

/// All stations are coupled through the same periodic material.
pub fn series() -> Result {
    let k = Recorder::material();
    println!("word,bath,write,age,ticks,from,heard,gap,wrong,unresolved");
    let test = |word: &str, t: f64, angle: f64, age: usize, ticks: usize| -> Result {
        let r = prepare(word, Constitution { ambient: t, ..k }, angle, age, ticks)?;
        for side in [Side::Left, Side::Right] {
            let mut copy = r.clone();
            let answer = copy.read_with_step(side, READ, 1. / ticks as f64)?;
            let s = answer.symbols();
            let wrong = s
                .bytes()
                .zip(word.bytes())
                .filter(|(x, y)| x != y && *x != b'?')
                .count();
            println!(
                "{word},{t:.4},{angle:.3},{age},{ticks},{side:?},{s},{:.10e},{wrong},{}",
                answer.separation(),
                s.matches('?').count()
            );
        }
        Ok(())
    };
    for i in 0..16 {
        test(&format!("{i:04b}"), 1.08, WRITE, 240, 12)?;
    }
    for t in [1., 1.056, 1.06, 1.07, 1.076, 1.084, 1.09, 1.1, 1.104, 1.12] {
        test(TEXT, t, WRITE, 240, 12)?;
    }
    for angle in [0.25, 0.42, 0.54, 0.58, 0.62, 0.66, 0.72, 0.88] {
        test(TEXT, 1.08, angle, 240, 12)?;
    }
    for age in [0, 4, 8, 16, 24, 48, 80, 120, 180, 240, 480, 960] {
        test(TEXT, 1.08, WRITE, age, 12)?;
    }
    for ticks in [8, 16, 24, 48] {
        test(TEXT, 1.08, WRITE, 240, ticks)?;
    }
    Ok(())
}

pub fn traces() -> Result {
    let r = prepare(TEXT, Recorder::material(), WRITE, 240, 12)?;
    println!("case,station,turn,tilt");
    for case in ["full", "phase_only", "no_phase", "no_probe"] {
        let mut w = r.clone().into_world();
        if case == "phase_only" {
            let fresh = Cell::rotating(1., w.law().internal.binding)?;
            w.intervene(|_, c| {
                *c = Cell {
                    disorder: c.disorder,
                    ..fresh
                };
                Ok(())
            })?;
        } else if case == "no_phase" {
            w.intervene(|_, c| {
                c.disorder = 0.;
                Ok(())
            })?;
        }
        let mut trial = Recorder::resume(w)?;
        let outcome = trial.read(Side::Left, if case == "no_probe" { 0. } else { READ })?;
        for (i, trace) in outcome.pilots.iter().chain(&outcome.records).enumerate() {
            for (j, z) in trace.ok_or("dial lost")?.0.into_iter().enumerate() {
                println!("{case},{i},{:.3},{z:.12e}", (j + 1) as f64 / 8.);
            }
        }
    }
    Ok(())
}

/// Test assumptions in the material rather than editing completed images.
/// No refitting of the probes or interpretation thresholds.
pub fn assumptions() -> Result {
    println!("case,bath,age,heard,passive,gap,passive_gap,light,motion,max_rest,max_phase,phase_sum,heat,bath_heat");
    for label in [
        "standard",
        "no_barrier",
        "no_mobility",
        "no_pressure",
        "no_creep",
        "no_cooling",
        "no_viscosity",
        "no_friction",
        "no_bonds",
        "no_optics",
        "no_contrast",
        "no_binding",
        "isolated",
    ] {
        for ambient in [1.07, 1.08] {
            let mut k = Recorder::material();
            match label {
                "no_barrier" => k.structure.barrier = 0.,
                "no_mobility" => k.structure.mobility = 0.,
                "no_pressure" => k.strain = 0.,
                "no_creep" => k.creep = 0.,
                "no_cooling" => k.cooling = 0.,
                "no_viscosity" => k.viscosity = 0.,
                "no_friction" => k.friction = 0.,
                "no_bonds" => k.internal.bond_speed = 0.,
                "no_optics" => k.internal.coupling = 0.,
                "no_contrast" => k.structure.contrast = 0.,
                "no_binding" => k.internal.binding = 0.,
                "isolated" => k = Constitution::isolated(k.internal),
                _ => {}
            }
            k.ambient = ambient;
            let r = prepare(TEXT, k, WRITE, 240, 12)?;
            let b = r.world().balance();
            let (mut scan, mut silent) = (r.clone(), r.clone());
            let response = scan.read(Side::Left, READ)?;
            let control = silent.read(Side::Left, 0.)?;
            let rest = r
                .world()
                .cells()
                .iter()
                .map(|c| c.rest[0].abs())
                .fold(0., f64::max);
            let peak = r
                .world()
                .cells()
                .iter()
                .map(|c| c.disorder)
                .fold(0., f64::max);
            let total = r.world().cells().iter().map(|c| c.disorder).sum::<f64>();
            println!("{label},{ambient},240,{},{},{:.9e},{:.9e},{:.9e},{:.9e},{rest:.9e},{peak:.9e},{total:.9e},{:.9e},{:.9e}",response.symbols(),control.symbols(),
                response.separation(),control.separation(),b.light,b.motion,b.heat,b.bath);
        }
    }
    Ok(())
}
