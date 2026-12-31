#![forbid(unsafe_code)]
//! Murmur. A transverse line carries its own thermal degrees of freedom.
//! Every bond can push back. Work and decisions are counted only in the lab.
//!
//! Coordinates come in pairs (spring extension times sqrt(stiffness),
//! transverse speed times sqrt(mass)). The spring of a child belongs to
//! that child. B is the only vertex with a spring to the fixed bench.
pub mod lab;
pub mod output;
pub mod shell;

use std::ops::Range;

pub const A: usize = 0;
pub const B: usize = 4;
pub const C: usize = 8;
pub const LOAD: usize = 9;
pub const N: usize = 9;
pub const HAND: usize = 2 * B;
pub const TIP: usize = 2 * LOAD;
pub const BANK: [usize; N] = [72, 1, 1, 1, 72, 1, 1, 1, 72];

/// All energy-bearing coordinates. No clock or history fields.
#[derive(Clone, Debug, PartialEq)]
pub struct State(Vec<f64>);
impl State {
    pub fn values(&self) -> &[f64] {
        &self.0
    }
    pub fn energy(&self) -> f64 {
        energy(&self.0)
    }
    pub fn extension(&self, site: usize) -> f64 {
        self.0[2 * site]
    }
    pub fn momentum(&self, site: usize) -> f64 {
        self.0[2 * site + 1]
    }
    pub fn reverse(&mut self) {
        for p in self.0.iter_mut().skip(1).step_by(2) {
            *p = -*p;
        }
    }
}
pub fn energy(z: &[f64]) -> f64 {
    0.5 * z.iter().map(|x| x * x).sum::<f64>()
}

#[derive(Clone, Copy, Debug)]
pub struct Material {
    /// Optional mass and stiffness of a free probe suspended from B.
    pub load: Option<(f64, f64)>,
    pub right_mass: f64,
    pub branch_mass: f64,
    pub branch_stiffness: f64,
    pub depth: [usize; N],
}
impl Default for Material {
    fn default() -> Self {
        Self {
            load: Some((1., 1.)),
            right_mass: 1.,
            branch_mass: 0.25,
            branch_stiffness: 4.,
            depth: BANK,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Vertex {
    parent: Option<usize>,
    mass: f64,
    stiffness: f64,
    odd: bool,
}

/// The exact flow of one mass against all its incident springs. In one
/// colour no second mass can write to any of these spring coordinates.
#[derive(Debug)]
struct Turn {
    p: usize,
    axes: Vec<(usize, f64)>,
    sin: f64,
    minus_one: f64,
    root_k: f64,
}
impl Turn {
    fn new(i: usize, vertices: &[Vertex], child: &[usize], dt: f64) -> Self {
        let mut axes = Vec::with_capacity(1 + child.len());
        let parent = vertices[i];
        axes.push((2 * i, -parent.stiffness.sqrt()));
        for &j in child {
            axes.push((2 * j, vertices[j].stiffness.sqrt()));
        }
        let norm = axes.iter().map(|(_, v)| v * v).sum::<f64>().sqrt();
        for (_, v) in &mut axes {
            *v /= norm;
        }
        let angle = dt * norm / parent.mass.sqrt();
        Self {
            p: 2 * i + 1,
            axes,
            root_k: norm,
            sin: angle.sin(),
            minus_one: -2. * (0.5 * angle).sin().powi(2),
        }
    }

    #[inline]
    fn apply(&self, z: &mut [f64], dir: f64) {
        let p = z[self.p];
        let mut r = 0.;
        for &(i, u) in &self.axes {
            r += u * z[i];
        }
        let s = dir * self.sin;
        z[self.p] += self.minus_one * p + s * r;
        let shift = self.minus_one * r - s * p;
        for &(i, u) in &self.axes {
            z[i] += u * shift;
        }
    }
}

#[derive(Debug)]
pub struct Chamber {
    half: Vec<Turn>,
    whole: Vec<Turn>,
    first: usize,
    banks: [Range<usize>; N],
    size: usize,
    rate: usize,
    material: Material,
}
impl Chamber {
    /// `rate` is the number of steps per unit of bench time. Set
    /// `other_first` to exchange the two colours in the splitting.
    pub fn new(material: Material, rate: usize, other_first: bool) -> Result<Self, &'static str> {
        let valid = |x| (1e-4..=1e4).contains(&x);
        if !(1..=65536).contains(&rate)
            || !valid(material.right_mass)
            || !valid(material.branch_mass)
            || !valid(material.branch_stiffness)
            || material.load.is_some_and(|(m, k)| !(valid(m) && valid(k)))
            || material.depth.iter().any(|&d| d > 4096)
        {
            return Err("invalid material or integration rate");
        }
        let mut vertices = Vec::new();
        for i in 0..N {
            let d = i.abs_diff(B);
            vertices.push(Vertex {
                parent: match i {
                    B => None,
                    0..=3 => Some(i + 1),
                    _ => Some(i - 1),
                },
                mass: match i {
                    B => 8.,
                    C => material.right_mass,
                    _ => 1.,
                },
                stiffness: match d {
                    0 => 1.,
                    1 | 4 => 8., // half a section
                    _ => 4.,
                },
                odd: d % 2 == 1,
            });
        }
        if let Some((mass, stiffness)) = material.load {
            vertices.push(Vertex {
                parent: Some(B),
                mass,
                stiffness,
                odd: true,
            });
        }
        let first = 2 * vertices.len();
        let banks = std::array::from_fn(|i| {
            let start = 2 * vertices.len();
            let mut up = i;
            for _ in 0..material.depth[i] {
                let odd = !vertices[up].odd;
                vertices.push(Vertex {
                    parent: Some(up),
                    mass: material.branch_mass,
                    stiffness: material.branch_stiffness,
                    odd,
                });
                up = vertices.len() - 1;
            }
            start..2 * vertices.len()
        });
        let mut branches = vec![vec![]; vertices.len()];
        for (j, v) in vertices.iter().enumerate() {
            if let Some(i) = v.parent {
                branches[i].push(j);
            }
        }
        let mut half = vec![];
        let mut whole = vec![];
        let h = 1. / rate as f64;
        for (i, v) in vertices.iter().enumerate() {
            if v.odd == other_first {
                half.push(Turn::new(i, &vertices, &branches[i], 0.5 * h));
            } else {
                whole.push(Turn::new(i, &vertices, &branches[i], h));
            }
        }
        Ok(Self {
            half,
            whole,
            first,
            banks,
            size: 2 * vertices.len(),
            rate,
            material,
        })
    }
    pub fn material(&self) -> Material {
        self.material
    }
    pub fn rate(&self) -> usize {
        self.rate
    }
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn visible(&self) -> Range<usize> {
        0..self.first
    }
    pub fn hidden(&self) -> Range<usize> {
        self.first..self.size
    }
    pub fn bank(&self, i: usize) -> Range<usize> {
        self.banks[i].clone()
    }
    pub fn blank(&self) -> State {
        State(vec![0.; self.size])
    }
    pub fn state(&self, z: Vec<f64>) -> Result<State, &'static str> {
        if z.len() != self.size || !energy(&z).is_finite() || energy(&z) > 1e50 {
            return Err("invalid energy coordinates");
        }
        Ok(State(z))
    }
    pub fn step(&self, x: &mut State) {
        self.evolve(x, 1.);
    }
    /// Transpose of the step. For a laboratory response calculation or reversal test.
    pub fn back(&self, x: &mut State) {
        self.evolve(x, -1.);
    }
    fn evolve(&self, x: &mut State, dir: f64) {
        assert_eq!(x.0.len(), self.size);
        for pass in [&self.half, &self.whole, &self.half] {
            for turn in pass {
                turn.apply(&mut x.0, dir);
            }
        }
    }
}
