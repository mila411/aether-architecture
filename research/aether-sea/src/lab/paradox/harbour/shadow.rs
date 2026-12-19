//! Hold the receiving half fixed. Translate the distant source by an
//! integer number of cells. The integrated source mass is unchanged.
//! Read the same first four fractions of a turn at the receiver.
use super::{law, material, read_pair, Check, Dials, Model, Sea, World, WIDTH};
use aether_sea::{
    continuum::{Constraint, Gravity},
    instruments::{local_samples, Sensor},
    prepare,
};

type Marks = Vec<[i64; 2]>;
const LAWS: [(&str, f64, Constraint); 6] = [
    ("finite", 0., Constraint::Free),
    ("pressure", 0., Constraint::Solenoidal),
    ("potential", 0., Constraint::Potential),
    ("uniform", 0., Constraint::Both),
    ("gravity", 0.008, Constraint::Free),
    ("combined", 0.008, Constraint::Solenoidal),
];
fn model(g: f64, constraint: Constraint) -> Model {
    Model {
        gravity: if g == 0. {
            Gravity::Off
        } else {
            Gravity::Contrast(g)
        },
        constraint,
        ..material()
    }
}

fn initial(n: usize, shift: usize, flash: f64) -> Check<Sea> {
    let h = WIDTH / n as f64;
    let k = law();
    let original = prepare::pair([n; 2], h, k, [0., 16.], [0.25, 0.], 0., true)?;
    Ok(Sea::new([n; 2], h, k, |i, j| {
        let x = if j < n / 2 { (i + n - shift) % n } else { i };
        let mut c = *original.at(x, j).unwrap();
        let x = (i as f64 - n as f64 / 2.) * h;
        let y = (j as f64 - n as f64 / 2.) * h - 8.;
        c.p[3] = flash * (1. - (x * x + y * y) / 4.).max(0.).powi(3);
        c
    })?)
}

struct Record {
    optical: Marks,
    orbit: Marks,
    flow: f64,
    field: f64,
    time: f64,
    mean: f64,
}
fn observe(sea: Sea, model: Model, ticks: usize) -> Check<Record> {
    let mut w = World::new(sea, model, |_| ([0.; 2], [0.; 2]))?;
    let mean = w.source().iter().sum::<f64>() / w.mesh().cells() as f64;
    let mut d = Dials::default();
    for j in 0..=ticks {
        if j != 0 {
            w.step(1. / ticks as f64)?;
        }
        let [a, b] = read_pair(&w).ok_or("lost a dial in early test")?;
        d.a.push(a);
        d.b.push(b);
    }
    // Lab duration only for a distance check, never for alignment.
    let time = aether_sea::chronometer::turns(&d.b)?;
    let finish = time[0] + 4. / 64.;
    let j = time
        .iter()
        .position(|&x| x >= finish)
        .ok_or("incomplete receiver")?;
    let i = w.mesh().cells() * 3 / 4 + w.mesh().side() / 2;
    Ok(Record {
        optical: local_samples(&d.b, Sensor::Optical, 1e-15, 64, 4)?,
        orbit: local_samples(&d.b, Sensor::Orbit, 1e-15, 64, 4)?,
        flow: w.site_velocity()?[i][0],
        field: w.sea().samples()[i].n[3],
        time: j as f64 / ticks as f64,
        mean,
    })
}

fn delta(a: &Marks, b: &Marks) -> f64 {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| x.abs_diff(*y))
        .max()
        .unwrap() as f64
        * 1e-15
}

pub(super) fn experiment() -> Check {
    println!("case,n,ticks,probe,gravity,constraint,source_difference,initial_gap_y,end_before,fast_distance,lab_vx_gap_at_1,lab_light_gap_at_1,local_hand_gap,local_optical_gap");
    for (n, ticks) in [(32, 32), (32, 64), (64, 64)] {
        for flash in [0., 0.002] {
            let a = initial(n, 0, flash)?;
            let b = initial(n, n / 8, flash)?;
            let cut = 0.5 / a.law().depth;
            let mut gap = f64::INFINITY;
            for (i, (x, y)) in a.samples().iter().zip(b.samples()).enumerate() {
                if x == y {
                    continue;
                }
                if i / n >= n / 2 {
                    return Err("receiver changed at launch".into());
                }
                for (k, c) in a.samples().iter().enumerate().skip(n * n / 2) {
                    if c.hollow() > cut {
                        let d = (i / n).abs_diff(k / n);
                        gap = gap.min(d.min(n - d) as f64 * a.spacing());
                    }
                }
            }
            for (tag, g, c) in LAWS {
                let m = model(g, c);
                let x = observe(a.clone(), m, ticks)?;
                let y = observe(b.clone(), m, ticks)?;
                let t = x.time.max(y.time);
                let speed = a.law().shear.unwrap().speed() * m.longitudinal;
                println!("{tag},{n},{ticks},{flash},{g},{c:?},{:.10e},{gap},{t},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
                    (x.mean-y.mean).abs(),speed*t,(x.flow-y.flow).abs(),(x.field-y.field).abs(),
                    delta(&x.orbit,&y.orbit),delta(&x.optical,&y.optical));
            }
        }
    }
    Ok(())
}

const LAUNCH: f64 = 1. / 8.;
const END: usize = 12;

fn sample(w: &World, d: &mut Dials) -> Check {
    let [a, b] = read_pair(w).ok_or("lost a dial before measurement")?;
    d.a.push(a);
    d.b.push(b);
    Ok(())
}
struct Pulse {
    wing: f64,
    work: f64,
    flow: f64,
    optical: Marks,
    hand: Marks,
    steps: usize,
    separation: f64,
}

fn drive(w: &mut World, strength: f64) -> Check<f64> {
    let m = w.mesh();
    Ok(w.impulse(|[x, y]| {
        let u = x + m.h() / 2.;
        let mask = (1. - (u * u + (y + 8.).powi(2)) / 4.).max(0.).powi(2);
        [strength * u * mask, 0.]
    })?)
}

fn leg(mut w: World, mut d: Dials, ticks: usize, strength: f64) -> Check<Pulse> {
    let m = w.mesh();
    let n = m.side();
    let original = w.sea().freeze();
    // Antisymmetric dipole on x faces. There is no impulse at the
    // receiver, no change of orientation, density or total momentum.
    let work = drive(&mut w, strength)?;
    if w.sea().freeze() != original {
        return Err("optical state changed during mechanical drive".into());
    }
    let velocity = w.site_velocity()?;
    let centre = n * n * 3 / 4 + n / 2;
    let flow = velocity[centre][0];
    let wing = velocity[centre + n / 32][0];
    let mut separation = WIDTH;
    for steps in 1..=ticks {
        w.step(1. / ticks as f64)?;
        sample(&w, &mut d)?;
        for (i, c) in w.sea().samples().iter().enumerate().skip(n * n / 2) {
            if c.hollow() > 0.5 / w.sea().law().depth {
                let y = m.point(i)[1];
                separation = separation.min(prepare::wrap(y + 8., WIDTH).abs() - 2.);
            }
        }
        let t = aether_sea::chronometer::turns(&d.b)?;
        if t.last().unwrap() - t[0] >= END as f64 / 64. {
            return Ok(Pulse {
                wing,
                work,
                flow,
                steps,
                separation,
                optical: local_samples(&d.b, Sensor::Optical, 1e-15, 64, END)?,
                hand: local_samples(&d.b, Sensor::Orbit, 1e-15, 64, END)?,
            });
        }
    }
    Err("receiver did not finish".into())
}

pub(super) fn pulse() -> Check {
    println!("case,n,ticks,gravity,constraint,longitudinal_ratio,launch_step,work_positive,work_negative,lab_instant_vx_difference,lab_instant_vx_difference_x1,minimum_gap,elapsed_upper,reference_distance,before_bins,local_hand_gap,local_optical_gap");
    for (n, ticks) in [(32, 32), (32, 64), (64, 64)] {
        let mut cases = LAWS
            .into_iter()
            .map(|(tag, g, c)| (tag, g, c, 1.5))
            .collect::<Vec<_>>();
        cases.push(("stiff", 0., Constraint::Free, 6.));
        if n == 32 && ticks == 64 {
            cases.push(("rapid", 0., Constraint::Free, 12.));
        }
        for (tag, g, c, longitudinal) in cases {
            let m = Model {
                longitudinal,
                ..model(g, c)
            };
            let (w, d, start) = trigger(n, ticks, m)?;
            let t = aether_sea::chronometer::turns(&d.b)?;
            let completed = ((t.last().unwrap() - t[0]) * 64.).floor() as usize;
            if !(1..END).contains(&completed) {
                return Err("receiver outside listening interval".into());
            }
            let a = leg(w.clone(), d.clone(), ticks, 0.08)?;
            let b = leg(w, d, ticks, -0.08)?;
            let before =
                |x: &Marks, y: &Marks| x[..completed].iter().zip(y).filter(|(l, r)| l != r).count();
            let elapsed = a.steps.max(b.steps) as f64 / ticks as f64;
            let limit = law().shear.unwrap().speed() * m.longitudinal;
            println!("{tag},{n},{ticks},{g},{c:?},{longitudinal},{start},{:.10e},{:.10e},{:.10e},{:.10e},{},{elapsed},{:.10e},{},{:.10e},{:.10e}",
                a.work,b.work,(a.flow-b.flow).abs(),(a.wing-b.wing).abs(),a.separation.min(b.separation),limit*elapsed,
                before(&a.hand,&b.hand)+before(&a.optical,&b.optical),
                delta(&a.hand,&b.hand),delta(&a.optical,&b.optical));
        }
    }
    Ok(())
}

fn trigger(n: usize, ticks: usize, m: Model) -> Check<(World, Dials, usize)> {
    let mut w = World::new(initial(n, 0, 0.002)?, m, |_| ([0.; 2], [0.; 2]))?;
    let mut d = Dials::default();
    sample(&w, &mut d)?;
    for j in 1..=2 * ticks {
        w.step(1. / ticks as f64)?;
        sample(&w, &mut d)?;
        let t = aether_sea::chronometer::turns(&d.a)?;
        if t.last().unwrap() - t[0] >= LAUNCH {
            return Ok((w, d, j));
        }
    }
    Err("emitter did not trigger".into())
}

// Signed log display for a large dynamic range, one byte per site.
// Keep the off-axis receiver in full precision in its own column.
pub(in crate::lab::paradox) fn surface() -> Check {
    use std::fmt::Write;
    println!("case,n,ticks,launch,step,wing,velocity");
    let (n, ticks) = (32, 32);
    for (name, g, constraint) in LAWS {
        if !matches!(name, "finite" | "pressure" | "gravity") {
            continue;
        }
        let (mut a, _, start) = trigger(n, ticks, model(g, constraint))?;
        let mut b = a.clone();
        drive(&mut a, 0.08)?;
        drive(&mut b, -0.08)?;
        for step in (0..=192).step_by(4) {
            if step > 0 {
                a.advance(4, 1. / ticks as f64)?;
                b.advance(4, 1. / ticks as f64)?;
            }
            let mut data = String::with_capacity(n * n * 2);
            let mut wing = 0.;
            for (i, (x, y)) in a
                .site_velocity()?
                .iter()
                .zip(b.site_velocity()?)
                .enumerate()
            {
                let v = x[0] - y[0];
                if i == n * n * 3 / 4 + n / 2 + 1 {
                    wing = v;
                }
                let scale = ((v.abs().log10() + 12.) / 11.).clamp(0., 1.);
                let code = (128. + 127. * v.signum() * scale).round() as u8;
                write!(&mut data, "{code:02x}")?;
            }
            println!("{name},{n},{ticks},{start},{step},{wing:.10e},{data}");
        }
    }
    Ok(())
}
