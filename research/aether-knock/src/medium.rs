//! One law for all contacts. No role, memory of an encounter or test of life.
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    pub a: f64,
    pub b: f64,
}
impl Light {
    pub const DARK: Self = Self { a: 0., b: 0. };
    pub const fn new(a: f64, b: f64) -> Self {
        Self { a, b }
    }
    pub fn energy(self) -> f64 {
        0.5 * (self.a * self.a + self.b * self.b)
    }
    pub fn flip(self) -> Self {
        Self::new(self.b, self.a)
    }
}

/// Unwrapped angle in radians and its time derivative.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rotor {
    pub q: f64,
    pub p: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    /// Strength of the angle dependence of scattering, in [0,1].
    pub exposure: f64,
    /// Signed overlap susceptibility.
    pub overlap: f64,
    pub stiffness: f64,
    /// Free motion between contacts and the flight time over one bond.
    pub flight: f64,
    pub subdivisions: u32,
}
impl Default for Law {
    fn default() -> Self {
        Self {
            exposure: 1. / 32.,
            overlap: 0.25,
            stiffness: 1.,
            flight: 1.,
            subdivisions: 4,
        }
    }
}

fn sinc(x: f64) -> f64 {
    if x == 0. {
        1.
    } else {
        x.sin() / x
    }
}
impl Law {
    pub fn validate(self) {
        assert!((0.0..=1.).contains(&self.exposure) && self.overlap.is_finite());
        assert!(self.stiffness > 0. && self.flight > 0. && self.subdivisions > 0);
        assert!(self.stiffness * (self.flight / f64::from(self.subdivisions)).powi(2) <= 1.);
    }
    pub fn energy(self, m: Rotor) -> f64 {
        m.p * m.p + self.stiffness * (0.5 * m.q).sin().powi(2)
    }

    /// A symmetric discrete gradient step. For d = q' - q we use
    /// p' - p = -h k sin(q + d/2) sinc(d/2) / 4, d = h(p+p')/2.
    /// For k h² <= 1 the fixed point map has slope at most 1/16.
    pub fn coast(self, mut m: Rotor) -> Rotor {
        if m == Rotor::default() {
            return m;
        }
        let h = self.flight / f64::from(self.subdivisions);
        for _ in 0..self.subdivisions {
            let mut d = h * m.p;
            let mut dp = 0.;
            for j in 0..40 {
                // On a long unwrapped turn, adding d/2 to q can round
                // alternately up and down. Re-evaluate the midpoint by
                // angle addition before declaring failure. Same tolerance.
                let mid = if j < 20 {
                    (m.q + d * 0.5).sin()
                } else {
                    let (s, c) = m.q.sin_cos();
                    let (u, v) = (d * 0.5).sin_cos();
                    s * v + c * u
                };
                dp = -0.25 * h * self.stiffness * mid * sinc(d * 0.5);
                let next = h * (m.p + dp * 0.5);
                if (next - d).abs() <= 4. * f64::EPSILON * (1. + next.abs()) {
                    d = next;
                    break;
                }
                assert!(
                    j < 39,
                    "free step did not converge {m:?} h={h} d={d} next={next}"
                );
                d = next;
            }
            m.q += d;
            m.p += dp;
        }
        m
    }

    /// Return cosine and sine of the contact angle. A lone ray in a
    /// quiescent line is free. Overlap of opposite rays can change that.
    pub fn angle(self, q: f64, rays: Light) -> (f64, f64) {
        let c = 1. - self.exposure * (1. - q.cos());
        let s = ((1. - c) * (1. + c)).sqrt();
        let z = self.overlap * (rays.a * rays.b);
        let t = (1. - z * z) / (1. + z * z);
        let v = 2. * z / (1. + z * z);
        (c * t - s * v, s * t + c * v)
    }

    /// Scatter first, then coast. Only the even optical amplitude couples
    /// to the rate. The optical odd amplitude passes without a change.
    pub fn meet(self, before: Rotor, rays: Light) -> Contact {
        if before == Rotor::default() && (rays.a == 0. || rays.b == 0.) {
            return Contact {
                before,
                rays,
                out: rays,
                after: before,
            };
        }
        let (c, s) = self.angle(before.q, rays);
        let u = 0.5 * (rays.a + rays.b);
        let delta = (c - 1.) * u - s * before.p;
        let kicked = Rotor {
            q: before.q,
            p: s * u + c * before.p,
        };
        Contact {
            before,
            rays,
            out: Light::new(rays.a + delta, rays.b + delta),
            after: self.coast(kicked),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Contact {
    pub before: Rotor,
    pub rays: Light,
    pub out: Light,
    pub after: Rotor,
}
impl Contact {
    pub fn deposit(self) -> f64 {
        self.rays.energy() - self.out.energy()
    }
    pub fn turns(self) -> f64 {
        (self.after.q - self.before.q) / TAU
    }
}

/// The aperture is cut open. There are `bonds - 1` contacts between its
/// two mouths. An outgoing wave is collected once, never recycled by Line.
#[derive(Clone, Debug)]
pub struct Line {
    law: Law,
    rotors: Vec<Rotor>,
    rays: Vec<Light>,
    next: Vec<Light>,
}
impl Line {
    pub fn new(bonds: usize, law: Law) -> Self {
        law.validate();
        assert!(bonds >= 2);
        let n = bonds - 1;
        Self {
            law,
            rotors: vec![Rotor::default(); n],
            rays: vec![Light::DARK; n],
            next: vec![Light::DARK; n],
        }
    }
    pub fn law(&self) -> Law {
        self.law
    }
    pub fn bonds(&self) -> usize {
        self.rotors.len() + 1
    }
    pub fn motion(&self) -> &[Rotor] {
        &self.rotors
    }
    pub fn light(&self) -> &[Light] {
        &self.rays
    }
    pub fn bound(&self) -> f64 {
        self.rotors.iter().map(|&m| self.law.energy(m)).sum()
    }
    pub fn flying(&self) -> f64 {
        self.rays.iter().map(|r| r.energy()).sum()
    }
    pub fn energy(&self) -> f64 {
        self.bound() + self.flying()
    }

    /// Bench intervention. Sites are numbered 1..bonds. Return signed work.
    pub fn replace(&mut self, site: usize, value: Rotor) -> f64 {
        let old = std::mem::replace(&mut self.rotors[site - 1], value);
        self.law.energy(value) - self.law.energy(old)
    }
    /// Replace only the ray travelling from site toward the first mouth
    /// on its first bond. The aperture has already collected site 1's ray.
    pub fn intercept(&mut self, site: usize, value: f64) -> f64 {
        assert!(site > 1 && site < self.bonds());
        let old = std::mem::replace(&mut self.rays[site - 2].b, value);
        0.5 * (value * value - old * old)
    }
    /// Collect two outgoing rays before their next meeting. Only an
    /// interior site has both neighbours in the simulated line.
    pub fn collect_pair(&mut self, site: usize) -> f64 {
        assert!(site > 1 && site + 1 < self.bonds());
        let a = std::mem::take(&mut self.rays[site].a);
        let b = std::mem::take(&mut self.rays[site - 2].b);
        Light::new(a, b).energy()
    }
    pub fn drain(&mut self) -> f64 {
        let paid = self.flying();
        self.rays.fill(Light::DARK);
        paid
    }

    pub fn step(&mut self, offer: Light) -> Light {
        self.observe(offer, false, |_, _| {})
    }

    /// Incoming a goes toward increasing indices. At the aperture a is
    /// the ray sent or received at the first mouth, b at the second.
    pub fn observe(
        &mut self,
        offer: Light,
        reverse: bool,
        mut audit: impl FnMut(usize, Contact),
    ) -> Light {
        let n = self.rotors.len();
        self.rays[0].a = offer.a;
        self.rays[n - 1].b = offer.b;
        let mut collected = Light::DARK;
        for k in 0..n {
            let i = if reverse { n - 1 - k } else { k };
            let c = self.law.meet(self.rotors[i], self.rays[i]);
            self.rotors[i] = c.after;
            if i == 0 {
                collected.a = c.out.b
            } else {
                self.next[i - 1].b = c.out.b
            }
            if i + 1 == n {
                collected.b = c.out.a
            } else {
                self.next[i + 1].a = c.out.a
            }
            audit(i + 1, c);
        }
        self.next[0].a = 0.;
        self.next[n - 1].b = 0.;
        std::mem::swap(&mut self.rays, &mut self.next);
        collected
    }
}
