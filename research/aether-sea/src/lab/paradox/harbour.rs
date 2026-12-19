//! The lab can see a state. The listener gets two local optical and
//! mechanical traces. It gets no scheduling or travel parameters.
mod atlas;
mod body;
pub(super) use body::experiment as body;
mod equivalence;
mod release;
mod shadow;
use super::{law, material, num, Check, Model, World};
use aether_sea::{
    chronometer,
    continuum::{Balance, Mesh, Region, Reservoir},
    instruments::Dials,
    measure::Reading,
    prepare, Axes, Law, Sea,
};
pub(super) use equivalence::identity;
pub(super) use shadow::surface;
use std::fs::File;
use std::io::{self, Read, Write};

const SIDE: usize = 32;
const WIDTH: f64 = 32.;
const DT: f64 = 1. / 16.;
const HEADER: &str = "ear,hand_x,hand_y,tilt,light";
const PER_TURN: usize = 32;
const COUNT: usize = 44;

#[derive(Clone, Copy)]
pub(super) struct Trial {
    pub n: usize,
    pub ticks: usize,
    pub k: Law,
    pub model: Model,
    pub amplitude: f64,
    pub offset: f64,
    pub wind: f64,
    pub ramp: f64,
}

impl Default for Trial {
    fn default() -> Self {
        Self {
            n: SIDE,
            ticks: 16,
            k: law(),
            model: material(),
            amplitude: 0.002,
            offset: 0.,
            wind: 0.25,
            ramp: 0.,
        }
    }
}
impl Trial {
    fn carried(mut self) -> Self {
        self.model.memory = aether_sea::continuum::Memory::Advected;
        self
    }
    pub fn world(self) -> Check<World> {
        self.build(false)
    }
    fn build(self, opposite_spin: bool) -> Check<World> {
        if !(-0.8..=0.8).contains(&self.wind) || !(-8.0..=8.).contains(&self.offset) {
            return Err("expected |wind| <= 0.8 and |offset| <= 8".into());
        }
        self.placed(opposite_spin, [1., 0.], 0.)
    }
    fn placed(self, opposite_spin: bool, axis: [f64; 2], shift: f64) -> Check<World> {
        let h = WIDTH / self.n as f64;
        let [u, v] = axis;
        let separation = [u * self.offset - 16. * v, v * self.offset + 16. * u];
        let profile = prepare::Profile::rest(self.k, 0.69)?;
        let sea = Sea::new([self.n; 2], h, self.k, |i, j| {
            let dx = (i as f64 - self.n as f64 / 2. - shift) * h;
            let dy = (j as f64 - self.n as f64 / 2.) * h;
            let mut a = profile
                .pair_seed([dx, dy], separation, axis.map(|e| e * self.ramp), 0., true)
                .turn();
            let x = dx + separation[0] / 2.;
            let y = dy + separation[1] / 2.;
            if opposite_spin && -v * dx + u * dy >= 0. {
                a.p[0] = -a.p[0];
                a.p[1] = -a.p[1];
            }
            a.p[3] = self.amplitude * (1. - (x * x + y * y) / 4.).max(0.).powi(3);
            a
        })?;
        Ok(World::new(sea, self.model, |_| {
            ([0.; 2], axis.map(|e| e * self.wind))
        })?)
    }
    fn observe(self) -> Check<Run> {
        let mut world = self.world()?;
        let e0 = world.budget()?.energy;
        let (dials, balance) = drift(
            &mut world,
            self.ticks * 16,
            1. / self.ticks as f64,
            Schedule::Even,
            None,
        )?;
        let residual = balance.residual(e0, world.budget()?.energy);
        Ok(Run {
            world,
            dials,
            residual,
        })
    }
}

struct Run {
    world: World,
    dials: Dials,
    residual: f64,
}

// Do not infer identity across an aperture boundary, disappearance or
// merger. Continue the physics even after a failed observation.
fn read_pair(w: &World) -> Option<[Reading; 2]> {
    read_along(w, 1)
}
fn read_along(w: &World, axis: usize) -> Option<[Reading; 2]> {
    let p = w.sea().patches();
    let [a, b] = p.as_slice() else { return None };
    let (a, b) = if a.centre[axis] < b.centre[axis] {
        (a, b)
    } else {
        (b, a)
    };
    let gap = w.mesh().h();
    if a.centre[axis] >= -gap || b.centre[axis] <= gap {
        return None;
    }
    let n = w.mesh().side();
    let cut = 0.5 / w.sea().law().depth;
    for row in [0, n / 2] {
        if (0..n).any(|i| {
            let k = if axis == 1 { row * n + i } else { i * n + row };
            w.sea().samples()[k].hollow() > cut
        }) {
            return None;
        }
    }
    Some([a.reading, b.reading])
}
#[derive(Clone, Copy)]
enum Schedule {
    Even,
    Audit(u64),
    Peers(u64),
}
impl Schedule {
    fn parse(mode: &[&str]) -> Check<Self> {
        match mode {
            [] => Ok(Self::Even),
            ["audit"] => Ok(Self::Audit(211)),
            ["peers"] => Ok(Self::Peers(211)),
            _ => Err("expected optional peers or audit".into()),
        }
    }
}
fn drift(
    w: &mut World,
    steps: usize,
    dt: f64,
    schedule: Schedule,
    bath: Option<&mut Reservoir>,
) -> Check<(Dials, Balance)> {
    drift_along(w, steps, dt, schedule, bath, 1)
}
fn drift_along(
    w: &mut World,
    steps: usize,
    dt: f64,
    schedule: Schedule,
    mut bath: Option<&mut Reservoir>,
    axis: usize,
) -> Check<(Dials, Balance)> {
    let mut book = Balance::default();
    let mut traces = Dials::default();
    let mut visible = true;
    #[cfg(unix)]
    let mut workers = if matches!(schedule, Schedule::Peers(_)) {
        Some(aether_sea::tide::Team::start(2, &std::env::current_exe()?)?)
    } else {
        None
    };
    for i in 0..=steps {
        if i != 0 {
            let b = match schedule {
                Schedule::Even => w.step(dt)?,
                Schedule::Audit(seed) => w.step_reference(dt, seed + i as u64, 2)?,
                Schedule::Peers(seed) => {
                    #[cfg(unix)]
                    {
                        w.step_peers(
                            dt,
                            seed + i as u64,
                            workers.as_mut().ok_or("missing workers")?,
                        )?
                    }
                    #[cfg(not(unix))]
                    {
                        let _ = seed;
                        return Err("peer mode requires Unix sockets".into());
                    }
                }
            };
            if let Some(pool) = bath.as_deref_mut() {
                pool.absorb(b.heat + b.rejected)?;
                if i % (0.25 / dt).round() as usize == 0 {
                    pool.sweep(w, Region::Whole)?;
                }
            }
            book.add(b);
        }
        if visible {
            if let Some([a, b]) = read_along(w, axis) {
                traces.a.push(a);
                traces.b.push(b);
            } else {
                visible = false;
            }
        }
    }
    #[cfg(unix)]
    if let Some(team) = workers {
        team.finish()?;
    }
    Ok((traces, book))
}

fn save(w: &World, path: &str) -> Check {
    let mut file = File::create_new(path)?;
    file.write_all(&w.freeze())?;
    file.sync_all()?;
    Ok(())
}
fn open(path: &str) -> Check<World> {
    let mesh = Mesh::new(SIDE, WIDTH / SIDE as f64)?;
    let mut buf = Vec::new();
    File::open(path)?
        .take((mesh.cells() * (law().sample_bytes() + 32)) as u64 + 1)
        .read_to_end(&mut buf)?;
    Ok(World::thaw(mesh, law(), material(), &buf)?)
}
fn lab(w: &World) -> Check {
    let b = w.budget()?;
    println!("cores,energy,light,compression,shear,gravity,mean_x,mean_y,divergence,curl,min_density,max_density");
    println!("{},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
        w.sea().patches().len(),b.energy,w.sea().budget().wave,b.compression,b.shear,b.gravity,
        b.flow.mean[0],b.flow.mean[1],b.flow.divergence,b.flow.curl,b.min_density,b.max_density);
    Ok(())
}

pub(super) fn print_dials(d: &Dials) -> Check {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{HEADER}")?;
    for (ear, trace) in [("A", &d.a), ("B", &d.b)] {
        for r in trace {
            writeln!(
                out,
                "{ear},{:.17e},{:.17e},{:.17e},{:.17e}",
                r.clock[0], r.clock[1], r.tilt, r.light
            )?;
        }
    }
    out.flush()?;
    Ok(())
}
pub(super) fn parse(reader: impl Read) -> Check<Dials> {
    let mut d = Dials::default();
    let mut text = String::new();
    const MAX: u64 = 2 * 1024 * 1024;
    reader.take(MAX + 1).read_to_string(&mut text)?;
    let mut lines = text.lines();
    if text.len() > MAX as usize || lines.next() != Some(HEADER) {
        return Err("invalid local record".into());
    }
    for line in lines {
        let mut row = line.split(',');
        let trace = match row.next() {
            Some("A") => &mut d.a,
            Some("B") => &mut d.b,
            _ => return Err("unknown dial".into()),
        };
        let mut get = || -> Check<f64> {
            let f = row.next().ok_or("missing mark")?.parse::<f64>()?;
            if !(-1.00000001..=1.00000001).contains(&f) {
                return Err("invalid reading".into());
            }
            Ok(f)
        };
        let r = Reading {
            clock: [get()?, get()?],
            tilt: get()?,
            light: get()?,
        };
        if row.next().is_some() {
            return Err("unexpected external data".into());
        }
        trace.push(r);
    }
    Ok(d)
}

fn resolution(t: &[&str]) -> Check<f64> {
    Ok(t.first().map_or(Ok(1e-8), |x| x.parse())?)
}

pub(super) fn instrument(args: &[&str]) -> Check {
    match args {
        ["launch", out, rest @ ..] if rest.len() <= 2 => {
            let mut s = Trial::default();
            if let Some(f) = rest.first() {
                s.wind = f.parse()?;
            }
            if let Some(f) = rest.get(1) {
                s.offset = f.parse()?;
            }
            let w = s.world()?;
            save(&w, out)?;
            lab(&w)
        }
        ["inspect", path] => lab(&open(path)?),
        ["voyage", name] => equivalence::record(name, "original", Schedule::Even),
        ["voyage", name, trial, rest @ ..] => {
            equivalence::record(name, trial, Schedule::parse(rest)?)
        }
        ["schedule"] => equivalence::schedule(),
        ["atlas"] => atlas::experiment(),
        ["shadow"] => shadow::experiment(),
        ["pulse"] => shadow::pulse(),
        ["release"] => release::experiment(),
        ["drift", path, out, n, rest @ ..] => {
            let n = n.parse()?;
            if !(1..=8192).contains(&n) {
                return Err("expected 1..8192 steps".into());
            }
            let mut w = open(path)?;
            let start = w.budget()?;
            let (d, b) = drift(&mut w, n, DT, Schedule::parse(rest)?, None)?;
            save(&w, out)?;
            eprintln!("steps={n} contact_heat={:.10e} total_heat={:.10e} work={:.10e} residual={:.10e} lost={}",
                b.contact_heat,b.heat,b.work,b.residual(start.energy,w.budget()?.energy),d.a.len()!=n+1);
            print_dials(&d)
        }
        ["listen", tail @ ..] if tail.len() <= 1 => {
            let e = parse(io::stdin().lock())?.expose(resolution(tail)?, PER_TURN, COUNT)?;
            println!("ear,local_turn,tilt_bin,light_bin");
            for (ear, data) in [("A", e.a), ("B", e.b)] {
                for (i, [a, b]) in data.iter().enumerate() {
                    println!("{ear},{},{a},{b}", (i + 1) as f64 / PER_TURN as f64);
                }
            }
            Ok(())
        }
        ["compare", left, right, tail @ ..] if tail.len() <= 1 => {
            let q = resolution(tail)?;
            let a = parse(File::open(left)?)?.expose(q, PER_TURN, COUNT)?;
            let b = parse(File::open(right)?)?.expose(q, PER_TURN, COUNT)?;
            let d = a.compare(&b)?;
            println!("resolution,compared,different,first_local_turn,maximum_bins");
            println!(
                "{q},{},{},{},{}",
                d.compared,
                d.differing,
                num(d.first.map(|i| (i + 1) as f64 / PER_TURN as f64)),
                d.maximum
            );
            Ok(())
        }
        _ => Err("invalid paradox experiment (see sea help)".into()),
    }
}

fn peak(t: &[Reading]) -> f64 {
    t.iter().map(|r| r.tilt.abs()).fold(0., f64::max)
}
fn turns(t: &[Reading]) -> Option<f64> {
    let v = chronometer::turns(t).ok()?;
    Some(v.last()? - v.first()?)
}

fn contrast(name: &str, x: Trial, y: Trial) -> Check {
    let a = x.observe()?;
    let b = y.observe()?;
    let va = a.world.budget()?.flow.mean[0];
    let vb = b.world.budget()?.flow.mean[0];
    let raw = |u: &[Reading], v: &[Reading]| {
        u.iter()
            .zip(v)
            .map(|(r, s)| (r.tilt - s.tilt).abs().max((r.light - s.light).abs()))
            .fold(0., f64::max)
    };
    let init = format!(
        "{name},{},{},{},{},{},{},{},{va:.10e},{vb:.10e},{:.10e},{:.10e},{:.10e},{:.10e},\
        {},{},{:.10e},{:.10e}",
        x.n,
        x.ticks,
        x.offset,
        y.offset,
        x.wind,
        y.wind,
        x.amplitude,
        peak(&a.dials.b),
        peak(&b.dials.b),
        raw(&a.dials.a, &b.dials.a),
        raw(&a.dials.b, &b.dials.b),
        num(turns(&a.dials.b)),
        num(turns(&b.dials.b)),
        a.residual,
        b.residual
    );
    for q in [1e-4, 1e-6, 1e-8, 1e-10, 1e-12, 1e-14] {
        let one = a.dials.expose(q, PER_TURN, COUNT);
        let other = b.dials.expose(q, PER_TURN, COUNT);
        match (one, other) {
            (Ok(l), Ok(r)) => {
                let d = l.compare(&r)?;
                let remote = l.b.iter().zip(&r.b).filter(|(x, y)| x != y).count();
                println!(
                    "{init},{q},true,{},{},{remote},{},{}",
                    d.compared,
                    d.differing,
                    num(d.first.map(|i| (i + 1) as f64 / PER_TURN as f64)),
                    d.maximum
                );
            }
            _ => println!("{init},{q},false,,,,,"),
        }
    }
    Ok(())
}

pub(super) fn witness() -> Check {
    println!("case,n,ticks,x1,x2,wind1,wind2,flash,end_wind1,end_wind2,peak_b1,peak_b2,\
      lab_delta_a,lab_delta_b,turns_b1,turns_b2,error1,error2,quantum,available,compared,different,b_different,first_turn,max_bins");
    let a = Trial::default();
    let opposite = |x: Trial| Trial { wind: -x.wind, ..x };
    let tilted = Trial { offset: 6., ..a };
    let mirror = Trial {
        offset: -6.,
        ..opposite(tilted)
    };
    let local = Trial {
        model: Model {
            longitudinal: 1.,
            drag: 0.012,
            induction: 0.4,
            ..Model::default()
        },
        ..a
    };
    let mut split = tilted;
    split.k.shear.as_mut().unwrap().axes = Axes::Split;
    let dark = Trial {
        amplitude: 0.,
        ..tilted
    };
    contrast("same", a, a)?;
    contrast("dark", dark, opposite(dark))?;
    let forward = Trial {
        model: Model {
            registration: aether_sea::continuum::Registration::Forward,
            ..a.model
        },
        ..a
    };
    contrast("one_sided", forward, opposite(forward))?;
    contrast("cross", a, opposite(a))?;
    contrast("angled", tilted, opposite(tilted))?;
    contrast("mirror", tilted, mirror)?;
    contrast(
        "moving_memory",
        tilted.carried(),
        opposite(tilted).carried(),
    )?;
    contrast("memory_only", tilted, tilted.carried())?;
    contrast("rest", a, Trial { wind: 0., ..a })?;
    contrast("isotropic", local, opposite(local))?;
    let oblique = Trial {
        offset: 6.,
        ..local
    };
    contrast("isotropic_angle", oblique, opposite(oblique))?;
    contrast("split", split, opposite(split))?;
    for (name, p) in [
        (
            "half_step",
            Trial {
                ticks: 32,
                ..tilted
            },
        ),
        (
            "fine",
            Trial {
                ticks: 32,
                n: 64,
                ..tilted
            },
        ),
    ] {
        contrast(name, p, opposite(p))?;
    }
    let mut linear = a;
    linear.k.shear.as_mut().unwrap().thinning = None;
    contrast("linear", linear, opposite(linear))
}

// A finite reservoir returns previously dissipated energy to the
// evolving support. The exchange is another explicit lab intervention.
pub(super) fn recycle() -> Check {
    println!(
        "case,seed,ticks,flash,wind,energy_start,energy_end,exported_heat,reservoir,flow_rms,\
       min_density,max_density,peak_a,peak_b,turns_b,closed_residual,changed_a,changed_b"
    );
    for (ticks, flash) in [(16, 0.), (16, 0.002), (32, 0.002), (64, 0.002)] {
        let t = Trial {
            offset: 6.,
            amplitude: flash,
            ticks,
            ..Trial::default()
        };
        let mut control = None;
        for seed in [0, 37, 73, 211] {
            if ticks > 16 && seed > 37 {
                continue;
            }
            let mut w = t.world()?;
            let label = if seed == 0 { "sink" } else { "return" };
            let mut pool = Reservoir::new(0., seed)?;
            let start = w.budget()?;
            let (d, b) = drift(
                &mut w,
                16 * ticks,
                1. / ticks as f64,
                Schedule::Even,
                (seed != 0).then_some(&mut pool),
            )?;
            let end = w.budget()?;
            let e = d.expose(1e-8, PER_TURN, COUNT)?;
            let benchmark = control.get_or_insert_with(|| e.clone());
            let count = |a: &Vec<[i64; 2]>, b: &Vec<[i64; 2]>| {
                a.iter().zip(b).filter(|(x, y)| x != y).count()
            };
            let heat = if seed == 0 { b.heat + b.rejected } else { 0. };
            let residual = end.energy + pool.energy() + heat - start.energy - b.work;
            println!(
                "{label},{seed},{ticks},{flash},{},{:.10e},{:.10e},{heat:.10e},{:.10e},{:.10e},\
                {:.10e},{:.10e},{:.10e},{:.10e},{},{residual:.10e},{},{}",
                t.wind,
                start.energy,
                end.energy,
                pool.energy(),
                end.flow.rms,
                end.min_density,
                end.max_density,
                peak(&d.a),
                peak(&d.b),
                num(turns(&d.b)),
                count(&e.a, &benchmark.a),
                count(&e.b, &benchmark.b)
            );
        }
    }
    Ok(())
}
