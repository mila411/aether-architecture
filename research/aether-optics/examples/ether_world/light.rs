//! Check the medium first without the apparatus. The incident pulse is
//! laboratory initial data for this control only.
use super::Result;
use aether_optics::{
    ether::{
        recorder::{Recorder, Side, READ, SETTLE, STEP, WRITE},
        Cell, Constitution, World,
    },
    scatter, Material,
};

fn distribution(w: &World) -> (f64, f64, f64) {
    let mut energy = [0.; 2];
    let mut moment = 0.;
    for (i, c) in w.cells().iter().enumerate() {
        let at = [i, 0, 0];
        let link = w.link(at, 0).unwrap();
        let e = 0.5 * w.spacing() * (c.site.rate.powi(2) + link.strain * link.tension);
        energy[usize::from(i >= w.cells().len() / 2)] += e;
        moment += e * w.position(at).unwrap()[0];
    }
    (energy[0], energy[1], moment / (energy[0] + energy[1]))
}

pub fn interface() -> Result {
    println!("case,h,modulus,speed,reflect,transmit,continuum,old_scatter,light_error,lab_speed");
    let full = Recorder::material();
    for (case, g, v) in [
        ("plain", 1., 0.),
        ("drift_right", 1., 0.2),
        ("drift_left", 1., -0.2),
        ("soft", 4. / 9., 0.),
        ("memory", 1. - full.structure.contrast, 0.),
    ] {
        let mut k = Constitution::isolated(full.internal);
        k.structure.contrast = 1. - g;
        let old = Material::new(1., g)?;
        let a = Material::REFERENCE;
        let prior = scatter(&[a, a, old, old], 360, 0.)?.reflectance;
        let expected = ((1. - g.sqrt()) / (1. + g.sqrt())).powi(2);
        for scale in [1, 2, 4] {
            let h = 1. / scale as f64;
            let n = 256 * scale;
            let mut w = World::new([n, 1, 1], h, k, |[i, _, _]| {
                let mut c = Cell::default();
                let x = (i as f64 + 0.5) * h - 128. + 48.;
                let width = 7.;
                c.site.w = (-0.5 * (x / width).powi(2)).exp();
                c.site.rate = x / width.powi(2) * c.site.w;
                c.velocity[0] = v;
                if i >= n / 2 {
                    c.disorder = 1.;
                }
                c
            })?;
            let (a, b, x0) = distribution(&w);
            let start = a + b;
            w.advance(96 * 4 * scale, h / 4.)?;
            let (l, r, x1) = distribution(&w);
            let velocity = if g == 1. {
                format!("{:.9e}", (x1 - x0) / 96.)
            } else {
                String::new()
            };
            println!(
                "{case},{h},{g:.9e},{v},{:.9e},{:.9e},{expected:.9e},{prior:.9e},{:.9e},{velocity}",
                l / start,
                r / start,
                (w.balance().light - start) / start
            );
        }
    }
    Ok(())
}

/// The same torque in three uniformly translating rings. Local clocks
/// and probes come along. Compare traces *before* interpreting labels.
pub fn drift() -> Result {
    println!("speed,displacement,observed,largest_tilt_change,separation,net_momentum_change");
    let mut r = Recorder::new(5)?;
    r.expose("101.0", WRITE)?;
    let run = |v| -> Result<_> {
        let mut w = r.clone().into_world();
        w.intervene(|_, c| {
            c.velocity[0] += v;
            Ok(())
        })?;
        let p = w.balance().momentum[0];
        w.advance(SETTLE, STEP)?;
        let dx = w.position([0, 0, 0]).unwrap()[0];
        let dp = w.balance().momentum[0] - p;
        Ok((Recorder::resume(w)?.read(Side::Left, READ)?, dx, dp))
    };
    let (reference, x, dp) = run(0.)?;
    println!(
        "0,{x:.10e},{},0,{:.10e},{dp:.10e}",
        reference.symbols(),
        reference.separation()
    );
    for v in [-0.2, 0.2] {
        let (result, dx, dp) = run(v)?;
        let mut d = 0f64;
        for (a, b) in result
            .pilots
            .iter()
            .chain(&result.records)
            .zip(reference.pilots.iter().chain(&reference.records))
        {
            for (u, w) in a
                .ok_or("lost moving clock")?
                .0
                .into_iter()
                .zip(b.ok_or("lost reference")?.0)
            {
                d = d.max((u - w).abs());
            }
        }
        println!(
            "{v},{dx:.10e},{},{d:.10e},{:.10e},{dp:.10e}",
            result.symbols(),
            result.separation()
        );
    }
    Ok(())
}
