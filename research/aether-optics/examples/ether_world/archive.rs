//! Compare directly against observations made with the first lattice.
//! The archive supplies targets, never a forcing term or a trajectory.
use super::Result;
use aether_optics::ether::{Cell, Constitution, World};

const GROWTH: &str = include_str!("../../../../docs/exchange/growth.csv");
const BIRTH: &str = include_str!("../../../../docs/exchange/birth.csv");
const WIDTH: f64 = 48.;

fn prepare(n: usize, k: Constitution, axial: bool) -> Result<World> {
    let c = Cell::rotating(0.55, k.internal.binding)?;
    let h = WIDTH / n as f64;
    let radius = 2.5 * k.internal.bond_speed;
    World::new([n, n, 1], h, k, |[i, j, _]| {
        let mut cell = c;
        let x = (i as f64 - (n / 2) as f64) * h;
        let y = (j as f64 - (n / 2) as f64) * h;
        let bump = |a: f64, b: f64| (-((x - a).powi(2) + (y - b).powi(2)) / radius.powi(2)).exp();
        let far = if axial {
            0.
        } else {
            0.01 * bump(-10.5, 0.) + 0.01 * bump(10.5, 0.)
        };
        cell.site.p[1] *= 1. + (far + 0.01 * bump(0., -4.5) + 0.0103 * bump(0., 4.5));
        if axial {
            cell.site.p[2] = 0.008;
        }
        cell
    })
}

fn spin(w: &World, y: f64) -> f64 {
    let centre = w.shape()[0] / 2;
    let u = centre as f64 + y / w.spacing();
    let r = u as usize;
    let f = u - r as f64;
    let density = |j| w.at([centre, j, 0]).unwrap().site.spin();
    (1. - f) * density(r) + f * density(r + 1)
}

pub fn sheet(axial: bool) -> Result {
    let (data, case, offset) = if axial {
        (BIRTH, "free", 8)
    } else {
        (GROWTH, "rotating", 7)
    };
    let k = Constitution::isolated(Constitution::default().internal);
    let mut w = prepare(193, k, axial)?;
    let mut prev = 0;
    println!("case,t,old_spin_a,spin_a,old_spin_b,spin_b,old_light,light,max_abs_error");
    let mut seen = 0;
    for row in data.lines().skip(1) {
        let columns: Vec<_> = row.split(',').collect();
        if columns[0] != case {
            continue;
        }
        assert_eq!(&columns[1..3], &["193", "12"]);
        let t: usize = columns[3].parse().unwrap();
        w.advance((t - prev) * 12, 1. / 12.)?;
        prev = t;
        let old = |i: usize| columns[i].parse::<f64>().unwrap();
        let [a, b, l] = [old(offset), old(offset + 1), old(offset + 2)];
        let [x, y, e] = [spin(&w, -4.5), spin(&w, 4.5), w.balance().light];
        let error = (x - a).abs().max((y - b).abs()).max((e - l).abs());
        println!("{case},{t},{a:.12e},{x:.16e},{b:.12e},{y:.16e},{l:.12e},{e:.16e},{error:.4e}");
        if !(error < 1e-10 && (e - l).abs() <= 1e-9 * l.abs()) {
            return Err("archived lattice result changed");
        }
        seen += 1;
    }
    assert_eq!(seen, if axial { 11 } else { 9 });
    Ok(())
}

/// A smaller matched pair. Hold mesh, time step and all initial data fixed.
pub fn free() -> Result {
    let k = Constitution::default();
    println!(
        "case,ticks,t,spin_a,spin_b,light,heat,bath,mechanical,max_disorder,energy_error,entropy"
    );
    let iso = Constitution::isolated(k.internal);
    for (label, ticks, law) in [
        ("isolated", 8, iso),
        (
            "mobile",
            8,
            Constitution {
                strain: 1.,
                mass: k.mass,
                ..iso
            },
        ),
        (
            "friction",
            8,
            Constitution {
                friction: k.friction,
                ..iso
            },
        ),
        (
            "viscosity",
            8,
            Constitution {
                viscosity: k.viscosity,
                ..iso
            },
        ),
        ("full", 8, k),
        ("full", 16, k),
    ] {
        let mut w = prepare(97, law, true)?;
        let initial = w.balance();
        for t in (0..=40).step_by(4) {
            if t > 0 {
                w.advance(4 * ticks, 1. / ticks as f64)?;
            }
            let b = w.balance();
            let m = w.cells().iter().map(|c| c.disorder).fold(0., f64::max);
            println!("{label},{ticks},{t},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{m:.10e},{:.10e},{:.10e}",
                spin(&w,-4.5),spin(&w,4.5),b.light,b.heat,b.bath,b.motion,(b.energy()-initial.energy())/initial.energy(),b.entropy);
        }
    }
    Ok(())
}

const SPINODALS: &str = include_str!("../../../../docs/records/phase_spinodals.csv");

/// Uniform material, no incoming light. An external thermostat restores
/// the target before every reaction. Never assign the phase itself.
pub fn cycle() -> Result {
    println!("case,dt,hold,old_up,up,old_down,down,up_m,down_m");
    for row in SPINODALS.lines().skip(1) {
        let values: Vec<_> = row.split(',').collect();
        if values[1] != "0" {
            continue;
        }
        let get = |i: usize| values[i].parse::<f64>().unwrap();
        let (dt, hold) = (get(2), get(3));
        let law = Constitution {
            cooling: 0.,
            ..Constitution::default()
        };
        let mut w = World::new([3, 1, 1], 1., law, |_| Cell::default())?;
        let mut change = [None; 2];
        let mut base = [0.; 2];
        for (leg, i) in (0..=60)
            .map(|i| (0, i))
            .chain((0..60).rev().map(|i| (1, i)))
        {
            let target = 1.02 + 0.002 * i as f64;
            for _ in 0..(hold / dt).round() as usize {
                w.intervene(|_, c| {
                    c.heat = law.capacity * (target - law.ambient);
                    Ok(())
                })?;
                w.step(dt)?;
            }
            let m = w.cells()[0].disorder;
            if i == 30 {
                base[leg] = m;
            }
            if (leg == 0 && m > 0.5) || (leg == 1 && m < 0.5) {
                change[leg].get_or_insert(target);
            }
        }
        let [up, down] = change.map(|t| t.unwrap_or(f64::NAN));
        println!(
            "{},{dt},{hold},{},{up:.3},{},{down:.3},{:.6e},{:.6e}",
            values[0], values[5], values[7], base[0], base[1]
        );
    }
    Ok(())
}
