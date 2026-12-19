//! Transverse waves in a stationary, z-invariant medium. The only dynamic
//! state is the last two time levels. Each face couples just two neighbours.

use crate::Material;

/// Additive force per unit area during one tick. Sources do not identify
/// a destination. Coincident sources act on the same local inertia.
#[derive(Clone, Copy, Debug)]
pub struct PointForce {
    pub x: usize,
    pub y: usize,
    pub value: f64,
}

/// Passive observation of the current cell, in reference units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub material: Material,
    /// Displacement at the current tick.
    pub displacement: f64,
    /// Velocity at the preceding half tick.
    pub velocity: f64,
}

// Store each spring only once. The east face of one cell is the west face
// of the next, with exactly the same modulus. No interface lookup at run time.
#[derive(Debug)]
struct Cell {
    material: Material,
    east: f64,
    south: f64,
    dt2_over_mass: f64,
}

/// Leapfrog solver of ρ u_tt = div(G grad u) + f on a unit square lattice.
/// Edges are fixed at zero unless the left edge is driven with [Plane::step].
/// Pad the domain to keep boundary echoes out of an open-space experiment.
///
/// ```
/// use aether_optics::{Material, Plane, PointForce};
/// let dense = Material::new(2.25, 1.)?;
/// let mut world = Plane::from_fn(41, 31, |x, y| {
///     if x + y >= 35 { dense } else { Material::REFERENCE }
/// })?;
/// world.advance(&[PointForce { x: 17, y: 14, value: 1. }])?;
/// for _ in 0..5 {
///     world.advance(&[])?; // No active emitter or observer.
/// }
/// let here = world.at(22, 14).unwrap();
/// assert_eq!(here.material, dense);
/// assert!(here.displacement > 0.);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Debug)]
pub struct Plane {
    width: usize,
    height: usize,
    previous: Vec<f64>,
    current: Vec<f64>,
    cells: Option<Vec<Cell>>,
    time_step: f64,
    tick: u64,
}

impl Plane {
    /// Reference c₀ Δt / Δx, below the 2D stability bound 1/√2.
    pub const COURANT: f64 = 2.0 / 3.0;

    /// Uniform reference medium with the original compact five-point stencil.
    pub fn new(width: usize, height: usize) -> Result<Self, &'static str> {
        if width < 3 || height < 3 {
            return Err("need an interior and two edges in both directions");
        }
        let n = width.checked_mul(height).ok_or("plane size overflow")?;
        let allocate = || {
            let mut state = Vec::new();
            state
                .try_reserve_exact(n)
                .map_err(|_| "cannot allocate plane")?;
            state.resize(n, 0.0);
            Ok::<_, &'static str>(state)
        };
        Ok(Self {
            width,
            height,
            previous: allocate()?,
            current: allocate()?,
            cells: None,
            time_step: Self::COURANT,
            tick: 0,
        })
    }

    /// One material per cell in row-major order, including the edges.
    pub fn with_materials(
        width: usize,
        height: usize,
        cells: &[Material],
    ) -> Result<Self, &'static str> {
        if width.checked_mul(height) != Some(cells.len()) {
            return Err("expected width × height materials");
        }
        Self::from_fn(width, height, |x, y| cells[y * width + x])
    }

    /// Specify the resting medium once, in row-major order. A material can
    /// change at every point, including on a sloping or curved interface.
    pub fn from_fn(
        width: usize,
        height: usize,
        mut material: impl FnMut(usize, usize) -> Material,
    ) -> Result<Self, &'static str> {
        let mut plane = Self::new(width, height)?;
        let mut cells = Vec::new();
        cells
            .try_reserve_exact(plane.current.len())
            .map_err(|_| "cannot allocate material grid")?;
        for y in 0..height {
            for x in 0..width {
                cells.push(Cell {
                    material: material(x, y),
                    east: 0.,
                    south: 0.,
                    dt2_over_mass: 0.,
                });
            }
        }
        let mut max_sum = 0_f64;
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let m = cells[i].material;
                if x + 1 < width {
                    cells[i].east = m.face(cells[i + 1].material);
                }
                if y + 1 < height {
                    cells[i].south = m.face(cells[i + width].material);
                }
                if x > 0 && x + 1 < width && y > 0 && y + 1 < height {
                    let g =
                        cells[i - 1].east + cells[i].east + cells[i - width].south + cells[i].south;
                    max_sum = max_sum.max(g / m.density());
                }
            }
        }
        // For S = max(sum of face moduli / local density), the negative
        // spatial operator has spectrum in [0, 2S]. Use Δt² S = 16/9 < 2
        // even at high contrast, where a speed-only bound is insufficient.
        plane.time_step = 2. * Self::COURANT / max_sum.sqrt();
        for cell in &mut cells {
            cell.dt2_over_mass = plane.time_step.powi(2) / cell.material.density();
            if !cell.dt2_over_mass.is_finite() || cell.dt2_over_mass <= 0. {
                return Err("unrepresentable material time step");
            }
        }
        plane.cells = Some(cells);
        Ok(plane)
    }

    /// Δt in units of one cell divided by the reference speed.
    pub fn time_step(&self) -> f64 {
        self.time_step
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn row(&self, y: usize) -> Option<&[f64]> {
        (y < self.height).then(|| &self.current[y * self.width..(y + 1) * self.width])
    }

    fn material(&self, i: usize) -> Material {
        self.cells
            .as_ref()
            .map_or(Material::REFERENCE, |cells| cells[i].material)
    }

    /// Read the local state without registering a receiver or changing the field.
    pub fn at(&self, x: usize, y: usize) -> Option<Motion> {
        let displacement = *self.row(y)?.get(x)?;
        let i = y * self.width + x;
        Some(Motion {
            material: self.material(i),
            displacement,
            velocity: (displacement - self.previous[i]) / self.time_step,
        })
    }

    /// Signed mechanical energy flux from one cell to an adjacent cell
    /// at the previous half tick. Uses the face strain averaged over the
    /// two time levels and the mean velocity of the neighbouring masses.
    pub fn face_flux(&self, from: (usize, usize), to: (usize, usize)) -> Option<f64> {
        let a = self.at(from.0, from.1)?;
        let b = self.at(to.0, to.1)?;
        if from.0.abs_diff(to.0) + from.1.abs_diff(to.1) != 1 {
            return None;
        }
        let previous = |(x, y)| self.previous[y * self.width + x];
        let strain = 0.5 * ((b.displacement - a.displacement) + (previous(to) - previous(from)));
        Some(-a.material.face(b.material) * strain * 0.5 * (a.velocity + b.velocity))
    }

    /// Leapfrog energy at the previous half tick. The product of strains
    /// at successive times is intentional. This discrete invariant is
    /// conserved with zero boundary motion and no applied forces.
    pub fn energy(&self) -> f64 {
        let mut sum = 0.;
        for (i, &u) in self.current.iter().enumerate() {
            let old = self.previous[i];
            let m = self.material(i);
            sum += m.density() * ((u - old) / self.time_step).powi(2);
            let spring = |j: usize| {
                m.face(self.material(j)) * (u - self.current[j]) * (old - self.previous[j])
            };
            if i % self.width + 1 < self.width {
                sum += spring(i + 1);
            }
            if i + self.width < self.current.len() {
                sum += spring(i + self.width);
            }
        }
        0.5 * sum
    }

    /// Advance one tick with zero boundary displacement. Pass an empty
    /// slice after emission. The clock and the medium keep evolving.
    pub fn advance(&mut self, sources: &[PointForce]) -> Result<(), &'static str> {
        for s in sources {
            if s.x == 0 || s.x >= self.width - 1 || s.y == 0 || s.y >= self.height - 1 {
                return Err("a point source must be in the interior");
            }
            if !(self.response(s) * s.value).is_finite() {
                return Err("unrepresentable point force");
            }
        }
        self.evolve(None, sources)
    }

    fn response(&self, source: &PointForce) -> f64 {
        self.cells.as_ref().map_or(Self::COURANT.powi(2), |c| {
            c[source.y * self.width + source.x].dt2_over_mass
        })
    }

    /// Advance one tick with prescribed displacement on x=0 at the new
    /// time, including two zero corners. Other edges stay fixed.
    pub fn step(&mut self, left_edge: &[f64]) -> Result<(), &'static str> {
        if left_edge.len() != self.height
            || left_edge[0] != 0.0
            || left_edge[self.height - 1] != 0.0
            || left_edge.iter().any(|x| !x.is_finite())
        {
            return Err("expected a finite left edge of height samples with zero corners");
        }
        self.evolve(Some(left_edge), &[])
    }

    fn evolve(&mut self, edge: Option<&[f64]>, sources: &[PointForce]) -> Result<(), &'static str> {
        self.tick = self
            .tick
            .checked_add(1)
            .ok_or("simulation clock exhausted")?;
        let w = self.width;
        let c2 = Self::COURANT * Self::COURANT;
        let u = &self.current;
        // All cells read the same old state. Only the second time level
        // can be overwritten, since we never read its neighbours.
        for (y, out) in self
            .previous
            .chunks_exact_mut(w)
            .enumerate()
            .take(self.height - 1)
            .skip(1)
        {
            let above = &u[(y - 1) * w..y * w];
            let row = &u[y * w..(y + 1) * w];
            let below = &u[(y + 1) * w..(y + 2) * w];
            out[0] = edge.map_or(0., |s| s[y]);
            if let Some(cells) = &self.cells {
                let here = &cells[y * w..(y + 1) * w];
                let north = &cells[(y - 1) * w..y * w];
                for x in 1..w - 1 {
                    let u = row[x];
                    let force = here[x - 1].east * (row[x - 1] - u)
                        + here[x].east * (row[x + 1] - u)
                        + north[x].south * (above[x] - u)
                        + here[x].south * (below[x] - u);
                    out[x] = 2. * u - out[x] + here[x].dt2_over_mass * force;
                }
            } else {
                for x in 1..w - 1 {
                    let lap = row[x - 1] + row[x + 1] + above[x] + below[x] - 4.0 * row[x];
                    out[x] = 2.0 * row[x] - out[x] + c2 * lap;
                }
            }
        }
        for s in sources {
            self.previous[s.y * w + s.x] += self.response(s) * s.value;
        }
        std::mem::swap(&mut self.previous, &mut self.current);
        Ok(())
    }
}
