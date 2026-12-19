//! A periodic volume for the same site variables and spring law as the
//! two-dimensional experiment. No representation of tubes or knots.
use super::{integrate, validate_mesh, Law, Result, Site};

/// Volume integrals with each neighbouring spring counted once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VolumeBalance {
    /// Internal kinetic, local potential and rotor gradient energy.
    pub internal: f64,
    /// Kinetic and mixed strain energy of the one scalar optical channel.
    pub light: f64,
    /// Integral of the internal (x,y) angular momentum density.
    pub spin: f64,
}

impl VolumeBalance {
    /// Total mechanical and optical energy.
    pub fn energy(self) -> f64 {
        self.internal + self.light
    }
}

/// Local values at a point of a [Volume], interpolated between sites.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VolumeReading {
    /// Displacements and velocities at the point.
    pub site: Site,
    /// Interpolated spin density. In general this differs from the spin
    /// of the interpolated displacement and velocity.
    pub spin: f64,
    /// Spin flux per unit area, centred between opposite faces.
    pub current: [f64; 3],
}

impl VolumeReading {
    /// Velocity of a passive label carried by the positive spin current.
    /// A label is lost where its support falls to or below `floor`.
    pub fn transport(self, floor: f64) -> Option<[f64; 3]> {
        if !(floor >= 0. && self.spin > floor) {
            return None;
        }
        let v = self.current.map(|j| j / self.spin);
        v.iter().all(|x| x.is_finite()).then_some(v)
    }
}

/// A cube of period `side * spacing`, with a common [Law] throughout.
/// Physical Z is a third spatial direction. Internal `q[2]` is a separate
/// degree of freedom at each point. The optical variable is one scalar
/// extension of the sheet. It has no electromagnetic polarisation pair.
///
/// `h = spacing` is the separation of two sites. Memory grows as
/// `side³` with 160 bytes of work space per site.
///
/// ```
/// use aether_optics::matter::{Law, Site, Volume};
/// let mut ether = Volume::from_fn(9, 0.5, Law::default(), |_| Site {
///     q: [1., 0., 0.], p: [0., 0.5, 0.], ..Site::default()
/// })?;
/// let spin = ether.balance().spin;
/// // Excite one point of the optical field without inserting a body.
/// ether.kick(|[x, y, z], _| {
///     let flash = if [x, y, z] == [0.; 3] { 0.01 } else { 0. };
///     [0., 0., 0., flash]
/// })?;
/// ether.step(0.1)?;
/// assert!(ether.balance().light > 0.);
/// assert!((ether.balance().spin - spin).abs() < 1e-10);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone)]
pub struct Volume {
    n: usize,
    h: f64,
    law: Law,
    sites: Vec<Site>,
    next: Vec<Site>,
    mid: Vec<[f64; 4]>,
}

fn coordinates(i: usize, n: usize, h: f64) -> [f64; 3] {
    let offset = 0.5 * (n - 1) as f64;
    [i % n, i / n % n, i / n / n].map(|j| (j as f64 - offset) * h)
}

fn pairs(i: usize, n: usize) -> [[usize; 2]; 3] {
    let axis = |stride: usize, coord: usize| {
        [
            if coord == 0 {
                i + stride * (n - 1)
            } else {
                i - stride
            },
            if coord == n - 1 {
                i - stride * (n - 1)
            } else {
                i + stride
            },
        ]
    };
    [axis(1, i % n), axis(n, i / n % n), axis(n * n, i / n / n)]
}

impl Volume {
    /// Initialise the complete field at one instant. X varies fastest,
    /// then Y, then Z. The coordinate origin is the centre of the cube.
    pub fn from_fn(
        side: usize,
        spacing: f64,
        law: Law,
        mut initial: impl FnMut([f64; 3]) -> Site,
    ) -> Result<Self> {
        validate_mesh(side, spacing, law)?;
        let count = side.checked_pow(3).ok_or("mesh too large")?;
        let mut sites = Vec::new();
        let mut next = Vec::new();
        let mut mid = Vec::new();
        sites
            .try_reserve_exact(count)
            .map_err(|_| "mesh too large")?;
        next.try_reserve_exact(count)
            .map_err(|_| "mesh too large")?;
        mid.try_reserve_exact(count).map_err(|_| "mesh too large")?;
        for i in 0..count {
            let site = initial(coordinates(i, side, spacing));
            if !site.valid() {
                return Err("invalid initial site");
            }
            sites.push(site);
        }
        next.resize(count, Site::default());
        mid.resize(count, [0.; 4]);
        Ok(Self {
            n: side,
            h: spacing,
            law,
            sites,
            next,
            mid,
        })
    }

    /// Number of sites along each axis.
    pub fn side(&self) -> usize {
        self.n
    }
    /// Physical distance to a nearest neighbour.
    pub fn spacing(&self) -> f64 {
        self.h
    }
    /// The spatially uniform constitutive coefficients.
    pub fn law(&self) -> Law {
        self.law
    }
    /// Simultaneous site values in X-fastest order.
    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    /// Coordinates and values in [Self::sites] order.
    pub fn samples(&self) -> impl Iterator<Item = ([f64; 3], Site)> + '_ {
        self.sites
            .iter()
            .enumerate()
            .map(move |(i, &s)| (coordinates(i, self.n, self.h), s))
    }

    /// Outward flux of internal angular momentum per unit area across
    /// each positive X, Y and Z face, in [Self::sites] order. The negative
    /// divergence is the instantaneous rate of change of [Site::spin].
    /// For a finite step the flux is evaluated at the half drift.
    pub fn spin_fluxes(&self) -> impl Iterator<Item = [f64; 3]> + '_ {
        (0..self.sites.len()).map(|i| pairs(i, self.n).map(|[_, j]| self.flux(i, j)))
    }

    fn flux(&self, i: usize, j: usize) -> f64 {
        let a = self.sites[i].q;
        let b = self.sites[j].q;
        (self.law.bond_speed.powi(2) / self.h) * (a[1] * b[0] - a[0] * b[1])
    }

    /// Trilinear reading inside the closed cube of sample centres.
    /// Neighbour currents use the periodic boundary, but a label outside
    /// this cube cannot silently reappear on the opposite face. Interpolate
    /// the conserved density and flux separately before taking their ratio.
    pub fn read(&self, position: [f64; 3]) -> Option<VolumeReading> {
        let n = self.n;
        let offset = 0.5 * (n - 1) as f64;
        let axis = |x: f64| {
            if !x.is_finite() || x.abs() > offset * self.h {
                return None;
            }
            let u = (offset + x / self.h).clamp(0., (n - 1) as f64);
            let i = (u as usize).min(n - 2);
            let f = u - i as f64;
            Some([(i, 1. - f), (i + 1, f)])
        };
        let [x, y, z] = position;
        let (cols, rows, layers) = (axis(x)?, axis(y)?, axis(z)?);
        let mut r = VolumeReading::default();
        for (layer, wz) in layers {
            for (row, wy) in rows {
                for (col, wx) in cols {
                    let weight = wx * wy * wz;
                    if weight == 0. {
                        continue;
                    }
                    let i = (layer * n + row) * n + col;
                    let s = self.sites[i];
                    r.site.w += weight * s.w;
                    r.site.rate += weight * s.rate;
                    r.spin += weight * s.spin();
                    for (k, [lo, hi]) in pairs(i, n).into_iter().enumerate() {
                        r.site.q[k] += weight * s.q[k];
                        r.site.p[k] += weight * s.p[k];
                        r.current[k] += 0.5 * weight * (self.flux(i, hi) - self.flux(i, lo));
                    }
                }
            }
        }
        Some(r)
    }

    /// Add velocity increments simultaneously, without changing positions.
    /// An invalid increment leaves the physical state untouched.
    pub fn kick(&mut self, mut impulse: impl FnMut([f64; 3], Site) -> [f64; 4]) -> Result<()> {
        for (i, (dest, &s)) in self.next.iter_mut().zip(&self.sites).enumerate() {
            *dest = s;
            dest.accelerate(impulse(coordinates(i, self.n, self.h), s));
            if !dest.valid() {
                return Err("invalid impulse");
            }
        }
        std::mem::swap(&mut self.sites, &mut self.next);
        Ok(())
    }

    /// Half drift, kick from all six neighbours, half drift. A linear
    /// stability check is necessary but nonlinear states may need smaller dt.
    pub fn step(&mut self, dt: f64) -> Result<()> {
        let n = self.n;
        integrate(
            &mut self.sites,
            &mut self.next,
            &mut self.mid,
            self.law,
            self.h,
            dt,
            |i| pairs(i, n),
        )
    }

    /// Integrate both energies and internal angular momentum over one period.
    pub fn balance(&self) -> VolumeBalance {
        let mut balance = VolumeBalance::default();
        let law = self.law;
        let dv = self.h.powi(3);
        for (i, &site) in self.sites.iter().enumerate() {
            let s = site.amplitude2();
            let pot = s * (1. + law.binding * s * (s - 2.));
            let mut mech = super::squares(site.p) + pot;
            let mut light = site.rate * site.rate;
            let [x, y, z, u] = site.elastic(law.coupling);
            for [_, j] in pairs(i, self.n) {
                let other = self.sites[j];
                let [a, b, c, v] = other.elastic(law.coupling);
                mech += (law.bond_speed / self.h).powi(2)
                    * (super::squares([a - x, b - y, c - z])
                        + law.cohesion * (other.amplitude2() - s).powi(2));
                light += (law.light_speed / self.h).powi(2) * (v - u).powi(2);
            }
            balance.internal += 0.5 * dv * mech;
            balance.light += 0.5 * dv * light;
            balance.spin += dv * site.spin();
        }
        balance
    }
}
