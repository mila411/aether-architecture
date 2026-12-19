//! Independent check in physical phase rather than Fourier coefficients.
//! Only the forcing windows, output convention and constitutive constants
//! are shared with the spectral run. No spectral reconstruction is used.
use super::*;

struct Grid {
    cell: Vec<[f64; 4]>,
    face: Vec<[f64; 4]>,
    dx: f64,
    dt: f64,
    law: Law,
}

fn basis(x: f64) -> [f64; 4] {
    [x.cos(), x.sin(), (2. * x).cos(), (2. * x).sin()]
}

impl Grid {
    fn moment(&self, p: &[f64]) -> [f64; 4] {
        let mut z = [0.; 4];
        for (v, angle) in p.iter().zip(&self.cell) {
            for k in 0..4 {
                z[k] += v * angle[k];
            }
        }
        z.map(|v| v / p.len() as f64)
    }

    // A centered conservative face flux. The checks below make this
    // explicit Euler substep a nonnegative transfer on the test grids.
    fn euler(&self, p: &[f64], q: f64, drive: Drive, out: &mut [f64]) -> Result<f64> {
        let [x, y, r, s] = self.moment(p);
        let a = x * x + y * y;
        let (second, q_next) = match self.law.response {
            Response::Instant => (self.law.second * a * a, 0.),
            Response::Delayed(tau) => (self.law.second * q * q, q + self.dt * (a - q) / tau),
            Response::Constant => (self.law.second, 0.),
        };
        let d = self.law.diffusion / self.dx;
        let step = self.dt / self.dx;
        out.copy_from_slice(p);
        for (i, &[c1, s1, c2, s2]) in self.face.iter().enumerate() {
            let j = if i + 1 == p.len() { 0 } else { i + 1 };
            let v = (self.law.first + drive.focus) * (y * c1 - x * s1)
                + drive.twist * (x * c1 + y * s1)
                + second * (s * c2 - r * s2);
            if v.abs() > 2. * d || step * (2. * d + v.abs()) > 1. {
                return Err("phase grid violates the positive flux bounds");
            }
            let flux = step * (0.5 * v * (p[i] + p[j]) - d * (p[j] - p[i]));
            out[i] -= flux;
            out[j] += flux;
        }
        Ok(q_next)
    }
}

// A local fourth-degree interpolant, in units of grid spacing.
fn polynomial(p: &[f64], i: isize) -> [f64; 5] {
    let [a, b, c, d, e] =
        [-2, -1, 0, 1, 2].map(|k| p[(i + k).rem_euclid(p.len() as isize) as usize]);
    let l = (a - 8. * b + 8. * d - e) / 12.;
    let q = (-a + 16. * b - 30. * c + 16. * d - e) / 24.;
    let r = (-a + 2. * b - 2. * d + e) / 12.;
    let s = (a - 4. * b + 6. * c - 4. * d + e) / 24.;
    [c, l, q, r, s]
}

fn sample(p: &[f64], x: f64) -> f64 {
    let i = x.round() as isize;
    let u = x - i as f64;
    let [c, l, q, r, s] = polynomial(p, i);
    c + u * (l + u * (q + u * (r + u * s)))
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

impl Grid {
    fn new(cells: usize, rate: usize, law: Law) -> Self {
        // Co-rotate with the unforced medium. The axes only label
        // quadrature points and carry no observer information.
        let dx = TAU / cells as f64;
        Self {
            cell: (0..cells).map(|i| basis(i as f64 * dx)).collect(),
            face: (0..cells).map(|i| basis((i as f64 + 0.5) * dx)).collect(),
            dx,
            dt: 1. / rate as f64,
            law,
        }
    }
    fn ripple(&self, seed: f64) -> Vec<f64> {
        self.cell.iter().map(|z| 1. + 2. * seed * z[0]).collect()
    }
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
