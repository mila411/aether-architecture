//! Two distinct charged preparations. No target or controller is
//! present once the prepared chambers are returned to the caller.
use crate::{Chamber, Fibre, Head, Result, Setup, B};

pub const PROBE: f64 = 5.4375;

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// Difference of the incident components, in force units.
    pub drive: f64,
    /// Observable if the contact deformation can also be read and
    /// the contact stayed below the cap throughout this step.
    pub rate: Option<f64>,
}

/// Reconstruct the input force with the *current* elasticity visible.
/// The observer is granted both local states, calibration and step size.
pub fn reconstruct(w: &Chamber, before: Head, slid: bool) -> Reading {
    let x = w.heads()[B];
    let m = w.materials()[B];
    let h = w.h();
    let drive = m.mass * (x.v - before.v) / h
        + (w.z + m.drag) * x.v
        + m.spring * (before.y + 0.5 * h * x.v)
        + m.shear * x.e;
    let rate = if slid || x.e == 0. {
        None
    } else {
        Some((before.e + h * x.v - x.e) / (h * x.e))
    };
    Reading { drive, rate }
}

/// All worlds have the same initial B temperature and velocity.
/// A cold-rate left arm has no length feedback. The right arm starts
/// warm. Changing sensitivity does not change its initial energy.
pub fn prepared(q: usize, soften: bool, swell: f64, speed: f64) -> Result<Chamber> {
    let mut s = Setup {
        lengths: [192; 2],
        ..Setup::default()
    };
    s.heads[B] = Head {
        v: speed,
        skin: 2.,
        ..Head::default()
    };
    if !soften {
        s.materials[B].faster = 0.;
    }
    let mut w = Chamber::new(
        s,
        q,
        [
            Fibre::fixed_rate(),
            Fibre {
                swell,
                ..Fibre::default()
            },
        ],
    )?;
    for x in &mut w.roads[1].sections {
        x.heat = 1.;
    }
    Ok(w)
}

pub struct Pair {
    pub skin: Chamber,
    pub length: Chamber,
    pub prepared_energy: f64,
}

impl Pair {
    /// Match the total cost by putting the other packet's energy
    /// into A's velocity. A's first departure cannot reach B in the
    /// window. Do this on the initial conditions, before advancing.
    pub fn equal_cost(mut self) -> Result<Self> {
        let (mut s, q) = self.skin.settings();
        let i = crate::A;
        if s.heads[i] != Head::default() {
            return Err("A is no longer at rest");
        }
        s.heads[i].v = (2. * self.prepared_energy / s.materials[i].mass).sqrt();
        self.skin.ports = crate::Ports::new(s, q)?;
        Ok(self)
    }
    /// Same unobserved incident packet but no change in travel.
    pub fn fixed_travel(&self) -> Chamber {
        let mut w = self.length.clone();
        w.roads[1].fibre.swell = 0.;
        w
    }
}

/// Generate two *initial conditions* with equal future hand readings
/// over a finite window. The extra motion is a real one-way packet on
/// A's arm. The arm is lossy, with linear, constant mobility. Its
/// earliest reflected contribution from A is outside this window.
pub fn matched(q: usize, n: usize, swell: f64, speed: f64) -> Result<Pair> {
    let skin = prepared(q, true, 0., speed)?;
    let mut length = prepared(q, false, swell, speed)?;
    if n == 0 || n > 2 * length.sections()[0].len() || n > 4096 {
        return Err("use a nonempty prefix no longer than the left flight and 4096 steps");
    }
    let mut base = skin.clone();
    let mut aux = length.clone();
    let h = length.h();
    let z = length.z;
    let m = length.materials()[B];
    let mut missing = Vec::with_capacity(n);
    // Find the incident difference that would make the slower pad
    // execute the target motion. The right arm and all replies see
    // this difference too. They must be advanced in the same solve.
    for _ in 0..n {
        let step = base.advance()?;
        let b = base.heads()[B];
        let other = aux.heads()[B];
        let e = (other.e + h * b.v) / (1. + h * m.rate);
        let [_, ab, cb, _] = step.ports.incoming;
        let needed = ab - cb + m.shear * (e - b.e) / (2. * z);
        let [ba, from_left] = aux.roads[0].arriving();
        let [bc, from_right] = aux.roads[1].arriving();
        let wanted = needed + from_right;
        missing.push(wanted - from_left);
        let trial = aux.ports.meet([ba, wanted, from_right, bc])?;
        if trial.paid[B].slide != 0. || step.ports.paid[B].slide != 0. {
            return Err("the linear contact comparison needs a lower speed");
        }
        let [a, l, r, c] = trial.outgoing;
        aux.roads[0].advance([a, l], h, z);
        aux.roads[1].advance([c, r], h, z);
    }

    let extra = packet(&missing, h * length.roads[0].fibre.rate)?;
    let road = &mut length.roads[0].sections;
    for (x, values) in road.iter_mut().rev().zip(extra.chunks(2)) {
        x.out[0] = values[0];
        x.inside[0] = *values.get(1).unwrap_or(&0.);
    }
    let prepared_energy = 2. * h * z * extra.iter().map(|v| v * v).sum::<f64>();
    Ok(Pair {
        skin,
        length,
        prepared_energy,
    })
}

/// Row k of the free left-arm response, evaluated by transposing a
/// single linear stream. The outputs toward B have a nearer slot
/// and a second slot on the same section. Pivot j is (1+x)^(-j)
/// for either slot at distance j from B.
fn packet(residual: &[f64], x: f64) -> Result<Vec<f64>> {
    let m = residual.len().div_ceil(2);
    let mut row = vec![[0.; 4]; m];
    let mut next = row.clone();
    let mut weights = Vec::with_capacity(residual.len());
    let reflect = x / (1. + x);
    let transmit = 1. - reflect;
    row[0][0] = 1.;
    for (t, &value) in residual.iter().enumerate() {
        let sum = weights
            .iter()
            .enumerate()
            .map(|(i, v)| row[i / 2][i % 2] * v)
            .sum::<f64>();
        let coeff = (value - sum) / row[t / 2][t % 2];
        if !coeff.is_finite() {
            return Err("singular preparation");
        }
        weights.push(coeff);
        next.fill([0.; 4]);
        for (i, &[f, p, g, r]) in row.iter().enumerate() {
            next[i][1] = f;
            next[i][3] = g;
            if i + 1 < m {
                next[i + 1][0] = transmit * p + reflect * r;
            }
            if i > 0 {
                next[i - 1][2] = reflect * p + transmit * r;
            }
        }
        std::mem::swap(&mut row, &mut next);
    }
    Ok(weights)
}
