//! Paired counterfactuals on unseen preparations. Each run sees the same
//! schedule for both signs and for no early pulse. No simulated observer
//! is handed a clock, the trial number or a position in the pair.
use super::{
    optics::{direction, joint},
    *,
};
use aether_sea::prepare::draw;

const CAL: usize = 8;
const TOTAL: usize = 40;
const AGES: [usize; 4] = [11, 12, 13, 14];

#[derive(Clone, Copy)]
struct Trial {
    seed: usize,
    glare: bool,
    cfg: Setup,
    age: usize,
    time: f64,
    birth: Option<Light>,
    pair: Option<[Light; 2]>,
}

impl Trial {
    fn target(&self) -> i8 {
        match self.cfg.history {
            Forward => 1,
            Reverse => -1,
            _ => 0,
        }
    }
    fn scene(&self) -> &'static str {
        if self.glare {
            "late"
        } else {
            "clear"
        }
    }
}

fn observe() -> Result<Vec<Trial>> {
    let mut out = Vec::new();
    for seed in 1..=TOTAL {
        let mut rng = seed as u64;
        let mut noise = || draw(&mut rng);
        let base = Setup {
            seed: 0.01 * (1. + 0.2 * noise()),
            phase: TAU * noise(),
            gain: 1. + 0.4 * noise(),
            law: Law {
                diffusion: 0.1 * (1. + 0.02 * noise()),
                spin: 4. * noise(),
                ..Law::delayed()
            },
            ..Setup::default()
        };
        let disturbance = 0.008 * noise();
        let times = AGES.map(|k| k as f64 + 0.5 + (100. * noise()).round() / 200.);
        for glare in [false, true] {
            for history in [Quiet, Forward, Reverse] {
                let cfg = Setup {
                    history,
                    late_twist: if glare { disturbance } else { 0. },
                    ..base
                };
                let mut run = cfg.start()?;
                run.to(PARENT)?;
                let birth = match run.arcs()?.as_slice() {
                    [p] if p.crest().is_some() => Some(run.field.light(p, APERTURE)?),
                    _ => None,
                };
                for (age, time) in AGES.into_iter().zip(times) {
                    run.to(time)?;
                    let pair = match run.arcs()?.as_slice() {
                        [a, b] if a.crest().is_some() && b.crest().is_some() => {
                            Some([run.field.light(a, APERTURE)?, run.field.light(b, APERTURE)?])
                        }
                        _ => None,
                    };
                    out.push(Trial {
                        seed,
                        glare,
                        cfg,
                        age,
                        time,
                        birth,
                        pair,
                    });
                }
            }
        }
    }
    Ok(out)
}

// Stronger single-eye comparison. Nearest template in three light
// channels, with no use of age, side or observed condition. Train on
// clear preparations 1..=8 only, including the unilluminated controls.
fn nearest(light: Light, templates: &[(Light, i8)]) -> i8 {
    let distance = |x: Light| {
        let d = |a: f64, b: f64| ((a * 1e5).round() - (b * 1e5).round()).powi(2);
        d(x.early, light.early) + d(x.crest, light.crest) + d(x.late, light.late)
    };
    let mut best = f64::INFINITY;
    let mut answer = 0;
    for &(x, truth) in templates {
        let r = distance(x);
        if r < best {
            best = r;
            answer = truth;
        } else if r == best && truth != answer {
            answer = 0;
        }
    }
    answer
}

fn raw(data: &[Trial], templates: &[(Light, i8)]) -> Result {
    println!("seed,set,scene,history,truth,amplitude,phase,spin,diffusion,gain,late_twist,age,t,parent,early_a,crest_a,late_a,early_b,crest_b,late_b,contrast_a,contrast_b,joint,template_a,template_b");
    for t in data {
        let cfg = t.cfg;
        let set = if t.seed <= CAL { "cal" } else { "test" };
        let parent = t.birth.map(Light::contrast).transpose()?;
        let prefix = format!(
            "{},{set},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{:.3},{}",
            t.seed,
            t.scene(),
            cfg.history.name(),
            t.target(),
            cfg.seed,
            cfg.phase,
            cfg.law.spin,
            cfg.law.diffusion,
            cfg.gain,
            cfg.late_twist,
            t.age,
            t.time,
            value(parent)
        );
        if let Some([a, b]) = t.pair {
            let (x, y) = (a.contrast()?, b.contrast()?);
            println!(
                "{prefix},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{x:.12},{y:.12},{},{},{}",
                a.early,
                a.crest,
                a.late,
                b.early,
                b.crest,
                b.late,
                joint(x, y).map(|z| format!("{z:.12e}")).unwrap_or_default(),
                nearest(a, templates),
                nearest(b, templates)
            );
        } else {
            println!("{prefix},,,,,,,,,,,");
        }
    }
    Ok(())
}

#[derive(Default)]
struct Score {
    correct: usize,
    wrong: usize,
    unresolved: usize,
    missing: usize,
    quiet: usize,
    false_positive: usize,
    missing_quiet: usize,
}

impl Score {
    fn add(&mut self, guess: Option<i8>, truth: i8) {
        if truth == 0 {
            self.quiet += 1;
            if let Some(y) = guess {
                self.false_positive += usize::from(y != 0);
            } else {
                self.missing_quiet += 1;
            }
        } else {
            match guess {
                None => self.missing += 1,
                Some(0) => self.unresolved += 1,
                Some(y) if y == truth => self.correct += 1,
                Some(_) => self.wrong += 1,
            }
        }
    }

    fn print(self, scene: &str, age: usize, method: &str, floor: f64) {
        let n = self.correct + self.wrong + self.unresolved + self.missing;
        println!(
            "{scene},{age},{method},{floor},{n},{},{},{},{},{},{},{}",
            self.correct,
            self.wrong,
            self.unresolved,
            self.missing,
            self.quiet,
            self.false_positive,
            self.missing_quiet
        );
    }
}

fn score(data: &[Trial], templates: &[(Light, i8)]) -> Result {
    println!("scene,age,method,floor,n,correct,wrong,unresolved,missing,quiet,false_positive,missing_quiet");
    for scene in ["clear", "late"] {
        for age in AGES {
            let group: Vec<_> = data
                .iter()
                .filter(|t| t.age == age && t.seed > CAL && t.scene() == scene)
                .collect();
            for floor in [1e-3, RESOLUTION, 1e-7] {
                let mut parent = Score::default();
                let mut single = Score::default();
                let mut memory = Score::default();
                let mut together = Score::default();
                let mut mismatched = Score::default();
                for t in &group {
                    let truth = t.target();
                    let classify = |z: f64| direction(z, floor);
                    parent.add(
                        t.birth.map(Light::contrast).transpose()?.map(classify),
                        truth,
                    );
                    for i in 0..2 {
                        let light = t.pair.map(|p| p[i]);
                        single.add(light.map(Light::contrast).transpose()?.map(classify), truth);
                        if floor == RESOLUTION {
                            memory.add(light.map(|x| nearest(x, templates)), truth);
                        }
                    }
                    // A similarly aged eye with the SAME pulse order but
                    // an independent preparation, never the matching peer.
                    let next = if t.seed == TOTAL { CAL + 1 } else { t.seed + 1 };
                    let other = group
                        .iter()
                        .find(|u| u.seed == next && u.target() == truth)
                        .ok_or("missing independent trial")?;
                    for (s, partner) in [(&mut together, t.pair), (&mut mismatched, other.pair)] {
                        let guess = match (t.pair, partner) {
                            (Some([a, _]), Some([_, b])) => {
                                Some(joint(a.contrast()?, b.contrast()?).map_or(0, classify))
                            }
                            _ => None,
                        };
                        s.add(guess, truth);
                    }
                }
                parent.print(scene, age, "parent", floor);
                single.print(scene, age, "single", floor);
                together.print(scene, age, "joint", floor);
                mismatched.print(scene, age, "mismatched", floor);
                if floor == RESOLUTION {
                    memory.print(scene, age, "template", floor);
                }
            }
        }
    }
    Ok(())
}

pub(super) fn run(scores: bool) -> Result {
    let data = observe()?;
    let templates: Vec<_> = data
        .iter()
        .filter(|t| t.seed <= CAL && !t.glare)
        .flat_map(|t| t.pair.into_iter().flatten().map(|l| (l, t.target())))
        .collect();
    if scores {
        score(&data, &templates)
    } else {
        raw(&data, &templates)
    }
}
