#![forbid(unsafe_code)]
//! Temper. Two bidirectional arms and three equal-and-opposite pairs.
//! There is no integration clock, threshold or event flag inside a head.
pub mod balance;
pub mod bench;
pub mod cases;
mod contact;
pub mod controls;
pub mod predecessor;
pub mod pulse;
pub use aether_lamella::{Launch, MARK};
pub use contact::{Exchange, Head, Material};

pub type Result<T> = std::result::Result<T, &'static str>;
pub const A: usize = 0;
pub const B: usize = 1;
pub const C: usize = 2;
const WEIGHTS: [f64; 3] = [0.5, -1., -0.5];

#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub materials: [Material; 3],
    pub heads: [Head; 3],
    pub z: f64,
    /// Flight times in units of 1/64. One cell per update.
    pub lengths: [usize; 2],
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            materials: [Material::default(); 3],
            heads: [Head::default(); 3],
            z: 2.,
            lengths: [256; 2],
        }
    }
}

#[derive(Clone, Debug)]
struct Arm {
    cells: Vec<[f64; 2]>,
    next: usize,
}
impl Arm {
    fn new(n: usize) -> Self {
        Self {
            cells: vec![[0.; 2]; n],
            next: 0,
        }
    }
    fn here(&self) -> [f64; 2] {
        self.cells[self.next]
    }
    fn push(&mut self, a: [f64; 2]) {
        self.cells[self.next] = a;
        self.next = (self.next + 1) % self.cells.len()
    }
}
#[derive(Clone, Debug)]
pub struct Chamber {
    ports: Ports,
    arms: [Arm; 2],
}
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// At A, from A at B, from C at B, at C. Likewise for departures.
    pub incoming: [f64; 4],
    pub outgoing: [f64; 4],
    pub paid: [Exchange; 3],
}
#[derive(Clone, Copy, Debug)]
pub struct Totals {
    pub mechanical: f64,
    pub heat: f64,
    pub lines: f64,
    pub invariant: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    pub centre: [f64; 3],
    pub offset_centre: [f64; 3],
    pub y_radius: [f64; 3],
    pub offset_radius: [f64; 3],
    pub floor: f64,
}
/// Three contacts with the original port impedances, independent of
/// the medium between them. The caller returns four incident waves
/// in the order used by Step and accounts for the line energy.
#[derive(Clone, Copy, Debug)]
pub struct Ports {
    h: f64,
    z: f64,
    materials: [Material; 3],
    heads: [Head; 3],
}
impl Ports {
    pub fn new(setup: Setup, q: usize) -> Result<Self> {
        let h = 1. / aether_lamella::rate(q)? as f64;
        if !(1e-6..=1024.).contains(&setup.z)
            || !setup.lengths.iter().all(|l| (1..=4096).contains(l))
        {
            return Err("invalid line");
        }
        for (m, x) in setup.materials.into_iter().zip(setup.heads) {
            m.validate()?;
            if !x.finite()
                || !x.mechanical(m).is_finite()
                || !x.heat().is_finite()
                || (m.shear * x.e).abs() > m.law(x).1
            {
                return Err("invalid initial head");
            }
        }
        Ok(Self {
            h,
            z: setup.z,
            materials: setup.materials,
            heads: setup.heads,
        })
    }
    pub fn heads(&self) -> [Head; 3] {
        self.heads
    }
    pub fn materials(&self) -> [Material; 3] {
        self.materials
    }
    pub fn h(&self) -> f64 {
        self.h
    }
    /// Boundary for a medium that conducts heat between ports. Each
    /// pair contains skin and backing energy. The caller pays the change.
    /// As after local heating, the next solve uses the new force limit.
    pub fn set_thermal_energy(&mut self, heat: [[f64; 2]; 3]) -> Result<()> {
        if !heat
            .iter()
            .all(|&[skin, body]| skin >= 0. && body >= 0. && (skin + body).is_finite())
        {
            return Err("invalid head heat");
        }
        for (x, [skin, body]) in self.heads.iter_mut().zip(heat) {
            x.skin = skin;
            x.body = body;
        }
        Ok(())
    }
    /// Same arrest as the original full chamber control.
    pub fn arrest_a(&mut self) {
        self.materials[A].rate = 0.;
    }
    pub fn meet(&mut self, [ba, ab, cb, bc]: [f64; 4]) -> Result<Step> {
        let x = self.heads;
        let z = self.z;
        let (a, pa) = self.materials[A].solve(x[A], self.h, 2. * z * ba, z * 0.5)?;
        let (b, pb) = self.materials[B].solve(x[B], self.h, 2. * z * (ab - cb), z)?;
        let (c, pc) = self.materials[C].solve(x[C], self.h, 2. * z * bc, z * 0.5)?;
        let out = [
            a.v * 0.5 - ba,
            cb + b.v * 0.5,
            ab - b.v * 0.5,
            c.v * 0.5 - bc,
        ];
        self.heads = [a, b, c];
        Ok(Step {
            incoming: [ba, ab, cb, bc],
            outgoing: out,
            paid: [pa, pb, pc],
        })
    }
}

impl Chamber {
    pub fn new(setup: Setup, q: usize) -> Result<Self> {
        Ok(Self {
            ports: Ports::new(setup, q)?,
            arms: setup.lengths.map(|l| Arm::new(q * l)),
        })
    }
    pub fn heads(&self) -> [Head; 3] {
        self.ports.heads
    }
    pub fn materials(&self) -> [Material; 3] {
        self.ports.materials
    }
    pub fn h(&self) -> f64 {
        self.ports.h
    }
    pub fn delay(&self) -> [usize; 2] {
        self.arms.each_ref().map(|a| a.cells.len())
    }

    /// Laboratory counterfactual. The clone preserves even in-flight waves.
    /// This changes no position, energy, force cap, or present temperature.
    pub fn arrest_a(&self) -> Self {
        let mut twin = self.clone();
        twin.ports.arrest_a();
        twin
    }
    pub fn advance(&mut self) -> Result<Step> {
        let [ab, ba] = self.arms[0].here();
        let [cb, bc] = self.arms[1].here();
        let step = self.ports.meet([ba, ab, cb, bc])?;
        let out = step.outgoing;
        self.arms[0].push([out[0], out[1]]);
        self.arms[1].push([out[3], out[2]]);
        Ok(step)
    }
    pub fn total(&self) -> Totals {
        let mut square = 0.;
        let mut sum = 0.;
        for (arm, sign) in self.arms.iter().zip([1., -1.]) {
            for &[a, b] in &arm.cells {
                square += a * a + b * b;
                sum += sign * (a - b);
            }
        }
        let lines = 2. * self.ports.h * self.ports.z * square;
        let mut invariant = self.ports.h * sum;
        let mut mechanical = lines;
        let mut heat = 0.;
        for ((x, m), w) in self
            .ports
            .heads
            .into_iter()
            .zip(self.ports.materials)
            .zip(WEIGHTS)
        {
            mechanical += x.mechanical(m);
            heat += x.heat();
            invariant -= w * x.y;
        }
        Totals {
            mechanical,
            heat,
            lines,
            invariant,
        }
    }
    /// A sufficient test in a *different* material with no flow at A.
    /// Use a balanced reference with the same offset and no waves.
    /// A free elastic step contracts the relative budget. If even that
    /// step cannot reach the lowest affordable cap, it is the actual step.
    pub fn held_a(&self) -> Option<Budget> {
        let m = self.ports.materials[A];
        if m.rate != 0. || self.ports.materials.iter().any(|z| z.spring == 0.) {
            return None;
        }
        let force = -self.ports.heads[A].offset() / (m.spring.recip() + m.shear.recip());
        let mut centre = [0.; 3];
        centre[A] = -force / m.spring;
        let mut shifted = self.ports.heads[A];
        shifted.y -= centre[A];
        shifted.e -= force / m.shear;
        let t = self.total();
        let gap = shifted.mechanical(m)
            + t.lines
            + self.ports.heads[B].mechanical(self.ports.materials[B])
            + self.ports.heads[C].mechanical(self.ports.materials[C])
            + 1e-9 * (1. + t.mechanical);
        // Mixing is a convex average of the two temperatures. Bound their
        // future maximum even if the whole free budget becomes local heat.
        let a = self.ports.heads[A];
        let hot = (a.skin / m.capacity).max(a.body / m.backing) + gap / m.capacity.min(m.backing);
        let weakest = m.limit / (1. + m.weaker * hot / (1. + hot));
        if force.abs() + (2. * m.shear * gap).sqrt() >= weakest {
            return None;
        }
        let mut bound = self.enclose(
            centre,
            2. * gap,
            0.5 * force * force * (m.spring.recip() + m.shear.recip()),
        );
        bound.offset_centre[A] = self.ports.heads[A].offset();
        bound.offset_radius[A] = 0.;
        Some(bound)
    }
    /// Future enclosure after subtracting the minimum mechanical
    /// energy at fixed integrated line displacement. No dry-slip price
    /// is charged to sub-yield travel. See docs/temper/BUDGET.md.
    pub fn budget(&self) -> Option<Budget> {
        let total = self.total();
        let mut d = self.delay().iter().sum::<usize>() as f64 * self.ports.h / (2. * self.ports.z);
        for (w, m) in WEIGHTS.into_iter().zip(self.ports.materials) {
            if m.spring == 0. {
                return None;
            }
            d += w * w / m.spring;
        }
        let floor = 0.5 * total.invariant.powi(2) / d;
        let centre = std::array::from_fn(|i| {
            -WEIGHTS[i] * total.invariant / (d * self.ports.materials[i].spring)
        });
        let twice = 2. * ((total.mechanical - floor).max(0.) + 1e-9 * (1. + total.mechanical));
        Some(self.enclose(centre, twice, floor))
    }
    /// Static limit at this fixed mesh in real arithmetic. A frozen
    /// end needs a separate certificate that its offset cannot change.
    /// A limiting value on a band edge does not settle membership.
    pub fn limit(&self) -> Option<[f64; 3]> {
        if self
            .ports
            .materials
            .iter()
            .any(|m| m.drag == 0. || m.spring == 0.)
            || self.ports.materials[B].rate == 0.
            || self.ports.materials[C].rate == 0.
        {
            return None;
        }
        if self.ports.materials[A].rate > 0. {
            return self.budget().map(|z| z.centre);
        }
        let p = self.held_a()?.offset_centre[A];
        let m = self.ports.materials[A];
        let mut k = self.ports.materials.map(|a| a.spring);
        k[A] += m.shear;
        let shift = [m.shear * p / k[A], 0., 0.];
        let mut d = self.delay().iter().sum::<usize>() as f64 * self.ports.h / (2. * self.ports.z);
        for (w, s) in WEIGHTS.into_iter().zip(k) {
            d += w * w / s;
        }
        let lambda = (self.total().invariant + 0.5 * shift[A]) / d;
        Some(std::array::from_fn(|i| {
            shift[i] - WEIGHTS[i] * lambda / k[i]
        }))
    }
    fn enclose(&self, centre: [f64; 3], twice: f64, floor: f64) -> Budget {
        let y_radius = self.ports.materials.map(|m| (twice / m.spring).sqrt());
        let offset_radius = self
            .ports
            .materials
            .map(|m| (twice * (m.spring.recip() + m.shear.recip())).sqrt());
        Budget {
            centre,
            offset_centre: centre,
            y_radius,
            offset_radius,
            floor,
        }
    }
}
