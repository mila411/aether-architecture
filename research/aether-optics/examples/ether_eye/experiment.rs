//! Laboratory frame. None of the audits, alternate clocks, mesh labels
//! or design parameters are inputs to the observer.
use super::{
    apparatus::{Mesh, Ruler, MID},
    illumination::{planar, Clear, Past, Probe},
    receiver::Receiver,
    record::{self, rms, Film, SAMPLES},
    Result,
};
use aether_optics::matter::{Clock, Law, Site, Volume, VolumeBalance};

#[path = "axes.rs"]
pub mod axes;
#[path = "twins.rs"]
pub mod twins;

pub const GROW: usize = 32;
const LIMIT: usize = 12;
const LAB: &str = concat!(
    "side,width,ticks,seed,g,amplitude,offset,delay,probe,strength,shift,imbalance,clear,fresh,",
    "birth_span,pre_span,pre_z,pre_spin,pre_turns,pre_plane,pre_marks,pre_side,",
    "min_spin,final_span,final_x,final_z,late_turns,late_middle,late_marks,unfinished,",
    "external_a,external_m,external_b,fixed_a,fixed_m,fixed_b,",
    "old_work,old_error,intervention,probe_work,late_error,spin_error"
);

#[derive(Clone, Copy)]
pub struct Setup {
    pub mesh: Mesh,
    pub seed: f64,
    pub coupling: f64,
}

impl Setup {
    pub fn prepare(self) -> Result<Volume> {
        let law = Law {
            coupling: self.coupling,
            ..Law::default()
        };
        let mut v = self.mesh.start(law, self.seed)?;
        for _ in 0..GROW * self.mesh.ticks {
            v.step(self.mesh.dt())?;
        }
        Ok(v)
    }
}

#[derive(Clone, Copy)]
pub enum Output {
    Both,
    Light,
    Lab,
}

impl Output {
    pub fn header(self) {
        self.write(&record::header(), LAB);
    }

    fn write(self, light: &str, lab: &str) {
        match self {
            Self::Both => println!("{light},{lab}"),
            Self::Light => println!("{light}"),
            Self::Lab => println!("{lab}"),
        }
    }
}

fn number(x: f64) -> String {
    format!("{x:.14e}")
}

fn encode(film: Film) -> String {
    film.into_iter()
        .flat_map(|s| (0..SAMPLES).map(move |i| s.map_or(String::new(), |t| number(t[i]))))
        .collect::<Vec<_>>()
        .join(",")
}

fn levels(eyes: [Receiver; 3]) -> String {
    eyes.map(|e| e.trace().map_or(String::new(), |s| number(rms(s))))
        .join(",")
}

fn optical(s: Site) -> f64 {
    [s.w, s.rate, s.q[2], s.p[2]]
        .into_iter()
        .map(f64::abs)
        .fold(0., f64::max)
}

fn plane_peak(v: &Volume, exchange_xy: bool) -> f64 {
    let n = v.side();
    if exchange_xy {
        let j = (n / 2) * n;
        return v
            .sites()
            .chunks_exact(n * n)
            .flat_map(|layer| &layer[j..j + n])
            .map(|s| optical(*s))
            .fold(0., f64::max);
    }
    v.sites()
        .chunks_exact(n)
        .map(|row| optical(row[n / 2]))
        .fold(0., f64::max)
}

fn span(r: Ruler) -> f64 {
    let [a, _, b] = r.0;
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

#[derive(Clone, Copy)]
struct Instrument {
    ruler: Ruler,
    initial: Ruler,
    eyes: [Receiver; 3],
    fixed: [Receiver; 3],
    external: [Receiver; 3],
    audit_clock: Clock,
    turns: f64,
    min_spin: f64,
    peak: f64,
    middle: f64,
}

impl Instrument {
    fn attach(v: &Volume, ruler: Ruler) -> Result<Self> {
        let [x, y, _] = ruler.sample(v)?[MID].site.q;
        let mut instrument = Self {
            ruler,
            initial: ruler,
            eyes: [Receiver::default(); 3],
            fixed: [Receiver::default(); 3],
            external: [Receiver::default(); 3],
            audit_clock: Clock::start([x, y])?,
            turns: 0.,
            min_spin: f64::INFINITY,
            peak: 0.,
            middle: 0.,
        };
        instrument.observe(v, 0.)?;
        Ok(instrument)
    }

    fn observe(&mut self, v: &Volume, age: f64) -> Result {
        let fixed = self.initial.sample(v)?;
        for (i, r) in self.ruler.sample(v)?.into_iter().enumerate() {
            // The only connection to the live optical receiver.
            self.eyes[i].listen(r.site.q)?;

            // Counterfactual readings for the laboratory only.
            self.fixed[i].listen(fixed[i].site.q)?;
            let [x, y, z] = r.site.q;
            let (s, c) = (age * std::f64::consts::TAU / 8.).sin_cos();
            let length = x.hypot(y);
            self.external[i].listen([length * c, length * s, z])?;
            self.min_spin = self.min_spin.min(r.spin);
            self.peak = self.peak.max(optical(r.site));
            if i == MID {
                self.middle = self.middle.max(z.abs() / length.hypot(z));
                if age > 0. {
                    self.turns = self.audit_clock.read([x, y])?;
                }
            }
        }
        Ok(())
    }
}

pub struct Preparation {
    setup: Setup,
    v: Volume,
    start: VolumeBalance,
    span: f64,
}

impl Preparation {
    pub fn new(setup: Setup) -> Result<Self> {
        Self::ready(setup, setup.prepare()?)
    }

    // Repeat only the prepared dark state, not the flashes. Odd tiling
    // keeps the same central site, spacing, rotation and local gradients.
    pub fn tiled(mut setup: Setup) -> Result<Self> {
        let initial = setup.prepare()?;
        let n = initial.side();
        setup.mesh.width *= 3.;
        setup.mesh.n *= 3;
        let m = setup.mesh.n;
        let mut i = 0;
        let v = Volume::from_fn(m, initial.spacing(), initial.law(), |_| {
            let index = ((i / m / m % n) * n + (i / m % n)) * n + i % n;
            i += 1;
            initial.sites()[index]
        })?;
        Self::ready(setup, v)
    }

    fn ready(setup: Setup, v: Volume) -> Result<Self> {
        let start = v.balance();
        let span = span(Ruler::form(&v)?);
        Ok(Self {
            setup,
            v,
            start,
            span,
        })
    }

    /// Share this common prefix only across independent continuations.
    pub fn run(&self, past: Past, probes: &[Probe], output: Output) -> Result {
        let mesh = self.setup.mesh;
        let mut v = self.v.clone();
        let mut inst = Instrument::attach(&v, Ruler::form(&v)?)?;
        past.shine(&mut v)?;
        let old = v.balance().energy();
        let mut plane = 0_f64;
        let mut side = 0_f64;
        for i in 0..=past.delay * mesh.ticks {
            if i > 0 {
                inst.ruler.step(&mut v, mesh.dt())?;
                inst.observe(&v, i as f64 * mesh.dt())?;
            }
            plane = plane.max(plane_peak(&v, false));
            let off = v.read([0.25, 0., 0.]).ok_or("missing witness")?;
            side = side.max(off.site.rate.abs());
        }
        if plane != 0. || inst.peak != 0. {
            return Err("the first light was visible");
        }
        let pre = v.balance();
        let [_, centre, _] = inst.ruler.sample(&v)?;
        let Setup { seed, coupling, .. } = self.setup;
        let Mesh { n, width, ticks } = mesh;
        let Past {
            amplitude,
            offset,
            delay,
        } = past;
        let design = format!("{n},{width},{ticks},{seed},{coupling},{amplitude},{offset},{delay}");
        let prefix = [
            self.span,
            span(inst.ruler),
            inst.ruler.0[MID][2],
            centre.spin,
            inst.turns,
            plane,
            inst.peak,
            side,
        ]
        .map(number)
        .join(",");
        for &probe in probes {
            let mut world = match probe.clear {
                Clear::None => v.clone(),
                Clear::Axial => planar(&v)?,
                Clear::All => {
                    // Same age without the old illumination. Only the carried
                    // label positions can depend on the old illumination now.
                    let mut blank = self.v.clone();
                    for _ in 0..delay * ticks {
                        blank.step(mesh.dt())?;
                    }
                    blank
                }
            };
            let restart = probe.fresh || probe.clear == Clear::All;
            let mut eye = if probe.fresh {
                Instrument::attach(&world, Ruler::form(&world)?)?
            } else if restart {
                Instrument::attach(&world, inst.ruler)?
            } else {
                inst
            };
            let before = world.balance().energy();
            probe.shine(&mut world)?;
            if eye
                .ruler
                .sample(&world)?
                .iter()
                .any(|r| optical(r.site) != 0.)
            {
                return Err("source overlaps a mark");
            }
            let lit = world.balance().energy();
            let start_turns = eye.turns;
            for i in 1..=LIMIT * ticks {
                eye.ruler.step(&mut world, mesh.dt())?;
                let age = if restart { 0. } else { delay as f64 };
                eye.observe(&world, age + i as f64 * mesh.dt())?;
            }
            let end = world.balance();
            let light = encode(eye.eyes.map(Receiver::trace));
            let unfinished = eye.eyes.iter().filter(|e| e.incomplete()).count();
            let stats = [
                eye.min_spin,
                span(eye.ruler),
                eye.ruler.0[MID][0],
                eye.ruler.0[MID][2],
                eye.turns - start_turns,
                eye.middle,
                eye.peak,
            ]
            .map(number)
            .join(",");
            let balance = [
                old - self.start.energy(),
                pre.energy() - old,
                before - pre.energy(),
                lit - before,
                end.energy() - lit,
                end.spin - self.start.spin,
            ]
            .map(number)
            .join(",");
            let lab = format!(
                "{design},{},{},{},{},{},{},{prefix},{stats},{unfinished},{},{},{balance}",
                probe.name(),
                probe.strength,
                probe.offset,
                probe.imbalance,
                probe.clear as u8,
                probe.fresh as u8,
                levels(eye.external),
                levels(eye.fixed)
            );
            output.write(&light, &lab);
        }
        Ok(())
    }
}

/// Follow a dark sample from nearly uniform rotation. No object is
/// inserted when a half-height contour becomes measurable.
pub fn growth(mesh: Mesh) -> Result {
    println!("side,width,ticks,seed,binding,time,mean,centre,maximum,span,energy,spin");
    for (seed, binding) in [(0., 0.5), (0.01, 0.), (0.01, 0.5)] {
        let mut v = mesh.start(
            Law {
                binding,
                ..Law::default()
            },
            seed,
        )?;
        let Mesh { n, width, ticks } = mesh;
        for i in 0..=(GROW + 20) * ticks {
            if i > 0 {
                v.step(mesh.dt())?;
            }
            if i % (ticks * 4) != 0 {
                continue;
            }
            let t = i / ticks;
            let total = v.balance();
            let centre = v.sites()[v.sites().len() / 2].spin();
            let peak = v.sites().iter().map(|s| s.spin()).fold(0., f64::max);
            let length = Ruler::form(&v).map_or(String::new(), |r| number(span(r)));
            let stats = [total.spin / width.powi(3), centre, peak]
                .map(number)
                .join(",");
            println!(
                "{n},{width},{ticks},{seed},{binding},{t},{stats},{length},{:.14e},{:.14e}",
                total.energy(),
                total.spin
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apparatus::Point;

    #[test]
    fn dark_rotation_does_not_supply_a_ruler_until_spin_concentrates() {
        let mesh = Mesh {
            n: 15,
            width: 24.,
            ticks: 5,
        };
        for seed in [0., 0.01] {
            let mut world = mesh.start(Law::default(), seed).unwrap();
            assert!(Ruler::form(&world).is_err());
            for _ in 0..(GROW * mesh.ticks) {
                world.step(mesh.dt()).unwrap();
            }
            assert_eq!(Ruler::form(&world).is_ok(), seed != 0.);
        }
    }

    // Small symmetric fixture to test the two reflections independently
    // of long-time amplification during preparation.
    fn marked_world() -> (Volume, Ruler) {
        let v = Volume::from_fn(13, 1., Law::default(), |[x, y, z]: Point| {
            let s = (-(x * x + y * y + z * z) / 16.).exp();
            Site {
                q: [1., 0., 0.],
                p: [0., 0.3 + 0.6 * s, 0.],
                ..Site::default()
            }
        })
        .unwrap();
        let r = Ruler::form(&v).unwrap();
        (v, r)
    }

    #[test]
    fn both_cancellations_follow_the_material_and_not_just_the_origin() {
        let (mut v, r) = marked_world();
        let mut live = Instrument::attach(&v, r).unwrap();
        Past {
            amplitude: 1.,
            offset: 0.,
            delay: 4,
        }
        .shine(&mut v)
        .unwrap();
        let mut outside = 0_f64;
        for i in 1..=24 {
            live.ruler.step(&mut v, 1. / 6.).unwrap();
            live.observe(&v, i as f64 / 6.).unwrap();
            outside = outside.max(v.read([1., 0., 0.]).unwrap().site.rate.abs());
        }
        assert_eq!(live.peak, 0.);
        assert!(outside > 0.01);
        assert!((span(r) - span(live.ruler)).abs() > 1e-3);
        Probe::TWO.shine(&mut v).unwrap();
        for i in 25..=72 {
            live.ruler.step(&mut v, 1. / 6.).unwrap();
            live.observe(&v, i as f64 / 6.).unwrap();
        }
        assert!(live.peak > 1e-5);
        assert_eq!(live.middle, 0.);
        assert!(live.eyes[MID].trace().is_none());
    }

    #[test]
    fn clearing_axial_motion_preserves_every_spin_and_flux() {
        let (mut v, _) = marked_world();
        Probe::ONE.shine(&mut v).unwrap();
        for _ in 0..12 {
            v.step(0.15).unwrap();
        }
        let other = planar(&v).unwrap();
        assert!(v.balance().light > 0.);
        assert_eq!(other.balance().light, 0.);
        assert!(other.spin_fluxes().eq(v.spin_fluxes()));
        for (s, t) in other.sites().iter().zip(v.sites()) {
            assert_eq!(s.spin(), t.spin());
            assert_eq!(optical(*s), 0.);
        }
    }
}
