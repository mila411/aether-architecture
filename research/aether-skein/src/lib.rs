#![forbid(unsafe_code)]
//! Skein. The contact equations are those of Temper. Here the two
//! counter-propagating components also interact inside each road.
//! Positions, thermal energy and travelling motions are local.
//! No initial signs, duration or reading are stored in the chamber.
pub mod hold;
pub mod joint;
pub mod lab;
mod path;
pub mod press;
pub mod probe;
pub mod sight;
pub use aether_temper::{
    balance,
    bench::{band, optical, Mark},
    cases, Exchange, Head, Material, Ports, Result, Setup, Step, A, B, C,
};
use path::Road;
pub use path::{Coupon, Fibre, Passage, Section};

#[derive(Clone, Debug)]
pub struct Chamber {
    ports: Ports,
    z: f64,
    roads: [Road; 2],
}
#[derive(Clone, Copy, Debug)]
pub struct Update {
    pub ports: Step,
    pub roads: [Passage; 2],
}
impl Update {
    pub fn loss(self) -> f64 {
        self.ports.paid.iter().map(|x| x.loss).sum()
    }
    pub fn drift(self) -> f64 {
        let [a, c] = self.roads;
        c.flow - a.flow + a.geometry - c.geometry
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Totals {
    pub mechanical: f64,
    pub contact_heat: f64,
    pub path_heat: [f64; 2],
    pub travelling: [f64; 2],
    /// Temper's old integrated strain. Here it can change.
    pub charge: f64,
}
impl Totals {
    pub fn energy(self) -> f64 {
        self.mechanical + self.contact_heat + self.path_heat[0] + self.path_heat[1]
    }
}
impl Chamber {
    pub fn new(setup: Setup, q: usize, fibres: [Fibre; 2]) -> Result<Self> {
        let ports = Ports::new(setup, q)?;
        let [l, r] = setup.lengths;
        let h = ports.h();
        Ok(Self {
            ports,
            z: setup.z,
            roads: [
                Road::new(l * q, fibres[0], h)?,
                Road::new(r * q, fibres[1], h)?,
            ],
        })
    }
    pub fn h(&self) -> f64 {
        self.ports.h()
    }
    pub fn heads(&self) -> [Head; 3] {
        self.ports.heads()
    }
    pub fn materials(&self) -> [Material; 3] {
        self.ports.materials()
    }
    pub fn fibre(&self) -> [Fibre; 2] {
        self.roads.each_ref().map(|a| a.fibre)
    }
    pub fn sections(&self) -> [&[Section]; 2] {
        self.roads.each_ref().map(|a| a.sections.as_slice())
    }
    /// Conductive boundary. Ports take energies, sections take energy
    /// per reference length. Replace the entire thermal field together.
    /// No mechanical state is reset. Accounting belongs to the caller.
    pub fn set_thermal_energy(&mut self, heads: [[f64; 2]; 3], density: [&[f64]; 2]) -> Result<()> {
        for (road, values) in self.roads.iter().zip(density) {
            if values.len() != road.sections.len()
                || !values.iter().all(|&t| t >= 0. && t.is_finite())
            {
                return Err("invalid road heat");
            }
        }
        self.ports.set_thermal_energy(heads)?;
        for (road, values) in self.roads.iter_mut().zip(density) {
            for (section, &t) in road.sections.iter_mut().zip(values) {
                section.heat = t;
            }
        }
        Ok(())
    }
    pub fn arrest_a(&self) -> Self {
        let mut copy = self.clone();
        copy.ports.arrest_a();
        copy
    }
    pub fn advance(&mut self) -> Result<Update> {
        let [ba, ab] = self.roads[0].arriving();
        let [bc, cb] = self.roads[1].arriving();
        let ports = self.ports.meet([ba, ab, cb, bc])?;
        let [a, l, r, c] = ports.outgoing;
        let h = self.h();
        let roads = [
            self.roads[0].advance([a, l], h, self.z),
            self.roads[1].advance([c, r], h, self.z),
        ];
        if !roads.iter().all(|p| {
            p.heat >= 0.
                && p.heat.is_finite()
                && p.flow.is_finite()
                && p.geometry.is_finite()
                && p.extension.is_finite()
        }) {
            return Err("nonfinite or active road");
        }
        Ok(Update { ports, roads })
    }
    pub fn total(&self) -> Totals {
        let mut t = Totals {
            mechanical: 0.,
            contact_heat: 0.,
            path_heat: [0.; 2],
            travelling: [0.; 2],
            charge: 0.,
        };
        let h = self.h();
        for (i, line) in self.sections().iter().enumerate() {
            let sign = if i == 0 { 1. } else { -1. };
            for x in *line {
                t.travelling[i] += x.mechanical(h, self.z);
                t.path_heat[i] += 2. * h * x.heat;
                t.charge += sign * x.signed(h);
            }
            t.mechanical += t.travelling[i];
        }
        for ((x, m), w) in self
            .heads()
            .into_iter()
            .zip(self.materials())
            .zip([0.5, -1., -0.5])
        {
            t.mechanical += x.mechanical(m);
            t.contact_heat += x.heat();
            t.charge -= w * x.y;
        }
        t
    }

    /// Sufficient bound on every future hand and offset magnitude
    /// without another preparation. No integrated-strain floor assumed.
    pub fn radius(&self) -> [f64; 3] {
        let e = self.total().mechanical;
        self.materials()
            .map(|m| (2. * (e + 1e-10 * (1. + e)) * (m.spring.recip() + m.shear.recip())).sqrt())
    }
}
