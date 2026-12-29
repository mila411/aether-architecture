//! Exact unit-speed transport on two periodic skins between local kicks.
//! Velocities and strains fully specify a skin up to rigid translation.
pub use crate::contact::Profile;
use crate::{
    contact::Bend,
    field::{Grid, Sample},
    Result, Sum, C,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Bridge {
    /// Half of the physical width, centred at x=0.
    pub radius: f64,
    pub drag: f64,
    pub yield_speed: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    pub right: Vec<f64>,
    pub left: Vec<f64>,
}

impl Skin {
    fn new(len: usize) -> Self {
        Self {
            right: vec![0.; len],
            left: vec![0.; len],
        }
    }
    fn advance(&mut self) {
        self.right.rotate_right(1);
        self.left.rotate_left(1);
    }
    pub fn velocity(&self, i: usize) -> f64 {
        self.right[i] + self.left[i]
    }
    pub fn slope(&self, i: usize) -> f64 {
        self.left[i] - self.right[i]
    }
    fn impulse(&mut self, i: usize, j: f64) {
        self.right[i] += 0.5 * j;
        self.left[i] += 0.5 * j;
    }
    pub fn balances(&self, h: f64) -> (f64, f64) {
        let mut e = Sum::default();
        let mut p = Sum::default();
        for (&a, &b) in self.right.iter().zip(&self.left) {
            e.add(a * a + b * b);
            p.add(a + b);
        }
        (e.get() * h, p.get() * h)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stores {
    pub front: f64,
    pub back: f64,
    pub trapped: f64,
    pub momentum: f64,
}
impl Stores {
    pub fn energy(self) -> f64 {
        self.front + self.back + self.trapped
    }
}

/// Read-only samples of one complete kick. Work is local energy per
/// unit length on this step alone. No recorder is read by the material.
pub struct Slice<'a> {
    pub emitted: &'a [Sample],
    pub transfer: &'a [f64],
    pub surface: &'a [f64],
    pub push: &'a [f64],
    /// Elastic characteristics on the next section, after propagation.
    pub skins: [&'a Skin; 2],
    /// Optical amplitude at each occupied depth on that section.
    pub bend: &'a [Vec<f64>],
}

/// A single physical state, independent of its preparation or observer.
#[derive(Clone, Debug)]
pub struct Drum {
    grid: Grid,
    bend: Bend,
    front: Skin,
    back: Skin,
    lambda: Vec<f64>,
    yield_speed: f64,
    // Each occupied column has exactly one value per material depth.
    columns: Vec<Vec<f64>>,
    // Scratch filled on each update, never used as initial conditions.
    emitted: Vec<Sample>,
    transfer: Vec<f64>,
    surface: Vec<f64>,
    push: Vec<f64>,
}

impl Drum {
    pub fn new(grid: Grid, profile: Profile, bridge: Bridge) -> Result<Self> {
        if !(bridge.radius >= 0.
            && bridge.radius <= grid.length() / 2.
            && bridge.drag >= 0.
            && bridge.drag.is_finite()
            && bridge.yield_speed >= 0.
            && bridge.yield_speed.is_finite())
        {
            return Err("invalid resistance");
        }
        let n = grid.len_x();
        let h = bridge.drag * grid.h();
        let l = h / (1. + h);
        if l >= 1. {
            return Err("resistance too stiff");
        }
        let lambda: Vec<_> = (0..n)
            .map(|i| {
                if grid.x(i).abs() < bridge.radius {
                    l
                } else {
                    0.
                }
            })
            .collect();
        if bridge.drag > 0. && lambda.iter().all(|&x| x == 0.) {
            return Err("resistance lies between samples");
        }
        Ok(Self {
            grid,
            bend: Bend::new(grid, profile),
            front: Skin::new(n),
            back: Skin::new(n),
            lambda,
            yield_speed: bridge.yield_speed,
            columns: vec![Vec::new(); n],
            emitted: Vec::new(),
            transfer: vec![0.; n],
            surface: vec![0.; n],
            push: vec![0.; n],
        })
    }
    pub fn grid(&self) -> Grid {
        self.grid
    }
    pub fn turn_steps(&self) -> usize {
        self.bend.stages()
    }
    pub fn skins(&self) -> (&Skin, &Skin) {
        (&self.front, &self.back)
    }
    pub fn dark(&self) -> bool {
        self.columns.iter().all(Vec::is_empty)
    }
    pub fn balances(&self) -> Stores {
        let h = self.grid.h();
        let (front, p) = self.front.balances(h);
        let (back, q) = self.back.balances(h);
        let (mut e, mut r) = (Sum::default(), Sum::default());
        for col in &self.columns {
            if !col.is_empty() {
                let (a, b) = self.bend.stores(col);
                e.add(a);
                r.add(b);
            }
        }
        Stores {
            front,
            back,
            trapped: e.get() * h,
            momentum: p + q + r.get() * h,
        }
    }

    /// The field constructor guarantees monotonically increasing site
    /// indices with at most one incident value per site and plane.
    pub(crate) fn step(&mut self, plane: &[Sample]) -> Result<Slice<'_>> {
        self.emitted.clear();
        for &Sample { i, a } in plane {
            let col = &mut self.columns[i];
            if col.is_empty() {
                col.resize(self.bend.stages(), 0.);
            }
            col[0] = a;
        }
        for (i, col) in self.columns.iter_mut().enumerate() {
            let a = self.front.velocity(i);
            let b = self.back.velocity(i);
            if col.is_empty() && self.lambda[i] == 0. {
                self.transfer[i] = 0.;
                self.surface[i] = a;
                self.push[i] = 0.;
                continue;
            }
            let k = self
                .bend
                .strike(col, a, b, self.lambda[i], self.yield_speed)?;
            if k.emitted != 0. {
                self.emitted.push(Sample { i, a: k.emitted });
                if col.iter().all(|u| *u == 0.) {
                    col.clear()
                }
            }
            self.front.impulse(i, k.push - k.bridge);
            self.back.impulse(i, k.bridge);
            self.transfer[i] = k.work;
            self.surface[i] = k.midpoint;
            self.push[i] = k.push;
            if !(k.work >= 0. && k.midpoint.abs() < C && k.bridge.is_finite()) {
                return Err("invalid transfer");
            }
        }
        self.front.advance();
        self.back.advance();
        Ok(Slice {
            emitted: &self.emitted,
            transfer: &self.transfer,
            surface: &self.surface,
            push: &self.push,
            skins: [&self.front, &self.back],
            bend: &self.columns,
        })
    }
}
