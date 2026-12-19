//! No moment hierarchy, RK4, or spectral readout. The grid is a
//! quadrature in the rotating frame. Its cells are never observers.
use super::*;
use crate::lab::phase_grid::{polynomial, sample, Grid};

// Pull every cell face back through the monotone displacement map and
// sum the overlaps with piecewise constant old cells, including the seam.
fn push(p: &mut [f64], dx: f64, kick: [f64; 2]) {
    if kick == [0.; 2] {
        return;
    }
    let old = p.to_vec();
    let inverse = |i: usize| {
        let y = (i as f64 - 0.5) * dx;
        let (mut lo, mut hi) = (y - 0.4, y + 0.4);
        for _ in 0..54 {
            let mid = 0.5 * (lo + hi);
            if mid + displacement(mid, kick) < y {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi) / dx + 0.5
    };
    let mut left = inverse(0);
    for (i, z) in p.iter_mut().enumerate() {
        let right = inverse(i + 1);
        *z = 0.;
        for j in left.floor() as isize..right.ceil() as isize {
            let w = right.min((j + 1) as f64) - left.max(j as f64);
            *z += w * old[j.rem_euclid(old.len() as isize) as usize];
        }
        left = right;
    }
}

pub(in crate::lab) fn euler(
    grid: &Grid,
    law: Relaxation,
    p: &[f64],
    [q, v]: [f64; 2],
    out: &mut [f64],
) -> Result<[f64; 2]> {
    let z = grid.moment(p);
    grid.flux(p, z, Drive::default(), grid.law.second * q * q, out)?;
    let dt = grid.dt / law.time;
    Ok([
        q + dt * v,
        v + dt * (z[0] * z[0] + z[1] * z[1] - q - 2. * law.damping * v),
    ])
}

fn look(p: &[f64], dx: f64) -> (usize, usize, Vec<Light>) {
    let mut peaks = Vec::new();
    let (mut n, mut raw) = (0, 0);
    for (i, &v) in p.iter().enumerate() {
        let left = p[(i + p.len() - 1) % p.len()];
        if v > GATE && left <= GATE {
            n += 1;
        }
        if v <= left || v < p[(i + 1) % p.len()] {
            continue;
        }
        raw += 1;
        if v <= GATE {
            continue;
        }
        let [_, a, b, c, d] = polynomial(p, i as isize);
        let (mut lo, mut hi) = (-0.6, 0.6);
        for _ in 0..44 {
            let u = 0.5 * (lo + hi);
            if a + u * (2. * b + u * (3. * c + 4. * d * u)) > 0. {
                lo = u;
            } else {
                hi = u;
            }
        }
        let at = i as f64 + 0.5 * (lo + hi);
        let l = Light {
            early: sample(p, at - APERTURE / dx),
            crest: sample(p, at),
            late: sample(p, at + APERTURE / dx),
        };
        peaks.push(((at * dx + PI).rem_euclid(TAU) - PI, l));
    }
    peaks.sort_by(|a, b| a.0.total_cmp(&b.0));
    (n, raw, peaks.into_iter().map(|x| x.1).collect())
}

pub(super) const GRIDS: [(usize, usize); 3] = [(128, 400), (256, 800), (512, 2400)];

// The caller can branch from the measured state after the last stroke.
// Both trajectories then use the same grid, step and face fluxes.
#[derive(Clone)]
pub(in crate::lab) struct Cells<'a> {
    grid: &'a Grid,
    rate: usize,
    tick: usize,
    kick: [f64; 2],
    rho: Vec<f64>,
    a: Vec<f64>,
    b: Vec<f64>,
    pub qp: [f64; 2],
    low: f64,
    error: f64,
}

impl<'a> Cells<'a> {
    pub fn new(grid: &'a Grid, rate: usize, code: &str) -> Result<Self> {
        let cfg = Setup::default();
        let rho = grid.ripple(cfg.seed);
        if grid.dt != 1. / rate as f64 || !rate.is_multiple_of(20) {
            return Err("incompatible cell and observation steps");
        }
        Ok(Self {
            grid,
            rate,
            tick: 0,
            kick: signs(code)?.map(|x| x * cfg.pulse),
            a: vec![0.; rho.len()],
            b: vec![0.; rho.len()],
            rho,
            qp: [0.; 2],
            low: 1.,
            error: 0.,
        })
    }

    pub fn to(&mut self, until: f64) -> Result {
        let end = until * self.rate as f64;
        if !(self.tick as f64..=18. * self.rate as f64).contains(&end)
            || (end.round() - end).abs() > 1e-8
        {
            return Err("invalid cell sample time");
        }
        let law = Setup::default().response;
        while self.tick < end.round() as usize {
            let first = euler(self.grid, law, &self.rho, self.qp, &mut self.a)?;
            let last = euler(self.grid, law, &self.a, first, &mut self.b)?;
            self.qp = std::array::from_fn(|i| 0.5 * (self.qp[i] + last[i]));
            for (v, w) in self.rho.iter_mut().zip(&self.b) {
                *v = 0.5 * (*v + *w);
            }
            self.tick += 1;
            let t = self.tick as f64 / self.rate as f64;
            if t == FIRST || t == LAST {
                let kick = if t == FIRST {
                    self.kick
                } else {
                    self.kick.map(|v| -v)
                };
                push(&mut self.rho, self.grid.dx, kick);
            }
            let mut total = 0.;
            for &v in &self.rho {
                self.low = self.low.min(v);
                total += v;
            }
            self.error = self.error.max((total / self.rho.len() as f64 - 1.).abs());
            if !(self.low >= 0. && self.error < 1e-10 && total.is_finite()) {
                return Err("nonphysical phase grid");
            }
        }
        Ok(())
    }

    pub(in crate::lab) fn density(&self) -> &[f64] {
        &self.rho
    }

    pub fn look(&self) -> (usize, usize, Vec<Light>) {
        look(&self.rho, self.grid.dx)
    }
}

pub(super) fn run() -> Result {
    println!("code,cells,dt,t,low,mass_error,q,p,zones,peaks,bright,early_a,crest_a,late_a,early_b,crest_b,late_b");
    for code in ["00", "+-", "-+"] {
        for (cells, rate) in GRIDS {
            let grid = Grid::new(cells, rate, Setup::default().law);
            let mut run = Cells::new(&grid, rate, code)?;
            for frame in 80..=360 {
                let t = frame as f64 / 20.;
                run.to(t)?;
                let (n, r, peaks) = run.look();
                let show = |i| {
                    if n == peaks.len() {
                        if let Some(l) = peaks.get(i) {
                            let l: &Light = l;
                            return format!("{:.13},{:.13},{:.13}", l.early, l.crest, l.late);
                        }
                    }
                    ",,".to_owned()
                };
                let [q, p] = run.qp;
                println!(
                    "{code},{cells},{:.12},{t},{:.6e},{:.4e},{q:.12},{p:.12},{n},{r},{},{},{}",
                    grid.dt,
                    run.low,
                    run.error,
                    peaks.len(),
                    show(0),
                    show(1)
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
    fn a_shared_optical_start_can_keep_two_eyes_or_produce_one() -> Result {
        let g = Grid::new(128, 400, Setup::default().law);
        let mut run = Cells::new(&g, 400, "+-")?;
        assert!(Cells::new(&g, 800, "+-").is_err());
        assert!(run.to(0.0001).is_err());
        run.to(8.75)?;
        assert!(run.to(8.).is_err());
        let mut rest = run.clone();
        assert!(rest.qp[1] < -0.39);
        rest.qp[1] = 0.;
        assert_eq!(run.look(), rest.look());
        for frame in 175..=240 {
            let t = frame as f64 / 20.;
            rest.to(t)?;
            let (zones, _, bright) = rest.look();
            assert_eq!((zones, bright.len()), (2, 2));
        }
        // Rate was stopped once, never clamped.
        assert!(rest.qp[1] > 0.06);
        run.to(FUSED)?;
        let (zones, peaks, bright) = run.look();
        assert_eq!((zones, peaks, bright.len()), (1, 1, 1));
        assert!((bright[0].crest - 4.882312).abs() < 1e-6);
        run.to(12.)?;
        let (zones, _, bright) = run.look();
        assert_eq!((zones, bright.len()), (2, 2));
        Ok(())
    }
}
