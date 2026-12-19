//! Separate a harmonic in the incoming envelope from a material response.
//! Construct a second history that should erase its own difference.
use super::*;
use source::Track;

fn spectrum(test: &str, scene: Scene) -> Result {
    let m = scene.material;
    let mut a = Body::new(m, 1. / RATE as f64)?;
    let mut free = Body::new(Material { radiation: 0., ..m }, 1. / RATE as f64)?;
    let mut track = Track::default();
    let guide = scene.guide(RATE)?;
    let mut projection: f64 = 0.;
    let mut before = 0.;
    let mut later = 0.;
    let mut x = 0.;
    let mut y = 0.;
    let mut detectable = None;
    let start = ((scene.prefix + scene.gap) * RATE as f64).round() as usize;
    for j in 0..HORIZON * RATE {
        let pkt = guide.get(j).copied().unwrap_or_default();
        let f = a.step(pkt);
        track.observe(j + 1, f, a.energy())?;
        if track.emitted >= 1e-6 {
            detectable.get_or_insert(j + 1);
        }
        projection = projection.max(free.step(pkt).projected);
        if j < start {
            before += f.radiated;
        } else {
            let (s, c) = (TAU * m.turns[1] * (j as f64 + 0.5) / RATE as f64).sin_cos();
            x += c * pkt.energy();
            y += s * pkt.energy();
            later += pkt.energy();
        }
    }
    println!(
        "{test},{},{},{},{},{},{},{},{:.16e},{:.16e},{:.16e},{},{},{:.16e},{:.16e},{:.16e},{:.5e}",
        scene.kind,
        scene.power,
        scene.cycles,
        scene.phase,
        m.turns[1],
        m.yield_energy,
        m.rounding,
        later,
        x.hypot(y) / later,
        projection,
        mark(track.first),
        mark(detectable),
        before,
        track.emitted,
        track.emitted - later,
        track.err
    );
    Ok(())
}

pub(super) fn spectra() -> Result {
    println!("test,case,power,freq,phase,f2,yield,width,later,component,free_max,first,detectable,before,emitted,excess,error");
    for power in [1, 4] {
        for cycles in [0., 1., 2., 2.5, 3., 3.5, 4., 4.5, 5., 5.5, 6.] {
            for phase in [0., 0.5] {
                for y in [0.52, 0.54, 0.56] {
                    let mut x = Scene {
                        power,
                        cycles,
                        phase,
                        ..Scene::train()
                    };
                    x.material.yield_energy = y;
                    spectrum("profile", x)?;
                }
            }
        }
    }
    for mut x in [Scene::train(), Scene::dark(), named("opposite")?] {
        for width in [0., 0.0001, 0.001, 0.01, 0.1, 1.] {
            x.material.rounding = width;
            spectrum("round", x)?;
        }
    }
    Ok(())
}

fn prior(scene: Scene) -> Result<(f64, f64)> {
    let mut a = Body::new(scene.material, 1. / RATE as f64)?;
    let guide = scene.guide(RATE)?;
    let start = ((scene.prefix + scene.gap) * RATE as f64).round() as usize;
    for &p in &guide[..start] {
        if a.step(p).radiated != 0. {
            return Err("earlier state has already escaped");
        }
    }
    let m = a.modes()[0];
    Ok((m.displacement, m.velocity))
}

pub(super) fn twins() -> Result {
    println!("case,test,bias,arrival,second,loss,q,p,source,wake,finish,emitted,status,{RECORD}");
    let background = world::quiet(Law::default())?;
    for base in [Scene::train(), Scene::dark()] {
        for test in ["matched", "same_age", "loss", "one_cell"] {
            for bias in [-1., 1.] {
                let offset = if bias < 0. || test == "same_age" {
                    0.
                } else if test == "one_cell" {
                    16. / RATE as f64
                } else {
                    1. / 16.
                };
                let mut scene = Scene {
                    prefix: base.prefix - offset,
                    gap: base.gap + offset,
                    bias: [bias, 0.],
                    ..base
                };
                if test == "loss" {
                    scene.material.loss = 0.01;
                }
                let (q, p) = prior(scene)?;
                let r = world::launch(background.clone(), scene, Clock::default(), |_, _, _| {})?;
                let e = r.bench.eye();
                println!(
                    "{},{test},{bias},{},{},{},{q:.16e},{p:.16e},{},{},{},{:.16e},{},{}",
                    scene.kind,
                    (scene.prefix * RATE as f64).round() as usize + 1,
                    ((base.prefix + base.gap) * RATE as f64).round() as usize + 1,
                    scene.material.loss,
                    mark(r.track.first),
                    mark(r.wake),
                    mark(r.finish),
                    r.track.emitted,
                    e.status().name(),
                    tape(e.tape())
                );
            }
        }
    }
    Ok(())
}
