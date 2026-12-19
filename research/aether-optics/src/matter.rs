//! A mechanical hypothesis for matter in the aether.
//!
//! Each site has identical internal coordinates `q = (x,y,z)` and an
//! out-of-plane displacement `w`. The strain on a transverse link is the
//! difference of `u = w - g z (x²+y²)` divided by the spacing. Both fields
//! feel the derivative of the **same** spring energy. Empty space transmits
//! a wave without exciting a rotor. The in-plane spin can be brightened by
//! tipping it out of plane.
//!
//! The anharmonic spring, internal axes and strain coupling are experimental
//! additions. The independent `kelvin_patch` example tests a historical
//! vortex prediction. Spin here is internal angular momentum, not fluid curl.
//! See `docs/notes/MATTER.md` for the experiments and their limitations.
//!
//! ```
//! use aether_optics::matter::{Lattice, Law};
//! let mut space = Lattice::new(41, 0.5, Law::default())?;
//! // No displacement, no object, just two successive velocity increments.
//! for axis in [0, 1] {
//!     space.kick(|x, y, _| {
//!         let mut impulse = [0.; 4];
//!         impulse[axis] = (-(x*x + y*y) / 12.).exp();
//!         impulse
//!     })?;
//!     for _ in 0..12 { space.step(0.125)?; }
//! }
//! assert!(space.balance().spin > 0.);
//! # Ok::<(), &'static str>(())
//! ```

mod clock;
mod current;
mod volume;
pub use clock::Clock;
pub use current::Reading;
pub use volume::{Volume, VolumeBalance, VolumeReading};

type Result<T> = std::result::Result<T, &'static str>;

/// Units set the inertia density and the small oscillation frequency to one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    /// Long wavelength speed of a free transverse wave.
    pub light_speed: f64,
    /// Square root of the spring constant between neighbouring rotors.
    pub bond_speed: f64,
    /// β in V(s) = s(1 + βs(s − 2))/2, s = |q|². Zero is the linear control.
    pub binding: f64,
    /// Additional b²χ |∇s|²/2 energy for changes in oscillation size.
    /// Leaves small waves unchanged while selecting the frame of the mesh.
    pub cohesion: f64,
    /// g in the strain coordinate u. Zero separates the two systems.
    pub coupling: f64,
}

impl Default for Law {
    fn default() -> Self {
        Self {
            light_speed: 1.,
            bond_speed: 1.,
            binding: 0.5,
            cohesion: 0.,
            coupling: 0.2,
        }
    }
}

/// One sample of the medium, with simultaneous positions and velocities.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Site {
    pub q: [f64; 3],
    pub p: [f64; 3],
    pub w: f64,
    pub rate: f64,
}

impl Site {
    pub fn amplitude2(self) -> f64 {
        self.q[0] * self.q[0] + self.q[1] * self.q[1] + self.q[2] * self.q[2]
    }

    pub fn spin(self) -> f64 {
        self.q[0] * self.p[1] - self.q[1] * self.p[0]
    }

    fn elastic(self, g: f64) -> [f64; 4] {
        let [x, y, z] = self.q;
        [x, y, z, self.w - g * z * (x * x + y * y)]
    }

    fn velocities(self) -> [f64; 4] {
        [self.p[0], self.p[1], self.p[2], self.rate]
    }

    fn drift(&mut self, dt: f64) {
        for (x, v) in self.q.iter_mut().zip(self.p) {
            *x += dt * v;
        }
        self.w += dt * self.rate;
    }

    fn accelerate(&mut self, impulse: [f64; 4]) {
        for (v, add) in self.p.iter_mut().zip(impulse) {
            *v += add;
        }
        self.rate += impulse[3];
    }

    fn valid(self) -> bool {
        // Keep ample exponent headroom for sixth powers and energy sums.
        self.q
            .into_iter()
            .chain([self.w])
            .chain(self.velocities())
            .all(|v| v.abs() < 1e30)
    }
}

/// Area integrals in the rest frame of the mesh.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Balance {
    /// Rotor kinetic, local potential and neighbour energies.
    pub internal: f64,
    /// Transverse kinetic and **all** mixed strain energy.
    pub light: f64,
    /// Exact continuous symmetry of rotations in the (x,y) plane.
    pub spin: f64,
    /// −∫ (p·∇q + ẇ ∇w). The discrete mesh has no continuous translation
    /// symmetry. Check its drift before interpreting an impulse measurement.
    pub momentum: [f64; 2],
}

impl Balance {
    pub fn energy(self) -> f64 {
        self.internal + self.light
    }
}

/// A periodic square lattice, without object identities, forces on centres,
/// prescribed velocities, moving masks or a distinguished optical receiver.
#[derive(Clone)]
pub struct Lattice {
    n: usize,
    h: f64,
    law: Law,
    sites: Vec<Site>,
    next: Vec<Site>,
    mid: Vec<[f64; 4]>,
}

impl Lattice {
    /// At rest. Coordinates are centred on the square, in physical mesh units.
    pub fn new(side: usize, spacing: f64, law: Law) -> Result<Self> {
        let n = side.checked_mul(side).ok_or("mesh too large")?;
        validate_mesh(side, spacing, law)?;
        let mut sites = Vec::new();
        let mut next = Vec::new();
        let mut mid = Vec::new();
        sites.try_reserve_exact(n).map_err(|_| "mesh too large")?;
        next.try_reserve_exact(n).map_err(|_| "mesh too large")?;
        mid.try_reserve_exact(n).map_err(|_| "mesh too large")?;
        sites.resize(n, Site::default());
        next.resize(n, Site::default());
        mid.resize(n, [0.; 4]);
        Ok(Self {
            n: side,
            h: spacing,
            law,
            sites,
            next,
            mid,
        })
    }

    /// Prepare a Cauchy state with displacements and velocities at a common
    /// instant. Coordinates follow [Self::samples]. This sets no constraints
    /// on later motion and leaves all constitutive coefficients uniform.
    pub fn from_fn(
        side: usize,
        spacing: f64,
        law: Law,
        mut initial: impl FnMut(f64, f64) -> Site,
    ) -> Result<Self> {
        let mut lattice = Self::new(side, spacing, law)?;
        let offset = 0.5 * (side - 1) as f64;
        for (i, site) in lattice.sites.iter_mut().enumerate() {
            let x = ((i % side) as f64 - offset) * spacing;
            let y = ((i / side) as f64 - offset) * spacing;
            *site = initial(x, y);
            if !site.valid() {
                return Err("invalid initial site");
            }
        }
        Ok(lattice)
    }

    pub fn law(&self) -> Law {
        self.law
    }
    pub fn side(&self) -> usize {
        self.n
    }
    pub fn spacing(&self) -> f64 {
        self.h
    }
    /// Row-major order, increasing x first.
    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    pub fn samples(&self) -> impl Iterator<Item = (f64, f64, Site)> + '_ {
        let offset = 0.5 * (self.n - 1) as f64;
        self.sites.iter().enumerate().map(move |(i, &s)| {
            (
                ((i % self.n) as f64 - offset) * self.h,
                ((i / self.n) as f64 - offset) * self.h,
                s,
            )
        })
    }

    /// Add velocity increments to the three internal axes and the transverse
    /// field. All increments see the same initial state. A failed kick or
    /// step leaves the physical state untouched.
    pub fn kick(&mut self, mut impulse: impl FnMut(f64, f64, Site) -> [f64; 4]) -> Result<()> {
        let offset = 0.5 * (self.n - 1) as f64;
        for (i, (target, &s)) in self.next.iter_mut().zip(&self.sites).enumerate() {
            *target = s;
            let x = ((i % self.n) as f64 - offset) * self.h;
            let y = ((i / self.n) as f64 - offset) * self.h;
            target.accelerate(impulse(x, y, s));
            if !target.valid() {
                return Err("invalid impulse");
            }
        }
        std::mem::swap(&mut self.next, &mut self.sites);
        Ok(())
    }

    /// Drift, then a simultaneous momentum kick at the midpoint, then drift.
    /// The linear stability limit is a necessary check. Strongly excited
    /// nonlinear springs may require a smaller step. Repeat with half dt.
    pub fn step(&mut self, dt: f64) -> Result<()> {
        let n = self.n;
        integrate(
            &mut self.sites,
            &mut self.next,
            &mut self.mid,
            self.law,
            self.h,
            dt,
            |i| {
                let [l, r, d, u] = neighbours(i, n);
                [[l, r], [d, u]]
            },
        )
    }

    /// Upper bound on (∫s)² / ∫s² from energy and spin, s = |q|².
    /// For 0 < β < 1 and E < |Q|, complete dilution is impossible under
    /// exact energy conservation. No assertion about the number, location
    /// or lifetime of peaks. Numerical time stepping changes E slightly.
    /// Returns `None` when these integrals do not certify a finite limit.
    pub fn participation_limit(&self) -> Option<f64> {
        let beta = self.law.binding;
        if beta <= 0. || beta >= 1. {
            return None;
        }
        let balance = self.balance();
        let spin = balance.spin.abs();
        if balance.energy() >= spin {
            return None;
        }
        let ratio = balance.energy() / spin;
        // With I=∫s and m=∫s²/I, Cauchy-Schwarz gives
        // 2E ≥ Q²/I + I(1−β+β(m−1)²). Bound I from above and m below.
        let deficit = (1. - ratio) * (1. + ratio);
        let discriminant = beta - deficit;
        if discriminant < 0. {
            return None;
        }
        let max_i = spin * (ratio + discriminant.sqrt()) / (1. - beta);
        let min_m = (deficit / beta) / (1. + (discriminant / beta).sqrt());
        let area = max_i / min_m;
        (area.is_finite() && area > 0.).then_some(area)
    }

    pub fn balance(&self) -> Balance {
        self.balance_in(|_, _| true)
    }

    /// Integrate over a region. Each endpoint owns half a link, including
    /// links across a cut. Complementary regions sum to the full balance.
    pub fn balance_in(&self, mut include: impl FnMut(f64, f64) -> bool) -> Balance {
        let mut sum = Balance::default();
        let area = self.h * self.h;
        for (i, (x, y, s)) in self.samples().enumerate() {
            if !include(x, y) {
                continue;
            }
            let r2 = s.amplitude2();
            let local = r2 * (1. + self.law.binding * r2 * (r2 - 2.));
            sum.internal += 0.5 * area * (local + squares(s.p));
            sum.light += 0.5 * area * s.rate * s.rate;
            sum.spin += area * s.spin();
            let [x, y, z, u] = s.elastic(self.law.coupling);
            let [l, r, d, t] = neighbours(i, self.n);
            for (axis, lo, hi) in [(0, l, r), (1, d, t)] {
                let a = self.sites[lo];
                let b = self.sites[hi];
                for neighbour in [a, b] {
                    let [xx, yy, zz, v] = neighbour.elastic(self.law.coupling);
                    sum.internal +=
                        0.25 * self.law.bond_speed.powi(2) * squares([xx - x, yy - y, zz - z]);
                    sum.internal += 0.25
                        * self.law.bond_speed.powi(2)
                        * self.law.cohesion
                        * (r2 - neighbour.amplitude2()).powi(2);
                    sum.light += 0.25 * self.law.light_speed.powi(2) * (v - u).powi(2);
                }
                let projection = s.p[0] * (b.q[0] - a.q[0])
                    + s.p[1] * (b.q[1] - a.q[1])
                    + s.p[2] * (b.q[2] - a.q[2])
                    + s.rate * (b.w - a.w);
                sum.momentum[axis] -= 0.5 * self.h * projection;
            }
        }
        sum
    }
}

fn squares([x, y, z]: [f64; 3]) -> f64 {
    x * x + y * y + z * z
}

fn neighbours(i: usize, n: usize) -> [usize; 4] {
    let col = i % n;
    [
        if col == 0 { i + n - 1 } else { i - 1 },
        if col + 1 == n { i + 1 - n } else { i + 1 },
        if i < n { i + n * (n - 1) } else { i - n },
        if i >= n * (n - 1) {
            i - n * (n - 1)
        } else {
            i + n
        },
    ]
}

fn validate_mesh(side: usize, spacing: f64, law: Law) -> Result<()> {
    if side < 3
        || !(1e-12..=1e12).contains(&spacing)
        || !(1e-12..=1e12).contains(&law.light_speed)
        || !(1e-12..=1e12).contains(&law.bond_speed)
        || !(0.0..=1.0).contains(&law.binding)
        || !(0.0..=1e12).contains(&law.cohesion)
        || !(-1e12..=1e12).contains(&law.coupling)
    {
        return Err("invalid lattice or constitutive coefficients");
    }
    Ok(())
}

// The volume and the sheet use one and the same local energy. Only
// neighbour addressing, cell measure and the stability bound depend on D.
fn integrate<const D: usize>(
    sites: &mut Vec<Site>,
    next: &mut Vec<Site>,
    mid: &mut [[f64; 4]],
    law: Law,
    h: f64,
    dt: f64,
    stencil: impl Fn(usize) -> [[usize; 2]; D],
) -> Result<()> {
    let b2 = law.bond_speed.powi(2) / h.powi(2);
    let c2 = law.light_speed.powi(2) / h.powi(2);
    let g = law.coupling;
    let limit = 4. * D as f64;
    if !(dt > 0. && dt * dt * (1. + limit * b2).max(limit * c2) < 4.) {
        return Err("invalid or unstable time step");
    }
    for (dest, &s) in mid.iter_mut().zip(sites.iter()) {
        let mut half = s;
        half.drift(0.5 * dt);
        *dest = half.elastic(g);
    }
    for (i, dest) in next.iter_mut().enumerate() {
        let pairs = stencil(i);
        let [x, y, z, _] = mid[i];
        let lap = |k: usize| {
            let mut sum = 0.;
            for [l, r] in pairs {
                sum += mid[l][k] + mid[r][k];
            }
            sum - (2 * D) as f64 * mid[i][k]
        };
        let plane = x * x + y * y;
        let s = plane + z * z;
        let mut restoring = 1. + law.binding * s * (3. * s - 4.);
        if law.cohesion > 0. {
            let size = |j: usize| {
                let [a, b, c, _] = mid[j];
                squares([a, b, c])
            };
            let mut sum = 0.;
            for [l, r] in pairs {
                sum += size(l) + size(r);
            }
            let lap_s = sum - (2 * D) as f64 * s;
            restoring -= 2. * law.cohesion * b2 * lap_s;
        }
        let force = c2 * lap(3);
        // Negative gradient of V + b² (|∇q|² + χ |∇s|²)/2 + c² |∇u|²/2.
        let radial = restoring + 2. * g * z * force;
        let impulse = [
            dt * (b2 * lap(0) - radial * x),
            dt * (b2 * lap(1) - radial * y),
            dt * (b2 * lap(2) - restoring * z - g * plane * force),
            dt * force,
        ];
        *dest = sites[i];
        dest.drift(0.5 * dt);
        dest.accelerate(impulse);
        dest.drift(0.5 * dt);
        if !dest.valid() {
            return Err("divergent lattice step");
        }
    }
    std::mem::swap(next, sites);
    Ok(())
}
