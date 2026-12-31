//! One collision and one nearest-neighbour stream per mechanical step.
//! Interior populations are represented by T and j, with directional
//! temperatures T+j and T-j. Each has capacity h. A contact stores
//! energies, so its temperature is obtained only after dividing by C.
use crate::{Chamber, Kiln, Result, Section, Update, A, B, C};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    /// The integration defect leaves the chamber as it did in Skein.
    Export,
    /// Counterfactual closure. Charge the same defect to its local backing.
    Return,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transport {
    /// Fraction sent to the adjacent section in one update.
    pub stream: f64,
    /// Rate of relaxation of the directional difference.
    pub scatter: f64,
    /// Conductance of each backing to a zero-temperature environment.
    pub vent: f64,
    pub loss: Loss,
}
impl Default for Transport {
    fn default() -> Self {
        Self {
            stream: 0.5,
            scatter: 1.,
            vent: 0.,
            loss: Loss::Return,
        }
    }
}
impl Transport {
    pub fn pinned() -> Self {
        Self {
            stream: 0.,
            loss: Loss::Export,
            ..Self::default()
        }
    }
    pub(crate) fn validate(self, w: &Chamber) -> Result<()> {
        let h = w.h();
        if !(0.0..=1.).contains(&self.stream)
            || !(0.0..=1e6).contains(&self.scatter)
            || !(0.0..=1e6).contains(&self.vent)
            || !w
                .materials()
                .iter()
                .all(|m| m.capacity >= 2. * h * self.stream)
            || w.fibre().iter().any(|f| f.capacity != 1.)
        {
            return Err("invalid heat transport");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Bath {
    /// Signed heat received by [outer skin, B skin] on each arm.
    pub to_skin: [[f64; 2]; 2],
    pub vented: [f64; 3],
    pub returned: [f64; 3],
}
#[derive(Clone, Copy, Debug)]
pub struct Receipt {
    pub motion: Update,
    pub heat: Bath,
}

/// Extensive quantities for the lab. Nothing here feeds a later update.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ledger {
    pub skin: [f64; 3],
    pub drag: [f64; 3],
    pub conducted: [f64; 3],
    pub defect: [f64; 3],
    pub path: [f64; 2],
    pub dry: [f64; 3],
    pub bath: Bath,
}
impl Ledger {
    pub fn add(&mut self, r: &Receipt) {
        for (i, p) in r.motion.ports.paid.iter().enumerate() {
            self.skin[i] += p.flow_heat + p.dry_heat;
            self.drag[i] += p.drag_heat;
            self.conducted[i] += p.conduction;
            self.defect[i] += p.loss;
            self.dry[i] += p.dry_heat;
            self.bath.vented[i] += r.heat.vented[i];
            self.bath.returned[i] += r.heat.returned[i];
        }
        for i in 0..2 {
            self.path[i] += r.motion.roads[i].heat;
            for k in 0..2 {
                self.bath.to_skin[i][k] += r.heat.to_skin[i][k];
            }
        }
    }
    pub fn generated(self) -> f64 {
        self.path.iter().sum::<f64>()
            + self.skin.iter().sum::<f64>()
            + self.drag.iter().sum::<f64>()
    }
    pub fn exported(self) -> f64 {
        self.defect.iter().sum::<f64>() - self.bath.returned.iter().sum::<f64>()
            + self.bath.vented.iter().sum::<f64>()
    }
}

fn mix(a: f64, b: f64, fraction: f64) -> f64 {
    if fraction == 0.5 {
        0.5 * (a + b)
    } else {
        (1. - fraction) * a + fraction * b
    }
}

/// Upwind stream. 'previous' and the look-ahead are both pre-stream
/// values. No carrier takes a second hop within this update.
fn stream(
    line: &[Section],
    j: &mut [f64],
    out: &mut [f64],
    [end, centre]: [f64; 2],
    fraction: f64,
    relax: f64,
    h: f64,
) -> [f64; 2] {
    let mut previous = end;
    let mut to_end = line[0].heat - relax * j[0];
    let outer = to_end;
    for i in 0..line.len() {
        let next = if i + 1 < line.len() {
            line[i + 1].heat - relax * j[i + 1]
        } else {
            centre
        };
        let to_b = line[i].heat + relax * j[i];
        let plus = mix(to_b, previous, fraction);
        let minus = mix(to_end, next, fraction);
        out[i] = 0.5 * (plus + minus);
        j[i] = 0.5 * (plus - minus);
        previous = to_b;
        to_end = next;
    }
    [
        h * fraction * (outer - end),
        h * fraction * (previous - centre),
    ]
}

impl Kiln {
    pub(crate) fn conduct(&mut self, defect: [f64; 3]) -> Result<Bath> {
        let h = self.h();
        let t = self.transport;
        let relax = 1. / (1. + h * t.scatter);
        let mut bath = Bath::default();
        let m = self.inner.materials();
        let mut head = self.inner.heads().map(|x| [x.skin, x.body]);
        let lines = self.inner.sections();
        // Freeze both centre boundary values before touching either arm.
        let b = head[B][0] / m[B].capacity;
        for (i, end) in [A, C].into_iter().enumerate() {
            let edge = [head[end][0] / m[end].capacity, b];
            let net = stream(
                lines[i],
                &mut self.bias[i],
                &mut self.scratch[i],
                edge,
                t.stream,
                relax,
                h,
            );
            bath.to_skin[i] = net;
            head[end][0] += net[0];
        }
        head[B][0] += bath.to_skin[0][1] + bath.to_skin[1][1];
        for (i, [_, body]) in head.iter_mut().enumerate() {
            if t.loss == Loss::Return {
                bath.returned[i] = defect[i];
                *body += defect[i];
            }
            let g = h * t.vent;
            bath.vented[i] = *body * (g / (m[i].backing + g));
            *body -= bath.vented[i];
        }
        self.inner
            .set_thermal_energy(head, self.scratch.each_ref().map(Vec::as_slice))?;
        Ok(bath)
    }
}
