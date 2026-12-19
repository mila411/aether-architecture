//! Does a pressure impulse leave a recoverable difference? The two
//! preparations differ only by a gradient in canonical momentum.
//! Evolve under the constraint before making either matching choice.
use super::{drift, Check, Schedule, Trial, World, COUNT, PER_TURN};
use aether_sea::continuum::{Constraint, Release};

fn gap(a: &World, b: &World) -> Check<f64> {
    Ok(a.velocity()?
        .into_iter()
        .zip(b.velocity()?)
        .map(|(v, w)| (v[0] - w[0]).hypot(v[1] - w[1]))
        .fold(0., f64::max))
}

fn discharge(w: &mut World, keep: Option<Release>) -> Check<f64> {
    Ok(match keep {
        None => 0.,
        Some(k) => w.release(k)?,
    })
}

pub(super) fn experiment() -> Check {
    println!("constraint,keep,ticks,drive_work,wait,raw_equal_before,velocity_gap_before,work_reference,work_driven,velocity_gap_after,final_velocity_gap,residual_reference,residual_driven,final_fields_equal,final_optical_equal,raw_dials_equal,compared,different,remote_different,maximum_bins");
    for (constraint, ticks) in [
        (Constraint::Free, 16),
        (Constraint::Potential, 16),
        (Constraint::Both, 16),
        (Constraint::Solenoidal, 16),
        (Constraint::Solenoidal, 32),
    ] {
        let mut t = Trial {
            offset: 6.,
            ticks,
            ..Trial::default()
        };
        t.model.constraint = constraint;
        let mut a = t.world()?;
        let mut b = a.clone();
        let h = a.mesh().h();
        let f = |x: f64, y: f64| {
            0.125
                * (1. - ((x + 3.).powi(2) + (y + 8.).powi(2)) / 4.)
                    .max(0.)
                    .powi(3)
        };
        let drive =
            b.impulse(|[x, y]| [(f(x + h, y) - f(x, y)) / h, (f(x, y + h) - f(x, y)) / h])?;
        let dt = 1. / ticks as f64;
        a.advance(ticks, dt)?;
        b.advance(ticks, dt)?;
        let before = gap(&a, &b)?;
        let equal = a.freeze() == b.freeze();
        for (label, keep) in [
            ("unchanged", None),
            ("velocity", Some(Release::Velocity)),
            ("canonical", Some(Release::Canonical)),
        ] {
            if keep.is_some() && matches!(constraint, Constraint::Free | Constraint::Potential) {
                continue;
            }
            let run = |mut w: World| -> Check<_> {
                let start = w.budget()?.energy;
                let work = discharge(&mut w, keep)?;
                let init = w.clone();
                let (d, book) = drift(&mut w, 16 * ticks, dt, Schedule::Even, None)?;
                let residual = book.residual(start, w.budget()?.energy) - work;
                Ok((init, w, d, work, residual))
            };
            let (init, x, l, p, rx) = run(a.clone())?;
            let (other, y, r, q, ry) = run(b.clone())?;
            let raw = l.a == r.a && l.b == r.b;
            let u = l.expose(1e-9, PER_TURN, COUNT)?;
            let v = r.expose(1e-9, PER_TURN, COUNT)?;
            let d = u.compare(&v)?;
            let remote = u.b.iter().zip(&v.b).filter(|(a, b)| a != b).count();
            println!("{constraint:?},{label},{ticks},{drive:.10e},1,{equal},{before:.10e},{p:.10e},{q:.10e},{:.10e},{:.10e},{rx:.10e},{ry:.10e},{},{},{raw},{},{},{remote},{}",
                gap(&init,&other)?,gap(&x,&y)?,x.freeze()==y.freeze(),x.sea().freeze()==y.sea().freeze(),
                d.compared,d.differing,d.maximum);
        }
    }
    Ok(())
}
