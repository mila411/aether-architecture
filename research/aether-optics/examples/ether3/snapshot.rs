//! Field and geometric observables. They do not enter the stepper.
use super::{
    curve::{measure, Reading},
    math::*,
    medium::Mesh,
    Result,
};
use aether_optics::matter::Volume;

#[derive(Default)]
pub struct Current {
    pub norm2: f64,
    pub helicity: f64,
    pub unsigned: f64,
}

pub fn neighbours(i: usize, n: usize) -> [[usize; 2]; 3] {
    [1, n, n * n].map(|d| {
        let k = i / d % n;
        [i - k * d + (k + n - 1) % n * d, i - k * d + (k + 1) % n * d]
    })
}

pub fn centred(m: &Volume) -> Vec<V> {
    let n = m.side();
    let face: Vec<V> = m.spin_fluxes().collect();
    (0..face.len())
        .map(|i| {
            let back = neighbours(i, n);
            std::array::from_fn(|d| 0.5 * (face[i][d] + face[back[d][0]][d]))
        })
        .collect()
}

fn currents(m: &Volume) -> Current {
    moments(&centred(m), m.side(), m.spacing())
}

pub fn moments(j: &[V], n: usize, h: f64) -> Current {
    let mut result = Current::default();
    for (i, &v) in j.iter().enumerate() {
        let [dx, dy, dz] = neighbours(i, n).map(|[a, b]| mul(sub(j[b], j[a]), 0.5 / h));
        let curl = [dy[2] - dz[1], dz[0] - dx[2], dx[1] - dy[0]];
        let helicity = dot(v, curl) * h.powi(3);
        result.norm2 += dot(v, v) * h.powi(3);
        result.helicity += helicity;
        result.unsigned += helicity.abs();
    }
    result
}

fn optional<T: std::fmt::Display>(x: Option<T>) -> String {
    x.map(|v| v.to_string()).unwrap_or_default()
}

fn metrics(a: Option<Reading>) -> String {
    let Some(a) = a else {
        return [""; 11].join(",");
    };
    let t = a.topology;
    let gap = |x: Option<f64>| optional(x.map(|v| format!("{v:.8}")));
    let global = |n: i32| optional((t.winding == 0).then_some(n));
    format!(
        "{},{},{},{},{},{},{:.8},{:.8},{:.8},{},{}",
        t.count,
        t.winding,
        global(t.signed),
        global(t.absolute),
        global(t.coloured as i32),
        optional((t.winding == 0).then_some(a.fewest)),
        a.length,
        a.shortest,
        a.longest,
        gap(a.centre_gap),
        gap(a.vertex_gap)
    )
}

/// Compact report for experiments where a disputed reading must be
/// left blank. The two splits still remain separate in the full ledger.
pub fn consensus(v: &Volume) -> String {
    let a = measure(v, false).map(|r| r.topology);
    let b = measure(v, true).map(|r| r.topology);
    match (a, b) {
        (Some(x), Some(y)) if x == y && x.winding == 0 => {
            format!("yes,{},{},{}", x.count, x.signed, x.coloured)
        }
        (Some(x), Some(y)) if x == y => format!("wrapping,{},,", x.count),
        (Some(_), Some(_)) => "no,,,".into(),
        _ => "unresolved,,,".into(),
    }
}

pub fn geometry_header() -> String {
    let columns =
        "loops,wrapping,link,abs_link,fox3,crossings,length,shortest,longest,centre_gap,vertex_gap";
    let second = columns
        .split(',')
        .map(|k| format!("alt_{k}"))
        .collect::<Vec<_>>()
        .join(",");
    format!("agreement,{columns},{second}")
}
pub fn header() {
    println!("case,side,width,ticks,beta,origin_x,origin_y,origin_z,radius,seed,strength,time,energy,spin,excess,j2,j_curl_j,abs_j_curl_j,{}",geometry_header());
}
pub fn geometry_row(v: &Volume) -> String {
    let a = measure(v, false);
    let other = measure(v, true);
    let agreement = match (a, other) {
        (Some(x), Some(y)) if x.topology == y.topology => "yes",
        (Some(_), Some(_)) => "no",
        _ => "unresolved",
    };
    format!("{agreement},{},{}", metrics(a), metrics(other))
}

pub struct Trial<'a> {
    pub mesh: Mesh,
    pub case: &'a str,
    pub radius: Option<f64>,
    pub seed: Option<u64>,
    pub strength: Option<f64>,
}

impl Trial<'_> {
    fn record(&self, v: &Volume, time: f64) {
        let mesh = self.mesh;
        let b = v.balance();
        let beta = v.law().binding;
        let free = b.energy() - (1. - beta).sqrt() * b.spin;
        let c = currents(v);
        println!(
            "{},{},{},{},{},{},{},{},{},{},{},{:.8},{:.11},{:.11},{:.11},{:.10},{:.10},{:.10},{}",
            self.case,
            mesh.side,
            mesh.width,
            mesh.ticks,
            beta,
            mesh.offset[0],
            mesh.offset[1],
            mesh.offset[2],
            optional(self.radius),
            optional(self.seed),
            optional(self.strength),
            time,
            b.energy(),
            b.spin,
            free,
            c.norm2,
            c.helicity,
            c.unsigned,
            geometry_row(v)
        );
    }

    pub fn evolve(&self, mut v: Volume, end: usize, per_unit: usize) -> Result {
        let mesh = self.mesh;
        assert_eq!(mesh.ticks % per_unit, 0);
        for tick in 0..=end * mesh.ticks {
            if tick != 0 {
                v.step(mesh.dt())?;
            }
            if tick % (mesh.ticks / per_unit) == 0 {
                self.record(&v, tick as f64 * mesh.dt());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::medium::prepare;
    use aether_optics::matter::Law;
    #[test]
    fn current_moments_are_symmetric_under_conjugation() {
        let mesh = Mesh::new(24);
        let read = |name| currents(&prepare(mesh, Law::default(), name, 3.).unwrap());
        let a = read("linked");
        let b = read("conjugate");
        assert!(a.norm2 > 1.);
        assert_eq!(a.norm2, b.norm2);
        assert_eq!(a.helicity, b.helicity);
        assert_eq!(read("erased").norm2, 0.);
        for i in 0..27 {
            for (j, [l, r]) in neighbours(i, 3).into_iter().enumerate() {
                assert_eq!(neighbours(l, 3)[j][1], i);
                assert_eq!(neighbours(r, 3)[j][0], i);
            }
        }
    }
}
