//! One law in the sheet and the cube. No devices in the stepper.
use super::Result;
use aether_optics::matter::{Lattice, Law, Site, Volume};

pub type Point = [f64; 3];
pub const BIRTH: usize = 32;
pub const SPIN_FLOOR: f64 = 0.01;
pub const A: Point = [0., -4.5, 0.];
pub const B: Point = [0., 4.5, 0.];
pub const FAR: f64 = 10.5;

#[derive(Clone, Copy)]
pub struct Mesh {
    pub cube: bool,
    pub n: usize,
    pub width: f64,
    pub ticks: usize,
    pub law: Law,
}

impl Mesh {
    pub fn sheet(n: usize, ticks: usize) -> Self {
        Self {
            cube: false,
            n,
            width: 48.,
            ticks,
            law: Law {
                bond_speed: 0.3,
                coupling: 0.4,
                ..Law::default()
            },
        }
    }
    pub fn dt(self) -> f64 {
        1. / self.ticks as f64
    }
    pub fn h(self) -> f64 {
        self.width / self.n as f64
    }
    pub fn start(self, seeds: &[(Point, f64)]) -> Result<Field> {
        let a = 0.55;
        let omega = (1. + self.law.binding * a * a * (3. * a * a - 4.)).sqrt();
        let radius = 2.5 * self.law.bond_speed;
        Field::from_fn(self, |r| {
            // Add the matched early pair first, preserving mirror symmetry.
            let bump: f64 = seeds
                .iter()
                .map(|&(centre, height)| height * (-distance2(centre, r) / radius.powi(2)).exp())
                .sum();
            Site {
                q: [a, 0., 0.],
                p: [0., a * omega * (1. + bump), 0.],
                ..Site::default()
            }
        })
    }
    pub fn grow(self, seeds: &[(Point, f64)]) -> Result<Field> {
        let mut field = self.start(seeds)?;
        for _ in 0..BIRTH * self.ticks {
            field.step(self.dt())?;
        }
        Ok(field)
    }
}

pub fn distance2(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

#[derive(Clone)]
pub enum Field {
    Sheet(Lattice),
    Cube(Volume),
}

#[derive(Clone, Copy)]
pub struct Local {
    pub q: Point,
    pub spin: f64,
    velocity: Point,
}

#[derive(Clone, Copy)]
pub struct Balance {
    pub energy: f64,
    pub spin: f64,
    pub light: f64,
}

impl Field {
    pub fn from_fn(m: Mesh, mut f: impl FnMut(Point) -> Site) -> Result<Self> {
        if m.n.is_multiple_of(2) || m.ticks == 0 {
            return Err("need an odd mesh and a positive clock rate");
        }
        if m.cube {
            Ok(Self::Cube(Volume::from_fn(m.n, m.h(), m.law, f)?))
        } else {
            Ok(Self::Sheet(Lattice::from_fn(m.n, m.h(), m.law, |x, y| {
                f([x, y, 0.])
            })?))
        }
    }
    /// Laboratory interventions always construct a separate Cauchy state.
    pub fn copy_with(&self, m: Mesh, mut convert: impl FnMut(Point, Site) -> Site) -> Result<Self> {
        let (cube, n, h) = match self {
            Self::Sheet(v) => (false, v.side(), v.spacing()),
            Self::Cube(v) => (true, v.side(), v.spacing()),
        };
        if (cube, n, h) != (m.cube, m.n, m.h()) {
            return Err("cannot change the mesh when copying");
        }
        let mut values = self.sites().iter().copied();
        let copy = Self::from_fn(m, |r| convert(r, values.next().expect("same mesh")))?;
        assert!(values.next().is_none());
        Ok(copy)
    }

    pub fn sites(&self) -> &[Site] {
        match self {
            Self::Sheet(v) => v.sites(),
            Self::Cube(v) => v.sites(),
        }
    }
    pub fn step(&mut self, dt: f64) -> Result {
        match self {
            Self::Sheet(v) => v.step(dt),
            Self::Cube(v) => v.step(dt),
        }
    }
    pub fn balance(&self) -> Balance {
        match self {
            Self::Sheet(v) => {
                let b = v.balance();
                Balance {
                    energy: b.energy(),
                    spin: b.spin,
                    light: b.light,
                }
            }
            Self::Cube(v) => {
                let b = v.balance();
                Balance {
                    energy: b.energy(),
                    spin: b.spin,
                    light: b.light,
                }
            }
        }
    }
    pub fn read(&self, r: Point) -> Result<Local> {
        const LOST: &str = "lost a material mark";
        match self {
            Self::Sheet(v) => {
                let [x, y, z] = r;
                if z != 0. {
                    return Err("off the sheet");
                }
                let s = v.read([x, y]).ok_or(LOST)?;
                let [vx, vy] = s.transport(SPIN_FLOOR).ok_or(LOST)?;
                let n = v.side();
                let axis = |x: f64| {
                    let u = (0.5 * (n - 1) as f64 + x / v.spacing()).clamp(0., (n - 1) as f64);
                    let i = (u as usize).min(n - 2);
                    let d = u - i as f64;
                    [(i, 1. - d), (i + 1, d)]
                };
                let mut tip = 0.;
                for (j, b) in axis(y) {
                    for (i, a) in axis(x) {
                        tip += a * b * v.sites()[j * n + i].q[2];
                    }
                }
                Ok(Local {
                    q: [s.dial[0], s.dial[1], tip],
                    spin: s.spin,
                    velocity: [vx, vy, 0.],
                })
            }
            Self::Cube(v) => {
                let s = v.read(r).ok_or(LOST)?;
                Ok(Local {
                    q: s.site.q,
                    spin: s.spin,
                    velocity: s.transport(SPIN_FLOOR).ok_or(LOST)?,
                })
            }
        }
    }
    /// Advance unforced field and passively follow the current of spin.
    pub fn carry<const N: usize>(&mut self, points: &mut [Point; N], dt: f64) -> Result {
        let mut start = [[0.; 3]; N];
        for (v, &p) in start.iter_mut().zip(points.iter()) {
            *v = self.read(p)?.velocity;
        }
        self.step(dt)?;
        for (p, v) in points.iter_mut().zip(start) {
            let predicted = std::array::from_fn(|k| p[k] + dt * v[k]);
            let w = self.read(predicted)?.velocity;
            for k in 0..3 {
                p[k] += 0.5 * dt * (v[k] + w[k]);
            }
        }
        Ok(())
    }
    pub(super) fn kick(&mut self, mut action: impl FnMut(Point, Site) -> [f64; 4]) -> Result {
        match self {
            Self::Sheet(v) => v.kick(|x, y, s| action([x, y, 0.], s)),
            Self::Cube(v) => v.kick(action),
        }
    }
    /// Laboratory check of the whole X=0 plane. Odd grids only.
    pub fn dark_error(&self, n: usize) -> f64 {
        self.sites()
            .chunks_exact(n)
            .map(|row| {
                let s = row[n / 2];
                [s.w, s.rate, s.q[2], s.p[2]]
                    .into_iter()
                    .map(f64::abs)
                    .fold(0., f64::max)
            })
            .fold(0., f64::max)
    }
}

/// A single release turns the local tangential velocity towards z. This
/// clutch is an extra mechanical hypothesis. It spends angular momentum
/// but preserves kinetic energy and does not touch w or its velocity.
#[derive(Clone, Copy, Debug)]
pub struct Release {
    pub centre: Point,
    pub radius: f64,
    pub angle: f64,
}

impl Release {
    pub(super) fn impulse(self, r: Point, s: Site) -> [f64; 4] {
        let t = 1. - distance2(self.centre, r) / self.radius.powi(2);
        let rho = s.q[0].hypot(s.q[1]);
        if t <= 0. || rho == 0. {
            return [0.; 4];
        }
        let (sin, cos) = (self.angle * t * t * t).sin_cos();
        let tangent = s.spin() / rho;
        let delta = (cos - 1.) * tangent - sin * s.p[2];
        [
            -s.q[1] / rho * delta,
            s.q[0] / rho * delta,
            sin * tangent + (cos - 1.) * s.p[2],
            0.,
        ]
    }
}

/// Reject overlapping turns: adding two finite rotation increments
/// at the same site would supply a spurious amount of energy.
pub fn release(field: &mut Field, actions: &[Release]) -> Result {
    for (i, a) in actions.iter().enumerate() {
        if !(a.radius > 0.
            && a.radius.is_finite()
            && a.angle.is_finite()
            && a.centre.iter().all(|x| x.is_finite()))
        {
            return Err("invalid release");
        }
        for b in &actions[..i] {
            if distance2(a.centre, b.centre) < (a.radius + b.radius).powi(2) {
                return Err("overlapping releases");
            }
        }
    }
    field.kick(|r, s| {
        for a in actions {
            if distance2(r, a.centre) < a.radius.powi(2) {
                return a.impulse(r, s);
            }
        }
        [0.; 4]
    })
}
