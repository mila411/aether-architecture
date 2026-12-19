//! The earlier two-stroke preparations determine a ratio. Neither
//! their light level, old motion nor their record is loaded into A.
use super::*;
use crate::lab::fusion::ALL;

pub(super) const GROUPS: [&str; 8] = [
    "base", "shift", "delay", "settled", "clock", "mesh", "erase", "phase",
];

fn ratio(code: &str) -> Result<f64> {
    if !ALL.contains(&code) {
        return Err("expected a two-stroke history");
    }
    let old = written(Prep::new(Law::default()), code)?;
    let (w, _) = super::super::capture(&old, false)?;
    // Invert just the normalized sum and difference. 2 q p is the
    // energy imbalance of the absorbed pair, in the original units.
    let delta: f64 = w
        .modes()
        .iter()
        .map(|m| 2. * m.displacement * m.velocity)
        .sum();
    let value = delta / (w.energy() * w.modes().len() as f64);
    if !(-1. ..=1.).contains(&value) {
        return Err("invalid optical imbalance");
    }
    Ok(value)
}

struct Setup<'a> {
    name: &'a str,
    sea: Medium,
    clock: Clock,
}
impl<'a> Setup<'a> {
    fn new(name: &'a str) -> Result<Self> {
        if !GROUPS.contains(&name) {
            return Err("unknown receiving condition");
        }
        let law = if name == "mesh" {
            hosts::mesh(120, 2)
        } else {
            Law::default()
        };
        let sea = if name == "settled" {
            hosts::settled(&written(Prep::new(law), "00")?)?
        } else {
            world::quiet(law)?
        };
        let mut clock = Clock::default();
        if name == "clock" {
            clock.turns *= 1.01;
        }
        Ok(Self { name, sea, clock })
    }

    fn scene(&self, a: f64, b: Option<f64>) -> Scene {
        let mut x = if b.is_some() {
            Scene::dark()
        } else {
            Scene::train()
        };
        x.bias = [a, b.unwrap_or(0.)];
        match self.name {
            "shift" => x.prefix += 0.75,
            "delay" => x.gap += 1. / 16.,
            "erase" => x.bias = [0.; 2],
            "phase" => x.phase = 0.5,
            _ => (),
        }
        x
    }

    fn run(&self, x: Scene) -> Result<world::Run> {
        world::launch(self.sea.clone(), x, self.clock, |_, _, _| {})
    }
}

pub(super) fn measure(a: &str, b: &str, group: &str) -> Result {
    let apparatus = Setup::new(group)?;
    let first = ratio(a)?;
    let second = if b == "cue" { None } else { Some(ratio(b)?) };
    let run = apparatus.run(apparatus.scene(first, second))?;
    println!("{RECORD}");
    if let Some(t) = run.bench.eye().tape() {
        println!("{}", tape(Some(t)));
    }
    Ok(())
}

pub(super) fn table(requested: Option<&str>) -> Result {
    let inputs = ALL
        .into_iter()
        .map(|code| Ok((code, ratio(code)?)))
        .collect::<Result<Vec<_>>>()?;
    let groups = requested.as_slice();
    let selected = if groups.is_empty() {
        &GROUPS[..]
    } else {
        groups
    };
    println!("group,old,next,x,y,source,wake,finish,status,emitted,stored,{RECORD}");
    for &name in selected {
        let apparatus = Setup::new(name)?;
        for &(code, a) in &inputs {
            let train = std::iter::once(("cue", None));
            let others = inputs
                .iter()
                .map(|&(c, b)| (c, Some(b)))
                .filter(|_| name != "phase");
            for (second, b) in train.chain(others) {
                let scene = apparatus.scene(a, b);
                let r = apparatus.run(scene)?;
                let eye = r.bench.eye();
                println!(
                    "{name},{code},{second},{:.16e},{:.16e},{},{},{},{},{:.16e},{:.16e},{}",
                    scene.bias[0],
                    scene.bias[1],
                    mark(r.track.first),
                    mark(r.wake),
                    mark(r.finish),
                    eye.status().name(),
                    r.track.emitted,
                    eye.stored(),
                    tape(eye.tape())
                );
            }
        }
    }
    Ok(())
}
