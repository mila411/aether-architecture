//! Compare averaging an actual conserved current with forming the
//! current of averaged displacements. Neither operation acts on the state.
use super::{
    math::*,
    medium::{prepare, Mesh},
    snapshot::{centred, consensus, moments, neighbours},
    Result,
};
use aether_optics::matter::{Law, Volume};

// Separable box average. Each 1D integral uses trapezoidal weights
// across 2*m cells, including a half weight at each boundary.
fn average(values: &[V], n: usize, m: usize) -> Vec<V> {
    let mut src = values.to_vec();
    if m == 0 {
        return src;
    }
    assert!(2 * m <= n);
    let mut dest = vec![[0.; 3]; src.len()];
    for stride in [1, n, n * n] {
        for line in 0..n * n {
            let start = line % stride + (line / stride) * n * stride;
            let at = |k: usize| src[start + (k % n) * stride];
            let mut sum = [0.; 3];
            for i in n - m..n + m {
                sum = add(sum, at(i));
            }
            for j in 0..n {
                let delta = sub(at(j + m), at(j + n - m));
                dest[start + j * stride] = mul(add(sum, mul(delta, 0.5)), 0.5 / m as f64);
                sum = add(sum, delta);
            }
        }
        std::mem::swap(&mut src, &mut dest);
    }
    src
}

fn from_displacement(v: &Volume, q: &[V]) -> Vec<V> {
    let k = 0.5 * v.law().bond_speed.powi(2) / v.spacing();
    q.iter()
        .enumerate()
        .map(|(i, &[x, y, _])| {
            neighbours(i, v.side()).map(|[a, b]| {
                let [dx, dy, _] = sub(q[b], q[a]);
                k * (y * dx - x * dy)
            })
        })
        .collect()
}

fn record(v: &Volume, case: &str, time: usize) {
    let signature = consensus(v);
    let n = v.side();
    let h = v.spacing();
    let q: Vec<_> = v.sites().iter().map(|s| s.q).collect();
    let j = centred(v);
    for half in [0, 1, 2, 3, 4, 6, 12] {
        let cells = (half as f64 / h).round() as usize;
        let mean = moments(&average(&j, n, cells), n, h);
        let after = moments(&from_displacement(v, &average(&q, n, cells)), n, h);
        println!(
            "{case},{n},{time},{signature},{half},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
            mean.norm2, mean.helicity, mean.unsigned, after.norm2, after.helicity, after.unsigned
        );
    }
}

pub fn experiment(name: Option<&str>) -> Result {
    println!("case,side,time,agreement,loops,link,fox3,half_width,mean_j2,mean_h,mean_abs_h,field_j2,field_h,field_abs_h");
    let cases = ["linked", "reversed", "parallel", "ring", "trefoil"];
    let (sizes, n_cases): (&[usize], usize) = match name {
        None | Some("check") => (&[24], 1),
        Some("initial") => (&[48, 72, 96, 144], 5),
        Some("later") => (&[48, 72], 2),
        _ => return Err("choose check, initial or later"),
    };
    for &side in sizes {
        let mesh = Mesh::new(side);
        for &case in &cases[..n_cases] {
            let r = if case == "trefoil" { 2.5 } else { 3. };
            let mut v = prepare(mesh, Law::default(), case, r)?;
            if name == Some("later") {
                for time in 1..=12 {
                    for _ in 0..mesh.ticks {
                        v.step(mesh.dt())?;
                    }
                    record(&v, case, time);
                }
            } else {
                record(&v, case, 0);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aperture_integrates_the_periodic_cube_without_seam_weights() {
        let n = 6;
        let mut field = vec![[0.; 3]; n * n * n];
        field[0] = [8., 0., 0.];
        let local = average(&field, n, 1);
        assert_eq!(local[0][0], 1.);
        assert_eq!(local[1][0], 0.5);
        assert_eq!(local[n * n * n - 1][0], 0.125);
        assert_eq!(local.iter().map(|p| p[0]).sum::<f64>(), 8.);
        for x in average(&field, n, n / 2) {
            assert!((x[0] - 8. / 216.).abs() < 1e-15);
        }
    }

    #[test]
    fn zero_aperture_reads_the_same_current_in_either_order() {
        let v = prepare(Mesh::new(24), Law::default(), "linked", 3.).unwrap();
        let q = v.sites().iter().map(|s| s.q).collect::<Vec<_>>();
        for (a, b) in centred(&v).into_iter().zip(from_displacement(&v, &q)) {
            assert!(norm(sub(a, b)) < 1e-14);
        }
    }
}
