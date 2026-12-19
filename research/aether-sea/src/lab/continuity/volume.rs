//! Independent check in physical phase rather than Fourier coefficients.
//! Only the forcing windows, output convention and constitutive constants
//! are shared with the spectral run. No spectral reconstruction is used.
use super::*;

use crate::lab::phase_grid::{polynomial, sample, Grid};
impl Grid {
    fn euler(&self, p: &[f64], q: f64, drive: Drive, out: &mut [f64]) -> Result<f64> {
        let z @ [x, y, _, _] = self.moment(p);
        let a = x * x + y * y;
        let (second, q_next) = match self.law.response {
            Response::Instant => (self.law.second * a * a, 0.),
            Response::Delayed(tau) => (self.law.second * q * q, q + self.dt * (a - q) / tau),
            Response::Constant => (self.law.second, 0.),
        };
        self.flux(p, z, drive, second, out)?;
        Ok(q_next)
    }
}

fn read(p: &[f64], dx: f64, floor: f64) -> Result<([f64; 2], f64, [f64; 2])> {
    let mut peaks = Vec::new();
    let mut count = 0;
    for i in 0..p.len() {
        let before = p[(i + p.len() - 1) % p.len()];
        if p[i] <= floor {
            continue;
        }
        if before <= floor {
            count += 1;
        }
        if p[i] <= before || p[i] < p[(i + 1) % p.len()] {
            continue;
        }
        let [_, l, q, r, s] = polynomial(p, i as isize);
        let (mut a, mut b) = (-0.6, 0.6);
        for _ in 0..44 {
            let u = (a + b) * 0.5;
            if l + u * (2. * q + u * (3. * r + 4. * u * s)) > 0. {
                a = u;
            } else {
                b = u;
            }
        }
        let c = i as f64 + (a + b) * 0.5;
        let lo = sample(p, c - APERTURE / dx);
        let hi = sample(p, c + APERTURE / dx);
        peaks.push((sample(p, c), (hi - lo) / (hi + lo), [lo, hi]));
    }
    if count != 2 {
        return Err("expected two bright grid intervals");
    }
    let [(x, a, wings), (y, b, _)]: [_; 2] =
        peaks.try_into().map_err(|_| "expected two grid maxima")?;
    Ok(([x.min(y), x.max(y)], -(a + b) * 0.5, wings))
}

pub(super) fn run() -> Result {
    println!("response,history,cells,dt,t,min,mass_error,z1,crest_low,crest_high,joint,wing_early,wing_late");
    for (name, setting, times) in [
        ("instant", super::bare::setup(Forward), [6.5, 7., 8.]),
        ("fork", super::bare::setup(Quiet), [8., 12., 16.]),
        ("pair", super::bare::setup(Quiet), [8., 12., 16.]),
        (
            "delayed",
            Setup {
                history: Forward,
                ..Setup::default()
            },
            [11., 12., 13.],
        ),
    ] {
        for history in [Quiet, Forward, Reverse] {
            if matches!(name, "pair" | "fork") && history != Quiet {
                continue;
            }
            for (cells, rate) in [(128, 400), (256, 800), (512, 2400)] {
                let grid = Grid::new(cells, rate, setting.law);
                let (dx, dt) = (grid.dx, grid.dt);
                let mut p = grid.ripple(setting.seed);
                if name == "pair" {
                    for (i, v) in p.iter_mut().enumerate() {
                        let x = i as f64 * dx;
                        let bump = |a: f64| (0.5 + 0.5 * a.cos()).powi(24);
                        *v = bump(x - 0.76) + bump(x + 0.76);
                    }
                    let mean = p.iter().sum::<f64>() / cells as f64;
                    p.iter_mut().for_each(|v| *v /= mean);
                }
                let mut section = Section::new(p, 0);
                for t in times {
                    section.advance(&grid, t, Setup { history, ..setting })?;
                    let (low, error) = (section.low, section.error);
                    let z = grid.moment(&section.p);
                    let ([x, y], joint, [lo, hi]) = read(&section.p, dx, setting.floor)?;
                    println!("{name},{},{cells},{dt:.12},{t},{low:.8e},{error:.6e},{:.12},{x:.12},{y:.12},{joint:.12e},{lo:.12},{hi:.12}",
                        history.name(),z[0].hypot(z[1]));
                }
            }
        }
    }
    Ok(())
}

struct Section {
    p: Vec<f64>,
    step: usize,
    q: f64,
    low: f64,
    error: f64,
}

impl Section {
    fn new(p: Vec<f64>, step: usize) -> Self {
        Self {
            p,
            step,
            q: 0.,
            low: 1.,
            error: 0.,
        }
    }
    fn advance(&mut self, grid: &Grid, t: f64, cfg: Setup) -> Result {
        let n = self.p.len();
        let (mut a, mut b) = (vec![0.; n], vec![0.; n]);
        let rate = grid.dt.recip().round();
        let end = (t * rate).round() as usize;
        while self.step < end {
            let drive = cfg
                .history
                .drive(self.step as f64 / rate, cfg.gain, cfg.windows);
            let qa = grid.euler(&self.p, self.q, drive, &mut a)?;
            let qb = grid.euler(&a, qa, drive, &mut b)?;
            self.q = 0.5 * (self.q + qb);
            let mut mass = 0.;
            for (v, w) in self.p.iter_mut().zip(&b) {
                *v = 0.5 * (*v + w);
                self.low = self.low.min(*v);
                mass += *v;
            }
            self.error = self.error.max((mass / n as f64 - 1.).abs());
            self.step += 1;
        }
        Ok(())
    }
}

/// Repeat the regional intervention on the grid. Rotate the samples to
/// align Z1 before the mask. No interpolation or spectral projection is
/// applied to the intervened state before starting its next step.
pub(super) fn location() -> Result {
    use super::location::{Keep, CUT};
    println!("history,cells,width,kept,leak_max,min_at_cut,mass_error,t,joint,reading");
    for history in [Quiet, Forward, Reverse] {
        let cfg = super::bare::setup(history);
        for (n, rate) in [(128, 400), (256, 800), (512, 2400)] {
            let grid = Grid::new(n, rate, cfg.law);
            let mut start = Section::new(grid.ripple(cfg.seed), 0);
            start.advance(&grid, CUT, cfg)?;
            let [x, y, _, _] = grid.moment(&start.p);
            let offset = y.atan2(x) / grid.dx;
            let u: Vec<_> = (0..n)
                .map(|i| sample(&start.p, i as f64 + offset))
                .collect();
            for kept in Keep::ALL {
                let mut p = Vec::with_capacity(n);
                let mut erased = Vec::new();
                for (i, &a) in u.iter().enumerate() {
                    let b = u[(n - i) % n];
                    let w = kept.weight(a.min(b), a.max(b), cfg.floor, 0.16);
                    let v = 0.5 * ((a + b) + w * (a - b));
                    p.push(v);
                    if w == 0. {
                        erased.push(i);
                    }
                }
                let leak = erased
                    .iter()
                    .map(|&i| 0.5 * (p[i] - p[(n - i) % n]).abs())
                    .fold(0., f64::max);
                let low = p.iter().copied().fold(f64::INFINITY, f64::min);
                let mut replay = Section::new(p, start.step);
                replay.advance(&grid, 6.5, cfg)?;
                let (_, s, _) = read(&replay.p, grid.dx, cfg.floor)?;
                println!(
                    "{},{n},0.16,{},{leak:.6e},{low:.10},{:.4e},6.5,{s:.12e},{}",
                    history.name(),
                    kept.name(),
                    replay.error,
                    optics::direction(s, RESOLUTION)
                );
            }
        }
    }
    Ok(())
}
