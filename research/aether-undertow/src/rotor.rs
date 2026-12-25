//! A spatially homogeneous alternative to the contact. Every position has
//! the same two initially still degrees of freedom. They can push light back.
//! A reproducible finite approximation to the continuum argument in ROTOR.md.

use std::f64::consts::PI;

pub const ETA: f64 = 1. / 1024.;

#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub gain: f64,
    pub frequency: f64,
    pub threshold: f64,
    pub anisotropy: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            gain: 64.,
            frequency: 12.,
            threshold: 0.05,
            anisotropy: 0.25,
        }
    }
}

fn response(v: f64) -> (f64, f64) {
    let x = v.max(0.);
    let d = 1. + x * x;
    (x * x / d, 2. * x / (d * d))
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Rotor {
    pub p: f64,
    pub q: f64,
}

impl Rotor {
    pub fn square(self) -> f64 {
        self.p * self.p + self.q * self.q
    }
    pub fn radius(self) -> f64 {
        self.square().sqrt()
    }

    // Cross (frequency + q K_u, 0, K) with (u,p,q) at the midpoint.
    // For a trial axis solve the skew linear problem directly. Only the
    // axis needs iteration. z is invariant under uniform translation of f.
    fn collide(&mut self, u: f64, z: f64, half: f64, mat: Material) -> Result<f64, &'static str> {
        let g = mat.gain * response(z - mat.anisotropy).0;
        if (g == 0. || u >= -mat.threshold) && self.p == 0. && self.q == 0. {
            return Ok(0.);
        }
        let mut mid_u = u;
        let mut mid_q = self.q;
        for _ in 0..32 {
            let (r, d) = response(-mid_u - mat.threshold);
            let a = half * g * r;
            let b = half * (mat.frequency - mid_q * g * d);
            let mid_p = (self.p + a * u - b * self.q) / (1. + a * a + b * b);
            let v = u - a * mid_p;
            let y = self.q + b * mid_p;
            if (v - mid_u).abs() + (y - mid_q).abs() <= 4. * f64::EPSILON {
                self.p += 2. * (a * v - b * y);
                self.q += 2. * b * mid_p;
                return Ok(-2. * a * mid_p);
            }
            mid_u = v;
            mid_q = y;
        }
        Err("rotor midpoint failed to converge")
    }
}

#[derive(Debug, Clone)]
pub struct Medium {
    material: Material,
    rate: usize,
    directions: usize,
    width: usize,
    motion: Vec<f64>,
    rotors: Vec<Rotor>,
    light: Vec<f64>,
    angular: Vec<f64>,
    change: Vec<f64>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Budget {
    pub optical: f64,
    pub internal: f64,
    pub mechanical: f64,
    pub max_light: f64,
    pub peak_radius: f64,
}
impl Budget {
    pub fn total(self) -> f64 {
        self.optical + self.internal + self.mechanical
    }
}

impl Medium {
    /// Unit maximum speed, period two. One half-flight moves every channel
    /// an integer number of cells. No interpolation or boundary heat loss.
    pub fn new(
        sign: i8,
        directions: usize,
        rate: usize,
        material: Material,
    ) -> Result<Self, &'static str> {
        if !matches!(sign, -1 | 1)
            || !(4..=64).contains(&directions)
            || !(16..=256).contains(&rate)
            || !(0. ..=256.).contains(&material.gain)
            || !(0. ..=32.).contains(&material.frequency)
            || !(-2. ..=2.).contains(&material.threshold)
            || !(-2. ..=2.).contains(&material.anisotropy)
        {
            return Err("invalid polarity, resolution or material");
        }
        let width = 4 * directions * rate;
        let cold = (0..width)
            .map(|i| {
                let phase = 2. * PI * i as f64 / width as f64;
                f64::from(sign) * phase.cos() + ETA * ((2. * phase).cos() + (3. * phase).cos())
            })
            .collect::<Vec<_>>();
        let mut medium = Self {
            material,
            rate,
            directions,
            width,
            motion: cold.repeat(directions),
            rotors: vec![Rotor::default(); width],
            light: vec![0.; width],
            angular: vec![0.; width],
            change: vec![0.; width],
        };
        medium.project();
        Ok(medium)
    }
    pub fn width(&self) -> usize {
        self.width
    }
    pub fn light(&self) -> &[f64] {
        &self.light
    }
    pub fn rotors(&self) -> &[Rotor] {
        &self.rotors
    }

    /// Total directional energy density, without subtracting local light.
    pub fn density(&self, site: usize) -> f64 {
        assert!(site < self.width);
        self.motion
            .chunks_exact(self.width)
            .map(|row| row[site] * row[site])
            .sum::<f64>()
            / (2. * self.directions as f64)
    }

    fn project(&mut self) {
        self.light.fill(0.);
        self.angular.fill(0.);
        let n = self.directions as f64;
        for (j, row) in self.motion.chunks_exact(self.width).enumerate() {
            let c = (2. * j as f64 + 1. - n) / n;
            // Subtract the small quadrature mean of 1 - 3 c².
            let weight = 1. - 3. * c * c - 1. / (n * n);
            for ((u, z), v) in self.light.iter_mut().zip(&mut self.angular).zip(row) {
                *u += v;
                *z += weight * v;
            }
        }
        for (u, z) in self.light.iter_mut().zip(&mut self.angular) {
            *u /= n;
            *z /= n;
        }
    }
    fn stream(&mut self) {
        for (j, row) in self.motion.chunks_exact_mut(self.width).enumerate() {
            let displacement = 2 * j as isize + 1 - self.directions as isize;
            if displacement >= 0 {
                row.rotate_right(displacement as usize)
            } else {
                row.rotate_left(displacement.unsigned_abs())
            }
        }
    }
    /// Advance one step of the finite numerical control. Stop using the run
    /// on error: a partial split is not a measurement.
    pub fn advance(&mut self) -> Result<(), &'static str> {
        self.stream();
        self.project();
        for i in 0..self.width {
            self.change[i] = self.rotors[i].collide(
                self.light[i],
                self.angular[i],
                0.5 / self.rate as f64,
                self.material,
            )?;
        }
        for row in self.motion.chunks_exact_mut(self.width) {
            for (v, du) in row.iter_mut().zip(&self.change) {
                *v += du
            }
        }
        self.stream();
        self.project();
        Ok(())
    }

    /// Laboratory reversal control only. A free return never calls this.
    pub fn reverse(&mut self) {
        let (lo, hi) = self.motion.split_at_mut(self.width * (self.directions / 2));
        for (a, b) in lo
            .chunks_exact_mut(self.width)
            .zip(hi.chunks_exact_mut(self.width).rev())
        {
            a.swap_with_slice(b)
        }
        for r in &mut self.rotors {
            r.p = -r.p
        }
        self.project();
    }

    /// Compare the full state, including angular order and both signed
    /// mechanical variables. Disallow a comparison of different meshes.
    pub fn separation(&self, other: &Self) -> Option<f64> {
        if self.width != other.width || self.directions != other.directions {
            return None;
        }
        let a = self
            .motion
            .iter()
            .zip(&other.motion)
            .map(|(x, y)| (x - y).abs());
        let b = self
            .rotors
            .iter()
            .zip(&other.rotors)
            .map(|(x, y)| (x.p - y.p).abs().max((x.q - y.q).abs()));
        Some(a.chain(b).fold(0., f64::max))
    }

    pub fn budget(&self) -> Budget {
        let n = self.width as f64;
        let mut b = Budget::default();
        for (&u, r) in self.light.iter().zip(&self.rotors) {
            b.optical += u * u;
            b.mechanical += r.square();
            b.peak_radius = b.peak_radius.max(r.radius());
            b.max_light = b.max_light.max(u.abs());
        }
        for row in self.motion.chunks_exact(self.width) {
            b.internal += row
                .iter()
                .zip(&self.light)
                .map(|(v, u)| (v - u) * (v - u))
                .sum::<f64>();
        }
        b.optical /= n;
        b.mechanical /= n;
        b.internal /= n * self.directions as f64;
        b
    }
}
