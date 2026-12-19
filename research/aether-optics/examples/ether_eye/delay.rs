//! Let the first light travel away under the unmodified equations.
//! Measure the remaining optical energy just before each independent
//! probe. A separate planar copy tests the role of residual axial modes.
use super::{
    plane_peak, record, Cross, Instrument, Keep, Output, Past, Preparation, Result, Ruler, Trial,
};
use aether_optics::matter::{Site, Volume};

const RADIUS: f64 = 7.;
const LAB: &str = concat!(
    "side,width,ticks,delay,radius,old_work,local_light,fraction,axial_peak,pre_optical,",
    "keep,strength,imbalance,column_change,intervention,asymmetry,launch,work,peak_rate,",
    "peak_tilt,excursion,fixed_m,unfinished"
);

// Same mixed-strain energy as Volume::balance, assigning half a face
// to each endpoint. The ball contains both old and new source supports.
fn inside(v: &Volume) -> Result<(f64, f64)> {
    let n = v.side();
    let h = v.spacing();
    let m = (RADIUS / h).floor() as usize;
    if n.is_multiple_of(2) || m >= n / 2 {
        return Err("ball reaches the boundary");
    }
    let centre = n / 2;
    let law = v.law();
    let u = |s: Site| {
        let [x, y, z] = s.q;
        s.w - law.coupling * z * (x * x + y * y)
    };
    let k = 0.5 * (law.light_speed / h).powi(2);
    let mut energy = 0.;
    let mut peak = 0_f64;
    let axis = centre - m..=centre + m;
    for z in axis.clone() {
        for y in axis.clone() {
            for x in axis.clone() {
                let r2 = [x, y, z].map(|j| (h * j.abs_diff(centre) as f64).powi(2));
                if r2.iter().sum::<f64>() > RADIUS.powi(2) {
                    continue;
                }
                let i = (z * n + y) * n + x;
                let site = v.sites()[i];
                peak = peak.max(site.q[2].abs());
                let mut density = site.rate.powi(2);
                let here = u(site);
                for d in [1, n, n * n] {
                    for j in [i - d, i + d] {
                        density += k * (u(v.sites()[j]) - here).powi(2);
                    }
                }
                energy += density;
            }
        }
    }
    Ok((0.5 * h.powi(3) * energy, peak))
}

pub fn run(prep: Preparation, output: Output, sparse: bool) -> Result {
    output.write(&record::header(), LAB);
    let mesh = prep.setup.mesh;
    let mut field = prep.v;
    let mut eye = Instrument::attach(&field, Ruler::form(&field)?)?;
    let delays: &[usize] = if sparse {
        &[8, 20]
    } else {
        &[4, 8, 12, 16, 20]
    };
    let last = *delays.last().unwrap();
    Past {
        amplitude: 1.,
        offset: 0.,
        delay: last,
    }
    .shine(&mut field)?;
    let work = inside(&field)?.0;
    for step in 0..=last * mesh.ticks {
        if step > 0 {
            eye.ruler.step(&mut field, mesh.dt())?;
            eye.observe(&field, step as f64 * mesh.dt())?;
        }
        if plane_peak(&field, false) != 0. || eye.peak != 0. {
            return Err("old light reached the observer");
        }
        let delay = step / mesh.ticks;
        if !step.is_multiple_of(mesh.ticks) || !delays.contains(&delay) {
            continue;
        }
        let (local, axial) = inside(&field)?;
        let tag = format!(
            "{},{},{},{delay},{RADIUS},{work:.14e},{local:.14e},{:.14e},{axial:.14e},{}",
            mesh.n,
            mesh.width,
            mesh.ticks,
            local / work,
            eye.peak
        );
        // Both probes evolve their own copy. No light, interventions or
        // observations from these copies feed the continuing dark prefix.
        let trial = Trial {
            tag: &tag,
            field: &field,
            eye,
            mesh,
            delay,
            output,
        };
        for keep in [Keep::Live, Keep::Planar] {
            trial.expose(keep, Cross::BALANCED)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_optics::matter::Law;

    #[test]
    fn the_ball_counts_both_halves_of_an_inside_spring_and_half_a_cut_spring() {
        let sample = |x0| {
            Volume::from_fn(19, 1., Law::default(), |[x, y, z]| {
                if [x, y, z] == [x0, 0., 0.] {
                    Site {
                        w: 1.,
                        ..Site::default()
                    }
                } else {
                    Site::default()
                }
            })
            .unwrap()
        };
        let v = sample(0.);
        assert_eq!(inside(&v).unwrap().0, v.balance().light);
        let edge = sample(7.);
        // One face inside, five with their other endpoint outside the ball.
        assert_eq!(inside(&edge).unwrap().0, 1.75);
        let mut v = sample(20.);
        Past {
            amplitude: 1.,
            offset: 0.,
            delay: 8,
        }
        .shine(&mut v)
        .unwrap();
        assert!((inside(&v).unwrap().0 - v.balance().light).abs() < 1e-12);
    }
}
