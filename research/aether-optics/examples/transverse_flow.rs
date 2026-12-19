//! Two exact modes of one square, without optical viscosity or absorption.
//! Weak probes keep the geometry fixed. Both modes see the very same τ.
use aether_optics::{Dissipation, ElasticSheet, LightDrag, LightProbes, Material};

const LAMBDA: [f64; 2] = [6., 3.];
const NODES: [[usize; 2]; 2] = [[0, 0], [1, 0]];

#[derive(Default)]
struct ResultRow {
    min_rate: f64,
    first_zero: Option<f64>,
    displacement: f64,
    rate: f64,
    max_error: f64,
}

// v'' + 2 a v' + λ v = 0. Initially v=1 and stress is zero.
fn exact(lambda: f64, a: f64, t: f64) -> f64 {
    let d = lambda - a * a;
    if d > 0. {
        let w = d.sqrt();
        (-a * t).exp() * ((w * t).cos() + a * (w * t).sin() / w)
    } else if d < 0. {
        let b = (-d).sqrt();
        ((a + b) * ((-a + b) * t).exp() - (a - b) * ((-a - b) * t).exp()) / (2. * b)
    } else {
        (-a * t).exp() * (1. + a * t)
    }
}

fn run(tau: Option<f64>, n: usize) -> Result<[ResultRow; 2], &'static str> {
    let dt = 32. / n as f64;
    let mut s = ElasticSheet::<1>::uniform(2, 2, Material::REFERENCE, dt)?
        .with_dissipation(Dissipation::default())?;
    if let Some(t) = tau {
        s = s.with_transverse_flow(t)?;
    }
    let mut p = LightProbes::launch_profiles(&s, [LightDrag::FULL; 2], 0.5, |[x, y]| {
        let (x, y) = (x as f64, y as f64);
        [1. - x - y, x - y]
    })?;
    let scale = [
        p.node_rate(&s, 0, 0).unwrap()[0],
        p.node_rate(&s, 1, 0).unwrap()[1],
    ];
    let mut rows: [ResultRow; 2] = Default::default();
    let a = tau.map_or(0., |t| 0.5 / t);
    for i in 0..=n {
        if i != 0 {
            p.advance(&mut s)?;
        }
        let t = dt * i as f64;
        for (m, r) in rows.iter_mut().enumerate() {
            let point = NODES[m].map(|x| x as f64);
            let q = p.at(&s, point).ok_or("node outside sheet")?;
            r.displacement = q.displacement[m] / scale[m];
            r.rate = q.rate[m] / scale[m];
            if r.rate < -1e-9 && r.first_zero.is_none() {
                r.first_zero = Some(t);
            }
            r.min_rate = r.min_rate.min(r.rate);
            r.max_error = r.max_error.max((r.rate - exact(LAMBDA[m], a, t)).abs());
        }
    }
    Ok(rows)
}

fn main() -> Result<(), &'static str> {
    println!("tau,lambda,dt,first_negative,rate,displacement,predicted_final_displacement,max_rate_error");
    for tau in [None, Some(0.1), Some(0.25), Some(1.)] {
        let label = tau.map_or_else(|| "elastic".to_string(), |x| x.to_string());
        for n in [800, 1600, 3200, 6400] {
            for (k, row) in LAMBDA.into_iter().zip(run(tau, n)?) {
                let first = row.first_zero.map_or_else(String::new, |x| x.to_string());
                let limit = tau.map_or_else(String::new, |u| (1. / (u * k)).to_string());
                println!(
                    "{label},{k},{},{first},{:e},{:e},{limit},{:e}",
                    32. / n as f64,
                    row.rate,
                    row.displacement,
                    row.max_error
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_sheet_supports_a_ringing_and_an_overdamped_transverse_mode() -> Result<(), &'static str>
    {
        let mut prev = f64::INFINITY;
        for n in [800, 1600, 3200, 6400] {
            let [a, b] = run(Some(0.25), n)?;
            let err = a.max_error.max(b.max_error);
            assert!(err < 0.3 * prev);
            prev = err;
            assert!(a.first_zero.is_some() && a.min_rate < -0.005);
            assert!(b.first_zero.is_none());
            for (lambda, row) in LAMBDA.into_iter().zip([a, b]) {
                assert!((row.displacement - 4. / lambda).abs() < 0.004);
                assert!(row.rate.abs() < 1e-10);
            }
        }
        assert!(prev < 0.0001);
        Ok(())
    }
}
