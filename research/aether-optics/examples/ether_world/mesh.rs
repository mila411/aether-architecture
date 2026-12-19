//! Different continuous writer profiles invisible to one another on the
//! reference lattice. Match integrated axial kinetic energy on every mesh.
use super::Result;
use aether_optics::ether::{
    recorder::{self, Recorder},
    Cell, World,
};

pub fn limits() -> Result {
    println!("profile,sign,subdivisions,h,ticks,axial,peak_rate,peak_strain,m_centre,m_two,switched_length,rest,light,energy_error");
    for power in [1, 2, 4] {
        for sign in [-1., 1.] {
            for scale in [1usize, 2, 3, 4] {
                let n = recorder::PERIOD * scale;
                let m = n / 2;
                let h = 1. / scale as f64;
                let ticks = 12 * scale;
                let k = Recorder::material();
                let base = Cell::rotating(1., k.internal.binding)?;
                let aperture = |d: usize| {
                    if d >= scale {
                        0.
                    } else {
                        (1. - (d as f64 * h).powi(2)).powi(power)
                    }
                };
                let norm =
                    (h * (1. + 2. * (1..scale).map(|d| aperture(d).powi(2)).sum::<f64>())).sqrt();
                let mut w = World::new([n, 1, 1], h, k, |[i, _, _]| {
                    let mut c = base;
                    let a = aperture(i.abs_diff(m - 4 * scale))
                        + sign * aperture(i.abs_diff(m + 4 * scale));
                    c.tip((recorder::WRITE.sin() * a / norm).asin()).unwrap();
                    c
                })?;
                let initial = w.balance().energy();
                let axial = 0.5 * h * w.cells().iter().map(|c| c.site.p[2].powi(2)).sum::<f64>();
                let mut peak = 0f64;
                let mut strain = 0f64;
                for _ in 0..240 * ticks {
                    w.step(1. / ticks as f64)?;
                    peak = peak.max(w.cells()[m].site.rate.abs());
                    strain = strain.max(w.link([m, 0, 0], 0).unwrap().strain.abs());
                }
                let switched = h * w.cells().iter().filter(|c| c.disorder > 0.5).count() as f64;
                let rest = w.cells().iter().map(|c| c.rest[0].abs()).fold(0., f64::max);
                let b = w.balance();
                println!("{power},{sign},{scale},{h:.6},{ticks},{axial:.9e},{peak:.9e},{strain:.9e},{:.9e},{:.9e},{switched:.6},{rest:.9e},{:.9e},{:.9e}",
                    w.cells()[m].disorder,w.cells()[m+2*scale].disorder,b.light,(b.energy()-initial)/initial);
            }
        }
    }
    Ok(())
}

use aether_optics::{
    ether::relay::{self, PROBE, SIDE, WRITER},
    matter::Clock,
};

fn aperture(d: usize, h: f64, power: i32) -> f64 {
    (1. - (h * d as f64).powi(2)).max(0.).powi(power)
}

pub(super) fn written_sheet(power: i32, scale: usize) -> Result<(World, f64)> {
    let h = 1. / scale as f64;
    let n = SIDE * scale;
    let m = n / 2;
    let k = Recorder::material();
    let c = Cell::rotating(1., k.internal.binding)?;
    let envelope = |d: usize| aperture(d, h, power);
    let edge = (1..scale).map(|i| envelope(i).powi(2)).sum::<f64>();
    let width = h * (1. + 2. * edge);
    let height = 2. + width;
    let writing_norm = (width * height / 3.).sqrt();
    let w = World::new([n, n, 1], h, k, |[x, y, _]| {
        let mut cell = c;
        let transverse = envelope(y.abs_diff(m).saturating_sub(scale));
        let lateral = envelope(x.abs_diff(m - 3 * scale)) - envelope(x.abs_diff(m + 3 * scale));
        let sine = WRITER.sin() * lateral * transverse / writing_norm;
        if sine != 0. {
            cell.tip(sine.asin()).unwrap();
        }
        cell
    })?;
    Ok((w, width))
}

/// Keep physical distance, period and initial integrated axial kinetic
/// energy fixed. The centre probe has the same normalized aperture. This
/// tests the four *decisions*, before allowing a second emission.
pub fn sheet() -> Result {
    println!("profile,scale,side,h,ticks,axial,rate_peak,phase_centre,phase_x,phase_y,area,xp,xm,yp,ym,would_fire");
    for (power, scale) in [(1, 1usize), (1, 2), (2, 2), (3, 2)] {
        let (mut w, width) = written_sheet(power, scale)?;
        let h = w.spacing();
        let n = w.shape()[0];
        let m = n / 2;
        let ticks = 12 * scale;
        let envelope = |d: usize| aperture(d, h, power);
        let axial = 0.5 * h * h * w.cells().iter().map(|c| c.site.p[2].powi(2)).sum::<f64>();
        let mut peak = 0f64;
        for _ in 0..180 * ticks {
            w.step(1. / ticks as f64)?;
            peak = peak.max(w.at([m, m, 0]).unwrap().site.rate.abs());
        }
        let r = 2 * scale;
        let probes = [[m + r, m, 0], [m - r, m, 0], [m, m + r, 0], [m, m - r, 0]];
        let [p, q, u] = [[m, m, 0], probes[0], probes[2]].map(|pt| w.at(pt).unwrap().disorder);
        let area = w.cells().iter().filter(|c| c.disorder > 0.5).count() as f64 * h * h;
        let mut clocks = probes.map(|at| {
            let [x, y, _] = w.at(at).unwrap().site.q;
            Clock::start([x, y]).unwrap()
        });
        w.intervene(|[x, y, _], c| {
            let a = PROBE.sin() * envelope(x.abs_diff(m)) * envelope(y.abs_diff(m)) / width;
            if a != 0. {
                c.tip(a.asin())?;
            }
            Ok(())
        })?;
        let mut observed = [None; 4];
        for _ in 0..16 * ticks {
            w.step(1. / ticks as f64)?;
            for (i, at) in probes.iter().enumerate() {
                let [x, y, z] = w.at(*at).unwrap().site.q;
                if observed[i].is_none() && clocks[i].read([x, y])? >= 2. / 3. {
                    observed[i] = Some(z / x.hypot(y));
                }
            }
            if observed.iter().all(Option::is_some) {
                break;
            }
        }
        let values = observed.map(|x| x.expect("relay clock stopped"));
        let mask = values
            .map(|z| if z < relay::SENSITIVITY { '1' } else { '0' })
            .into_iter()
            .collect::<String>();
        let [a, b, d, e] = values;
        println!("{power},{scale},{n},{h},{ticks},{axial:.9e},{peak:.9e},{p:.9e},{q:.9e},{u:.9e},{area},{a:.9e},{b:.9e},{d:.9e},{e:.9e},{mask}");
    }
    Ok(())
}
