//! Can a single crest tell which wing of the earlier crest was brighter?
//! No illumination or delayed response. The laboratory locates increasing
//! brightness crossings separately, then discards times and crest labels.
use super::*;
use aether_sea::prepare::draw;

const FIRST: f64 = 2.7;
const LEVELS: [f64; 2] = [3.2, 3.6];
// Calibrated once with a symmetric ripple, to 13 decimal places.
// The experiment independently checks these values. The separate reader
// does not run a laboratory or receive details about the preparation.
const REFERENCE: [f64; 2] = [0.144_290_862_750_2, 0.167_534_043_619_2];

#[derive(Clone, Copy)]
struct Event {
    time: f64,
    light: Light,
}

// These are columns of a snapshot. Never match across a missing or
// unresolved interval, or from a single peak into two peaks.
fn frame(run: &Run) -> Result<[Option<Light>; 3]> {
    let arcs = run.arcs()?;
    let see = |a: &Island| run.field.light(a, APERTURE).map(Some);
    match arcs.as_slice() {
        [a] if a.crest().is_some() => Ok([see(a)?, None, None]),
        [a, b] if a.crest().is_some() && b.crest().is_some() => Ok([None, see(a)?, see(b)?]),
        _ => Ok([None; 3]),
    }
}

// A laboratory interpolation, not part of the field. Refine inside
// a resolved bracket using the same unforced dynamics. Each trial
// sample starts from the lower endpoint of the original bracket.
fn crossing(start: &Run, side: usize, level: f64, span: f64) -> Result<Event> {
    let dt = 1. / start.setup.rate as f64;
    let mut lo = 0.;
    let mut hi = span;
    let at = |delta: f64| -> Result<Light> {
        let mut run = Run {
            field: start.field.clone(),
            setup: start.setup,
            step: start.step,
        };
        let count = (delta / dt).floor() as usize;
        for _ in 0..count {
            run.field.step(dt, Drive::default())?;
        }
        let last = delta - count as f64 * dt;
        if last > 0. {
            run.field.step(last, Drive::default())?;
        }
        frame(&run)?[side].ok_or("brightness crossing lost its peak")
    };
    for _ in 0..20 {
        let mid = (lo + hi) * 0.5;
        if at(mid)?.crest < level {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let delta = (lo + hi) * 0.5;
    let light = at(delta)?;
    if (light.crest - level).abs() > 1e-7 {
        return Err("brightness crossing not resolved");
    }
    // The instrument triggers at its fixed level. Sub-step error in the
    // crest must not leak the laboratory time through the optical channel.
    Ok(Event {
        time: start.time() + delta,
        light: Light {
            crest: level,
            ..light
        },
    })
}

fn collect(mut run: Run) -> Result<[Event; 5]> {
    let mut events = [None; 5];
    let mut earlier = frame(&run)?;
    let cadence = if run.setup.rate == 400 { 40 } else { 20 };
    for k in 1..=10 * cadence {
        let start = Run {
            field: run.field.clone(),
            setup: run.setup,
            step: run.step,
        };
        run.to(k as f64 / cadence as f64)?;
        let later = frame(&run)?;
        for (i, level) in [FIRST, LEVELS[0], LEVELS[0], LEVELS[1], LEVELS[1]]
            .into_iter()
            .enumerate()
        {
            let side = if i == 0 { 0 } else { 1 + (i - 1) % 2 };
            if let (None, Some(a), Some(b)) = (events[i], earlier[side], later[side]) {
                if a.crest < level && level <= b.crest {
                    events[i] = Some(crossing(&start, side, level, run.time() - start.time())?);
                }
            }
        }
        if events.iter().all(Option::is_some) {
            return Ok(events.map(Option::unwrap));
        }
        earlier = later;
    }
    Err("unresolved brightness event in unforced trial")
}

#[derive(Clone, Copy)]
enum World {
    Free,
    Mirror,
    Even,
    Varied,
    VariedEven,
    Fine,
}
use World::*;

impl World {
    fn name(self) -> &'static str {
        match self {
            Free => "free",
            Mirror => "mirror",
            Even => "even",
            Varied => "varied",
            VariedEven => "varied_even",
            Fine => "fine",
        }
    }
    fn prepare(self, seed: u64) -> Result<Run> {
        let mut cfg = bare::setup(Quiet);
        let mut rng = seed ^ 0x739d;
        cfg.law.spin = 4. * draw(&mut rng);
        if matches!(self, Fine) {
            cfg.order = 64;
            cfg.rate = 400;
            cfg.samples = 512;
        }
        if matches!(self, Varied | VariedEven) {
            cfg.law.diffusion *= 1. + 0.02 * draw(&mut rng);
        }
        let mut z = bare::mist_spectrum(seed, cfg.order);
        if matches!(self, Mirror) {
            for v in &mut z {
                v[1] = -v[1];
            }
            cfg.law.spin = -cfg.law.spin;
        }
        if matches!(self, Even | VariedEven) {
            let axis = z[1][1].atan2(z[1][0]);
            for (i, v) in z.iter_mut().enumerate() {
                let (s, c) = (i as f64 * axis).sin_cos();
                let a = c * v[0] + s * v[1];
                *v = [a * c, a * s];
            }
        }
        let field = Motion::from_moments(cfg.law, &z, None)?;
        Ok(Run {
            setup: cfg,
            field,
            step: 0,
        })
    }
}

// One symmetric calibration, held fixed across all preparations,
// including changes in the constitutive law.
fn reference() -> Result<[f64; 2]> {
    let [_, a, b, c, d] = collect(bare::setup(Quiet).start()?)?;
    let magnitude = |x: Event, y: Event| -> Result<f64> {
        Ok((x.light.contrast()?.abs() + y.light.contrast()?.abs()) * 0.5)
    };
    Ok([magnitude(a, b)?, magnitude(c, d)?])
}

// The reader has only the optical triple and the fixed instrument
// response. No presumed parent, order in the pair, time, or trial.
fn reading(x: Light) -> Result<f64> {
    let c = x.contrast()?;
    if x.crest == FIRST {
        return Ok(c);
    }
    let i = LEVELS
        .iter()
        .position(|&v| v == x.crest)
        .ok_or("unknown brightness trigger")?;
    Ok(if c == 0. {
        0.
    } else {
        REFERENCE[i].copysign(c) - c
    })
}

pub(super) fn emit(seed: &str, band: &str) -> Check {
    let i = match band {
        "parent" => 0,
        "a" => 1,
        "b" => 2,
        "a-late" => 3,
        "b-late" => 4,
        _ => return Err("expected parent, a, b, a-late or b-late".into()),
    };
    let events = collect(Free.prepare(seed.parse()?)?)?;
    optics::emit(events[i].light);
    Ok(())
}

pub(super) fn recall() -> Check {
    let [x]: [Light; 1] = optics::exposures()?
        .try_into()
        .map_err(|_| "expected a single exposure")?;
    let s = reading(x)?;
    let side = match optics::direction(s, RESOLUTION) {
        1 => "late",
        -1 => "early",
        _ => "unresolved",
    };
    println!("signal,brighter_wing\n{s},{side}");
    Ok(())
}

pub(super) fn run() -> Result {
    for (measured, stored) in reference()?.into_iter().zip(REFERENCE) {
        if (measured - stored).abs() > 1e-9 {
            return Err("check the symmetric brightness reference");
        }
    }
    println!("world,seed,order,dt,diffusion,spin,level,reference,t_parent,early_parent,late_parent,c_parent,t_a,early_a,late_a,c_a,t_b,early_b,late_b,c_b,signal_a,signal_b,joint,target,read_a,read_b,read_joint");
    let read = |s| optics::direction(s, RESOLUTION);
    for seed in 101..=132 {
        for world in [Free, Mirror, Even, Varied, VariedEven, Fine] {
            let run = world.prepare(seed)?;
            let cfg = run.setup;
            let [p, a, b, c, d] = collect(run)?;
            let record = |e: Event| -> Result<String> {
                let l = e.light;
                Ok(format!(
                    "{:.10},{:.13},{:.13},{:.13}",
                    e.time,
                    l.early,
                    l.late,
                    l.contrast()?
                ))
            };
            let target = read(p.light.contrast()?);
            for (i, [x, y]) in [[a, b], [c, d]].into_iter().enumerate() {
                let u = reading(x.light)?;
                let v = reading(y.light)?;
                let w = optics::joint(x.light.contrast()?, y.light.contrast()?)
                    .ok_or("wings not opposed")?;
                println!("{},{seed},{},{},{},{},{},{:.13},{},{},{},{u:.13},{v:.13},{w:.13},{target},{},{},{}",
                    world.name(),cfg.order,1./cfg.rate as f64,cfg.law.diffusion,cfg.law.spin,LEVELS[i],REFERENCE[i],
                    record(p)?,record(x)?,record(y)?,read(u),read(v),read(w));
            }
        }
    }
    Ok(())
}
