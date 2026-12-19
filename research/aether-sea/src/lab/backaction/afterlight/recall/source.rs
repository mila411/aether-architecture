//! A point-wise cut, with the laboratory excluded from the law.
//! Used for the dense frequency and phase sweeps before running the sea.
use super::*;

#[derive(Default)]
pub(super) struct Track {
    pub incident: f64,
    rejected: f64,
    pub dissipated: f64,
    pub emitted: f64,
    pub first: Option<usize>,
    last: Option<usize>,
    peak: Option<usize>,
    bursts: usize,
    peak_power: f64,
    pub projected: f64,
    pub err: f64,
}

impl Track {
    pub fn observe(&mut self, k: usize, step: Flow, energy: f64) -> Result {
        self.incident += step.incident;
        self.rejected += step.rejected;
        self.dissipated += step.dissipated;
        self.emitted += step.radiated;
        self.projected = self.projected.max(step.projected);
        if step.radiated > 0. {
            self.first.get_or_insert(k);
            self.bursts += usize::from(self.last != Some(k - 1));
            self.last = Some(k);
            if step.radiated > self.peak_power {
                self.peak = Some(k);
                self.peak_power = step.radiated;
            }
        }
        let error = (self.incident - self.rejected - self.dissipated - self.emitted - energy).abs();
        if !error.is_finite() || error > 1e-10 {
            return Err("local optical work failed to balance");
        }
        self.err = self.err.max(error);
        Ok(())
    }
    pub fn heat(&self) -> f64 {
        self.rejected + self.dissipated
    }
}

fn experiment(series: &str, name: &str, scene: Scene, rate: usize, trace: bool) -> Result {
    let m = scene.material;
    let mut body = Body::new(m, 1. / rate as f64)?;
    let guide = scene.guide(rate)?;
    let mut track = Track::default();
    let mut during = 0.;
    let mut contact = 0;
    let mut first_contact = 0;
    let mut old = 0.;
    let mut high_second: f64 = 0.;
    let mut next_energy = 0.;
    for k in 1..=HORIZON * rate {
        let pkt = guide.get(k - 1).copied().unwrap_or_default();
        let flow = body.step(pkt);
        track.observe(k, flow, body.energy())?;
        let [a, b] = body.modes();
        if flow.incident > 0. {
            if first_contact == 0 {
                first_contact = k;
            }
            contact = k;
            during = track.emitted;
            old = a.energy();
            next_energy = b.energy();
        }
        high_second = high_second.max(b.energy());
        if trace {
            println!("{name},{k},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                flow.incident,a.displacement,a.velocity,b.displacement,b.velocity,flow.projected,flow.radiated,track.emitted,track.heat(),body.energy());
        }
    }
    if trace {
        return Ok(());
    }
    if (track.incident - scene.first - scene.next).abs() > 1e-10 {
        return Err("unequal incident light");
    }
    let [a, b] = body.modes();
    let [fa, fb] = m.turns;
    let port = match m.port {
        Port::Common => "common",
        Port::Separate => "separate",
    };
    println!("{series},{name},{rate},{fa},{fb},{},{},{},{},{},{},{},{},{},{},{},{port},{first_contact},{contact},{},{},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.5e}",
        scene.prefix,scene.first,scene.next,scene.gap,scene.cycles,scene.phase,scene.bias[0],scene.axis,m.loss,m.yield_energy,m.radiation,
        mark(track.first),mark(track.last),mark(track.peak),track.bursts,track.projected,track.peak_power*rate as f64,old,next_energy,high_second,track.rejected,track.dissipated,a.energy(),b.energy(),track.emitted,during,track.emitted-during,track.emitted-scene.next,track.err);
    Ok(())
}

pub(super) fn course() -> Result {
    println!("case,step,incoming,q1,p1,q2,p2,projection,return,emitted,heat,bound");
    for label in ["cue", "opposite", "dark", "equal", "detuned", "early"] {
        experiment("trace", label, named(label)?, RATE, true)?;
    }
    Ok(())
}

pub(super) fn survey() -> Result {
    println!("series,case,rate,f1,f2,prefix,old,later,gap,freq,phase,bias,axis,loss,yield,radiation,port,arrival,tail,first,last,peak,bursts,projection,peak_power,m1_tail,m2_tail,m2_max,rejected,dissipated,m1,m2,emitted,during,after,excess,error");
    for name in NAMES {
        for rate in [240, 480, 960, 1920] {
            experiment("base", name, named(name)?, rate, false)?;
        }
    }
    let mut cue = Scene::train();
    for f in [3., 4., 5.] {
        cue.material.turns = [f, f];
        for freq in 4..=12 {
            for quarter in 0..4 {
                experiment(
                    "sweep",
                    "cue",
                    Scene {
                        cycles: 0.5 * freq as f64,
                        phase: quarter as f64 / 4.,
                        ..cue
                    },
                    RATE,
                    false,
                )?;
            }
        }
    }
    for k in 0..16 {
        let shifted = Scene {
            gap: 1. + k as f64 / 240.,
            ..Scene::train()
        };
        experiment("shift", "cue", shifted, RATE, false)?;
    }
    for k in 0..=32 {
        let gap = (4. + k as f64) / 32.;
        experiment(
            "gap",
            "dark",
            Scene {
                gap,
                ..Scene::dark()
            },
            480,
            false,
        )?;
    }
    for delta in [
        -0.5, -0.25, -0.125, -0.0625, 0., 0.03125, 0.0625, 0.125, 0.25, 0.5, 1.,
    ] {
        let mut b = Scene::dark();
        b.material.turns[1] += delta - 0.25;
        experiment("split", "dark", b, RATE, false)?;
    }
    for name in [
        "cue", "dark", "alone", "weak", "equal", "detuned", "separate",
    ] {
        let base = named(name)?;
        for y in [
            0., 0.15, 0.4, 0.49, 0.50, 0.51, 0.52, 0.54, 0.56, 0.58, 0.6, 0.65, 0.75, 0.9, 1.,
        ] {
            let mut x = base;
            x.material.yield_energy = y;
            experiment("threshold", name, x, RATE, false)?;
        }
        for loss in [0., 0.001, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.4] {
            let mut x = base;
            x.material.loss = loss;
            experiment("loss", name, x, RATE, false)?;
        }
    }
    let dark = Scene::dark();
    for (name, scene) in [
        ("left", Scene { next: 0., ..dark }),
        ("right", Scene { first: 0., ..dark }),
        ("single_axis", Scene { axis: 0, ..dark }),
        (
            "train_same_axis",
            Scene {
                axis: 0,
                ..Scene::train()
            },
        ),
        (
            "train_separate",
            Scene {
                material: Material {
                    port: Port::Separate,
                    ..Material::default()
                },
                ..Scene::train()
            },
        ),
        (
            "one_right",
            Scene {
                first: 0.,
                next: 1.,
                ..dark
            },
        ),
    ] {
        experiment("control", name, scene, RATE, false)?;
    }
    Ok(())
}
