//! Where the optical source term of a freely evolving sheet comes from.
//! This diagnostic reads a full trajectory without feeding anything back.
use super::medium::{distance2, release, Field, Mesh, A, B, FAR};
use super::station::Station;
use super::world::{seeds, LAMPS};
use super::Result;
use aether_optics::matter::Site;

/// w'' = c² Lap(w - g*z*rho²) is linear in w *given* the actual history
/// of z*rho². Track two complementary parts of that source, not two bodies
/// evolved independently. Their sum must reconstruct the actual w.
#[derive(Clone, Copy, Default)]
struct Split {
    value: [f64; 2],
    rate: [f64; 2],
    half: [f64; 2],
}

fn advance(m: Mesh, sites: &[Site], mask: &[f64], parts: &mut [Split]) {
    let half = m.dt() / 2.;
    for ((p, s), &f) in parts.iter_mut().zip(sites).zip(mask) {
        let [x, y, z] = std::array::from_fn(|k| s.q[k] + half * s.p[k]);
        let source = m.law.coupling * z * (x * x + y * y);
        for (k, w) in [f, 1. - f].into_iter().enumerate() {
            p.value[k] += half * p.rate[k];
            p.half[k] = p.value[k] - w * source;
        }
    }
    let n = m.n;
    let factor = m.dt() * (m.law.light_speed / m.h()).powi(2);
    for j in 0..n {
        let up = ((j + 1) % n) * n;
        let down = ((j + n - 1) % n) * n;
        for i in 0..n {
            let index = j * n + i;
            for k in 0..2 {
                let lap = parts[j * n + (i + 1) % n].half[k]
                    + parts[j * n + (i + n - 1) % n].half[k]
                    + (parts[up + i].half[k] + parts[down + i].half[k])
                    - 4. * parts[index].half[k];
                parts[index].rate[k] += factor * lap;
                parts[index].value[k] += half * parts[index].rate[k];
            }
        }
    }
}

fn test(m: Mesh, radius: f64, seed: bool, on: bool) -> Result {
    let mut prep = seeds(FAR);
    if !seed {
        prep[3].1 = 0.;
    }
    let mut v = m.grow(&prep)?;
    let mut mark = [A];
    let mut clock = Station::arm(v.read(A)?.q, LAMPS[0].alarm)?;
    for step in 1..=18 * m.ticks {
        v.carry(&mut mark, m.dt())?;
        if clock.observe(v.read(mark[0])?.q)? {
            if on {
                release(&mut v, &[LAMPS[0].at(mark[0])])?;
            }
            break;
        }
        if step == 18 * m.ticks {
            return Err("missing release");
        }
    }
    let spin = v.read(B)?.spin;
    let n = m.n;
    let mask = match &v {
        Field::Sheet(s) => s
            .samples()
            .map(|(x, y, _)| {
                let t = (radius + 0.5 - distance2([x, y, 0.], B).sqrt()).clamp(0., 1.);
                t * t * (3. - 2. * t)
            })
            .collect::<Vec<_>>(),
        _ => return Err("requires sheet"),
    };
    let mut parts = vec![Split::default(); n * n];
    let mut error = 0_f64;
    let mut toward = 0.;
    let mut away = 0.;
    let mut echo = 0_f64;
    let mut tip = 0_f64;
    let mut incident = None;
    let mut returned = None;
    let eye = ((n - 1) / 2 - (4.5 / m.h()).round() as usize) * n + n / 2;
    for step in 1..=24 * m.ticks {
        advance(m, v.sites(), &mask, &mut parts);
        v.step(m.dt())?;
        for (p, s) in parts.iter().zip(v.sites()) {
            error = error
                .max((p.value[0] + p.value[1] - s.w).abs())
                .max((p.rate[0] + p.rate[1] - s.rate).abs());
        }
        let t = step as f64 * m.dt();
        let z = v.read(B)?.q[2].abs();
        tip = tip.max(z);
        if z > 1e-7 {
            incident.get_or_insert(t);
        }
        let signal = parts[eye].rate[0].abs();
        echo = echo.max(signal);
        if signal > 1e-7 {
            returned.get_or_insert(t);
        }
        let mut flux = 0.;
        for i in (n / 2) * n..(n / 2 + 1) * n {
            flux -= parts[i].rate[0] * (parts[i + n].value[0] - parts[i - n].value[0]);
        }
        let work = 0.5 * m.dt() * m.law.light_speed.powi(2) * flux;
        toward += (-work).max(0.);
        away += work.max(0.);
    }
    let show = |v: Option<f64>| v.map_or(String::new(), |t| format!("{t:.9}"));
    println!(
        "{},{},{},{},{},{},{:.12e},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
        n,
        m.ticks,
        m.law.coupling,
        radius,
        u8::from(seed),
        u8::from(on),
        spin,
        show(incident),
        show(returned),
        tip,
        echo,
        toward,
        away,
        error
    );
    Ok(())
}

pub fn run(small: bool) -> Result {
    println!("n,ticks,g,radius,seed,on,spin_b,first_b,first_return,tip_b,return_rate,toward,away,rebuild_error");
    let m = Mesh::sheet(193, 12);
    if small {
        return test(Mesh::sheet(97, 8), 1.8, true, true);
    }
    for radius in [1.4, 1.8, 2.2] {
        for seed in [true, false] {
            test(m, radius, seed, true)?;
        }
    }
    test(Mesh::sheet(241, 16), 1.8, true, true)?;
    test(m, 1.8, true, false)?;
    let mut free = m;
    free.law.coupling = 0.;
    test(free, 1.8, true, true)
}
