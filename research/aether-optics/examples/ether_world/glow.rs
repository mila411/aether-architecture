//! Is there a remnant that can relight the sheet without another probe?
//! Only the experimenter sees the accounting or the receivers.
use super::Result;
use aether_optics::ether::{
    recorder::Recorder,
    relay::{self, Axis, SIDE, WRITER},
    Amplifier, Cell, World,
};

const M: usize = SIDE / 2;
const AGE: usize = 180;

fn written(axis: Axis, ticks: usize, right: f64) -> Result<World> {
    let mut w = relay::prepare(SIDE, Recorder::material(), axis, WRITER)?;
    if right != -WRITER {
        let fresh = Cell::rotating(1., w.law().internal.binding)?;
        w.intervene(|[x, y, _], c| {
            if x == M + 3 && y.abs_diff(M) <= 1 {
                *c = fresh;
                c.tip(right)?;
            }
            Ok(())
        })?;
    }
    w.advance(AGE * ticks, 1. / ticks as f64)?;
    World::thaw(&w.freeze())
}

fn change(w: &World, name: &str) -> Result<World> {
    let mut k = w.law();
    if name == "uncoupled" {
        k.internal.coupling = 0.;
    }
    let fresh = Cell::rotating(1., k.internal.binding)?;
    World::new(w.shape(), 1., k, |p| {
        let mut c = *w.at(p).unwrap();
        let s = c.site;
        match name {
            "blank" => c = fresh,
            "phase_only" => {
                c = Cell {
                    disorder: c.disorder,
                    ..fresh
                }
            }
            "no_phase" => c.disorder = 0.,
            "no_light" => {
                c.site.w = 0.;
                c.site.rate = 0.;
            }
            "no_axial" => {
                c.site.q[2] = 0.;
                c.site.p[2] = 0.;
            }
            "neither" => {
                c.site.q[2] = 0.;
                c.site.p[2] = 0.;
                c.site.w = 0.;
                c.site.rate = 0.;
            }
            "light_only" => {
                c = fresh;
                c.site.w = s.w;
                c.site.rate = s.rate;
            }
            "axial_only" => {
                c = fresh;
                c.site.q[2] = s.q[2];
                c.site.p[2] = s.p[2];
            }
            "uncoupled" => {}
            _ => unreachable!(),
        }
        c
    })
}

// Four non-interacting laboratory taps. No cell can use these values.
fn sample(w: &World) -> [f64; 2] {
    let m = w.shape()[0] / 2;
    let distance = 5 * w.shape()[0] / SIDE;
    let z = |x, y| w.at([x, y, 0]).unwrap().site.q[2];
    let half_difference = |a: f64, b: f64| ((a - b) / 2.).powi(2);
    [
        half_difference(z(m + distance, m), z(m - distance, m)),
        half_difference(z(m, m + distance), z(m, m - distance)),
    ]
}

fn run(name: &str, mut w: World, ticks: usize, gain: f64) -> Result {
    let drive = Amplifier::new(gain)?;
    let dt = 1. / ticks as f64;
    let h = w.spacing();
    let m = w.shape()[0] / 2;
    let before = w.balance();
    let mut kinetic = 0.;
    let mut x = 0.;
    let mut y = 0.;
    for i in 0..=120 * ticks {
        if i > 0 {
            w.step_with(dt, drive)?;
            kinetic += dt
                * h
                * h
                * w.cells()
                    .iter()
                    .map(|c| 0.5 * c.site.rate.powi(2))
                    .sum::<f64>();
            let [a, b] = sample(&w);
            x += dt * a;
            y += dt * b;
        }
        if i % (12 * ticks) == 0 {
            let time = i / ticks;
            let b = w.balance();
            let soft = h * h * w.cells().iter().filter(|c| c.disorder > 0.5).count() as f64;
            let min_phase = w.cells().iter().map(|c| c.disorder).fold(1., f64::min);
            let centre = w.at([m, m, 0]).unwrap().site.q[2];
            let axial = h
                * h
                * w.cells()
                    .iter()
                    .map(|c| 0.5 * c.site.p[2].powi(2))
                    .sum::<f64>();
            let err = (b.energy() - before.energy()) / before.energy();
            println!("{name},{ticks},{gain},{time},{:.10e},{kinetic:.10e},{axial:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{soft},{x:.10e},{y:.10e},{centre:.10e},{err:.10e},{h},{min_phase:.10e}",
                b.light,b.spin,before.spin-b.spin,b.heat,b.bath,b.motion);
        }
    }
    Ok(())
}

pub fn measure() -> Result {
    println!("case,ticks,gain,t,light,kinetic_integral,axial,spin,spin_lost,heat,bath,motion,soft_area,odd_x,odd_y,central_z,energy_error,h,min_phase");
    let g = Amplifier::STANDARD.gain();
    let x = written(Axis::X, 12, -WRITER)?;
    for (name, gain) in [("coast", 0.), ("balance", 0.72), ("weak", 1.), ("x", g)] {
        run(name, x.clone(), 12, gain)?;
    }
    for name in [
        "blank",
        "phase_only",
        "no_phase",
        "no_light",
        "no_axial",
        "neither",
        "light_only",
        "axial_only",
        "uncoupled",
    ] {
        run(name, change(&x, name)?, 12, g)?;
    }
    run("y", written(Axis::Y, 12, -WRITER)?, 12, g)?;
    run("equal", written(Axis::X, 12, WRITER)?, 12, g)?;
    run("unequal", written(Axis::X, 12, -0.98 * WRITER)?, 12, g)?;
    run("fine", written(Axis::X, 24, -WRITER)?, 24, g)?;
    // A late accidental local tilt. There is no writing light in "accident".
    for (name, angle) in [
        ("accident", 1e-6),
        ("faint", 1e-6),
        ("small", 1e-4),
        ("strong", 1e-2),
    ] {
        let mut w = if name == "accident" {
            change(&x, "blank")?
        } else {
            x.clone()
        };
        w.intervene(|p, c| {
            if p == [M, M + 5, 0] {
                c.tip(angle)
            } else {
                Ok(())
            }
        })?;
        run(name, w, 12, g)?;
    }
    for (power, name) in [(1, "mesh_1"), (2, "mesh_2"), (3, "mesh_3")] {
        let (mut fine, _) = super::mesh::written_sheet(power, 2)?;
        fine.advance(AGE * 24, 1. / 24.)?;
        run(name, World::thaw(&fine.freeze())?, 24, g)?;
    }
    Ok(())
}
