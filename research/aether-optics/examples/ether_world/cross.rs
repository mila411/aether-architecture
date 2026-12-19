//! Lab view of the second instrument. Neither the old direction nor
//! optical flux is supplied to a gate.
use super::Result;
use aether_optics::ether::{
    recorder::Recorder,
    relay::{self, Axis, PROBE, RETURN, SIDE, WRITER},
    Cell, World,
};

#[derive(Clone, Copy)]
struct Trial {
    name: &'static str,
    axis: Axis,
    n: usize,
    ticks: usize,
    age: usize,
    angle: f64,
    probe: f64,
    reply: f64,
}

const STANDARD: Trial = Trial {
    name: "x",
    axis: Axis::X,
    n: SIDE,
    ticks: 12,
    age: 180,
    angle: WRITER,
    probe: PROBE,
    reply: RETURN,
};

fn prepare(trial: Trial) -> Result<World> {
    let mut law = Recorder::material();
    match trial.name {
        "no_coupling" => law.internal.coupling = 0.,
        "no_contrast" => law.structure.contrast = 0.,
        "fixed" => law.strain = 0.,
        "cold" => law.ambient = 1.,
        _ => {}
    }
    let mut w = relay::prepare(trial.n, law, trial.axis, trial.angle)?;
    w.advance(trial.age * trial.ticks, 1. / trial.ticks as f64)?;
    // Release the original apparatus. The receiver gets only the material.
    World::thaw(&w.freeze())
}

fn integrate(w: &World, m: usize, dt: f64, flux: &mut [[f64; 2]; 8], positive: &mut [[f64; 2]; 8]) {
    for r in 3..=10 {
        for j in m - r..=m + r {
            for (a, inside, outside) in [
                (0, [m + r, j, 0], [m - r - 1, j, 0]),
                (1, [j, m + r, 0], [j, m - r - 1, 0]),
            ] {
                let plus = w.link(inside, a).unwrap().power;
                let minus = -w.link(outside, a).unwrap().power;
                flux[r - 3][a] += dt * (plus + minus);
                positive[r - 3][a] += dt * (plus.max(0.) + minus.max(0.));
            }
        }
    }
}

fn measure(trial: Trial, mut w: World) -> Result {
    let dt = 1. / trial.ticks as f64;
    let m = trial.n / 2;
    let mut flux = [[0.; 2]; 8];
    let mut positive = flux;
    let mut step = 0;
    let response = relay::observe(&mut w, trial.probe, trial.reply, dt, |w, _| {
        step += 1;
        // Same lab duration even when the local clocks run differently.
        if step > 16 * trial.ticks {
            return;
        }
        integrate(w, m, dt, &mut flux, &mut positive);
    })?;
    assert!(step >= 16 * trial.ticks);
    let mask: String = response
        .fired
        .map(|b| if b { '1' } else { '0' })
        .into_iter()
        .collect();
    let [x, u, y, v] = response.tilt;
    for (i, peaks) in response.peaks.into_iter().enumerate() {
        let [xp, xm, yp, ym] = peaks;
        let [fx, fy] = flux[i];
        let [gx, gy] = positive[i];
        println!("{},{:?},{},{},{},{},{},{},{mask},{x:.9e},{u:.9e},{y:.9e},{v:.9e},{},{xp:.9e},{xm:.9e},{yp:.9e},{ym:.9e},{fx:.9e},{fy:.9e},{gx:.9e},{gy:.9e}",
            trial.name,trial.axis,trial.n,trial.ticks,trial.age,trial.angle,trial.probe,trial.reply,i+3);
    }
    Ok(())
}

pub fn check() -> Result {
    println!("case,axis,n,ticks,age,write,probe,reply,fired,x_plus,x_minus,y_plus,y_minus,r,peak_xp,peak_xm,peak_yp,peak_ym,net_x,net_y,out_x,out_y");
    let base = prepare(STANDARD)?;
    let pristine = Cell::rotating(1., base.law().internal.binding)?;
    for t in [
        STANDARD,
        Trial {
            name: "passive",
            reply: 0.,
            ..STANDARD
        },
        Trial {
            name: "no_probe",
            probe: 0.,
            ..STANDARD
        },
        Trial {
            name: "phase_only",
            ..STANDARD
        },
        Trial {
            name: "no_phase",
            ..STANDARD
        },
        Trial {
            name: "near_phase",
            ..STANDARD
        },
        Trial {
            name: "no_afterglow",
            ..STANDARD
        },
        Trial {
            name: "no_rotation_history",
            ..STANDARD
        },
    ] {
        let mut w = base.clone();
        w.intervene(|[x, y, _], c| {
            match t.name {
                "phase_only" => {
                    *c = Cell {
                        disorder: c.disorder,
                        ..pristine
                    }
                }
                "near_phase" => {
                    *c = Cell {
                        disorder: if x.abs_diff(SIDE / 2).max(y.abs_diff(SIDE / 2)) <= 2 {
                            c.disorder
                        } else {
                            0.
                        },
                        ..pristine
                    }
                }
                "no_phase" => c.disorder = 0.,
                "no_afterglow" => {
                    c.site.w = 0.;
                    c.site.rate = 0.;
                }
                "no_rotation_history" => {
                    c.site.q = pristine.site.q;
                    c.site.p = pristine.site.p;
                }
                _ => {}
            }
            Ok(())
        })?;
        measure(t, w)?;
    }
    for t in [
        Trial {
            name: "y",
            axis: Axis::Y,
            ..STANDARD
        },
        Trial {
            name: "blank",
            angle: 0.,
            ..STANDARD
        },
        Trial {
            name: "inverted",
            angle: -WRITER,
            ..STANDARD
        },
        Trial {
            name: "cold",
            ..STANDARD
        },
        Trial {
            name: "fixed",
            ..STANDARD
        },
        Trial {
            name: "no_coupling",
            ..STANDARD
        },
        Trial {
            name: "no_contrast",
            ..STANDARD
        },
        Trial {
            name: "small",
            angle: 0.75,
            ..STANDARD
        },
        Trial {
            name: "early",
            age: 60,
            ..STANDARD
        },
        Trial {
            name: "late",
            age: 360,
            ..STANDARD
        },
        Trial {
            name: "time_half",
            ticks: 24,
            ..STANDARD
        },
        Trial {
            name: "wider",
            n: 33,
            ..STANDARD
        },
    ] {
        measure(t, prepare(t)?)?;
    }
    Ok(())
}

/// A separate record of what happened at the crossing before there
/// was a reader. A single writer is the interference control.
pub fn dark() -> Result {
    let k = Recorder::material();
    println!("case,t,peak_w,peak_rate,peak_z,peak_strain,peak_curl,m_centre,m_x2,m_y2,light,motion,heat,bath,temp,rest,entropy,energy_error");
    let m = SIDE / 2;
    for label in ["opposed", "equal", "one"] {
        let mut w = relay::prepare(SIDE, k, Axis::X, WRITER)?;
        if label != "opposed" {
            let pristine = Cell::rotating(1., k.internal.binding)?;
            w.intervene(|[x, y, _], c| {
                if x == m + 3 && y.abs_diff(m) <= 1 {
                    *c = pristine;
                    if label == "equal" {
                        c.tip(WRITER)?;
                    }
                }
                Ok(())
            })?;
        }
        let initial = w.balance().energy();
        let mut peaks = [0f64; 5];
        let mut rest = 0f64;
        for i in 0..=180 * 12 {
            if i != 0 {
                w.step(1. / 12.)?;
            }
            let c = w.at([m, m, 0]).unwrap();
            for (p, v) in peaks.iter_mut().zip([
                c.site.w,
                c.site.rate,
                c.site.q[2],
                w.link([m, m, 0], 0).unwrap().strain,
            ]) {
                *p = p.max(v.abs());
            }
            for x in 0..SIDE {
                for y in 0..SIDE {
                    let v = |a, b| w.at([a, b, 0]).unwrap().velocity;
                    let curl = 0.5
                        * (v((x + 1) % SIDE, y)[1]
                            - v((x + SIDE - 1) % SIDE, y)[1]
                            - v(x, (y + 1) % SIDE)[0]
                            + v(x, (y + SIDE - 1) % SIDE)[0]);
                    peaks[4] = peaks[4].max(curl.abs());
                    let s = w.at([x, y, 0]).unwrap();
                    rest = rest.max(s.rest[0].abs()).max(s.rest[1].abs());
                }
            }
            if i % 12 != 0 || (i / 12 > 16 && ![20, 32, 60, 90, 120, 180].contains(&(i / 12))) {
                continue;
            }
            let [a, b, z, e, curl] = peaks;
            let energy = w.balance();
            println!("{label},{},{a:.9e},{b:.9e},{z:.9e},{e:.9e},{curl:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{rest:.9e},{:.9e},{:.9e}",
              i/12,c.disorder,w.at([m+2,m,0]).unwrap().disorder,w.at([m,m+2,0]).unwrap().disorder,
              energy.light,energy.motion,energy.heat,energy.bath,c.temperature(k),energy.entropy,(energy.energy()-initial)/initial);
        }
    }
    Ok(())
}

/// Which part of the far response is the ordinary geometry of the pair?
/// First record the two actual torque times. Replay *only* those torques
/// on separately prepared material. No saved waveform drives this test.
pub fn timing() -> Result {
    let w = prepare(STANDARD)?;
    let dt = 1. / STANDARD.ticks as f64;
    let mut original = w.clone();
    let mut when = [0usize; 4];
    let mut tick = 0;
    let mut state_at_end = Vec::new();
    let duration = 16 * STANDARD.ticks;
    relay::observe(&mut original, PROBE, RETURN, dt, |state, actions| {
        tick += 1;
        for (start, active) in when.iter_mut().zip(actions) {
            if active {
                *start = tick;
            }
        }
        if tick == duration {
            state_at_end = state.freeze();
        }
    })?;
    assert!(when[0] > 0 && when[1] > 0 && when[2..] == [0, 0]);
    let fresh = Cell::rotating(1., w.law().internal.binding)?;
    let m = SIDE / 2;
    println!("case,first_tick,second_tick,first_tip,second_tip,r,net_x,net_y,out_x,out_y");
    for name in [
        "same",
        "no_phase",
        "phase_only",
        "empty",
        "one",
        "opposite",
        "rotated_phase",
        "inner_only",
        "outer_only",
    ] {
        let mut test = w.clone();
        test.intervene(|p, c| {
            let [x, y, _] = p;
            let near = x.abs_diff(m).max(y.abs_diff(m)) <= 2;
            match name {
                "same" => {}
                "no_phase" => c.disorder = 0.,
                "phase_only" => {
                    *c = Cell {
                        disorder: c.disorder,
                        ..fresh
                    }
                }
                "rotated_phase" => {
                    *c = Cell {
                        disorder: w.at([y, SIDE - 1 - x, 0]).unwrap().disorder,
                        ..fresh
                    }
                }
                "inner_only" | "outer_only" => {
                    *c = Cell {
                        disorder: if near == (name == "inner_only") {
                            c.disorder
                        } else {
                            0.
                        },
                        ..fresh
                    }
                }
                _ => *c = fresh,
            }
            if x == m && y == m {
                c.tip(PROBE)?;
            }
            Ok(())
        })?;
        let second = match name {
            "one" => 0.,
            "opposite" => -RETURN,
            _ => RETURN,
        };
        let mut flux = [[0.; 2]; 8];
        let mut positive = flux;
        for i in 1..=duration {
            test.step(dt)?;
            if when[..2].contains(&i) {
                test.intervene(|p, c| {
                    if i == when[0] && p == [m + 2, m, 0] {
                        c.tip(RETURN)?;
                    }
                    if i == when[1] && p == [m - 2, m, 0] {
                        c.tip(second)?;
                    }
                    Ok(())
                })?;
            }
            integrate(&test, m, dt, &mut flux, &mut positive);
        }
        if name == "same" && test.freeze() != state_at_end {
            return Err("recorded torques do not reproduce the active relay");
        }
        for (i, [x, y]) in flux.into_iter().enumerate() {
            let [a, b] = positive[i];
            println!(
                "{name},{},{},{RETURN},{second},{},{x:.9e},{y:.9e},{a:.9e},{b:.9e}",
                when[0],
                when[1],
                i + 3
            );
        }
    }
    Ok(())
}
