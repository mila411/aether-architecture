//! One-way audit of material transport in an already determined flow.
use super::{modes::MAX, Island, Mode, Motion, Spectrum};
use crate::Result;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
pub(super) struct Velocity {
    pub first: Mode,
    pub second: Mode,
}

impl Velocity {
    pub(super) fn slope(self, density: &Spectrum, diffusion: f64) -> Spectrum {
        let z = &density.z;
        let mut out = density.clone();
        out.z[0] = Mode::default();
        for i in 1..=density.order {
            let m = i as f64;
            let prev = if i == 1 { z[1].conj() } else { z[i - 2] };
            let flux = self.first * z[i - 1] - self.first.conj() * z[i + 1] + self.second * prev
                - self.second.conj() * z[i + 2];
            out.z[i] = flux * (m * 0.5) - z[i] * (diffusion * m * m);
        }
        out
    }
}

/// Four successive mean fields in one completed step. The same flow
/// applies to every part of the distribution. It contains no provenance.
#[derive(Clone, Copy, Debug)]
pub struct Passage {
    stages: [Velocity; 4],
    pub(super) dt: f64,
    pub(super) angle: f64,
    diffusion: f64,
    order: usize,
}

impl Passage {
    pub(super) fn new(
        stages: [Velocity; 4],
        dt: f64,
        angle: f64,
        diffusion: f64,
        order: usize,
    ) -> Self {
        Self {
            stages,
            dt,
            angle,
            diffusion,
            order,
        }
    }
}

/// External Eulerian accounting. The sharp initial mask is projected onto
/// the retained harmonics. Very early point samples can exhibit ringing.
/// Integrals are reported without clipping or renormalising.
#[derive(Clone, Debug)]
pub struct Portion(Spectrum);

/// Moment of the indicator of the arc, with the same normalisation as Z.
fn window(arc: &Island, k: usize) -> Mode {
    if k == 0 {
        return Mode(arc.width() / TAU, 0.);
    }
    let m = k as f64;
    Mode::turn(m * arc.midpoint()) * ((m * arc.width() * 0.5).sin() / (PI * m))
}

fn integral(s: &Spectrum, arc: &Island) -> f64 {
    let mut amount = s.z[0].0 * window(arc, 0).0;
    for k in 1..=s.order {
        amount += 2. * (s.z[k] * window(arc, k).conj()).0;
    }
    amount
}

impl Motion {
    /// The fraction of all activity currently in this aperture.
    pub fn inside(&self, arc: &Island) -> f64 {
        integral(&self.density, arc)
    }

    /// Projection of the activity inside the given arc, for an external
    /// observer. The zeroth moment is the exact integral of the truncation.
    pub fn restrict(&self, arc: &Island) -> Result<Portion> {
        let order = self.order();
        let mut weights = [Mode::default(); 2 * MAX + 1];
        for (k, w) in weights.iter_mut().enumerate().take(2 * order + 1) {
            *w = window(arc, k);
        }
        let mut cut = Spectrum::empty(order)?;
        let z = &self.density.z;
        cut.z[0] = Mode(self.inside(arc), 0.);
        for m in 1..=order {
            let mut sum = z[0] * weights[m];
            for k in 1..=order {
                let w = if k > m {
                    weights[k - m].conj()
                } else {
                    weights[m - k]
                };
                sum = sum + z[k] * w + z[k].conj() * weights[m + k];
            }
            cut.z[m] = sum;
        }
        Ok(Portion(cut))
    }

    /// Take the entire distribution for a superposition check.
    pub fn whole(&self) -> Portion {
        Portion(self.density.clone())
    }
}

impl Portion {
    pub fn total(&self) -> f64 {
        self.0.z[0].0
    }

    pub fn inside(&self, arc: &Island) -> f64 {
        integral(&self.0, arc)
    }

    pub fn intensity(&self, phase: f64) -> f64 {
        self.0.at(phase)
    }

    /// Apply the linear advection and diffusion of a completed step.
    /// No re-evaluation of the velocity from this diagnostic is allowed.
    pub fn follow(&mut self, flow: Passage) -> Result {
        if self.0.order != flow.order {
            return Err("incompatible audit resolution");
        }
        let d = &self.0;
        let [u, v, w, x] = flow.stages;
        let h = flow.dt * 0.5;
        let a = u.slope(d, flow.diffusion);
        let b = v.slope(&d.add(&a, h), flow.diffusion);
        let c = w.slope(&d.add(&b, h), flow.diffusion);
        let e = x.slope(&d.add(&c, flow.dt), flow.diffusion);
        self.0 = d.finish([&a, &b, &c, &e], flow);
        Ok(())
    }
}

/// An unwrapped integral in turns for an independent audit of the
/// current. Its derivative is ρ/(2π). The periodic correction has zero
/// mean, fixing an otherwise arbitrary additive constant.
impl Motion {
    pub fn cumulative(&self, angle: f64) -> f64 {
        let rot = Mode::turn(-angle);
        let mut phase = rot;
        let mut value = angle;
        for m in 1..=self.order() {
            value -= 2. * (self.density.z[m] * phase).1 / m as f64;
            phase = phase * rot;
        }
        value / TAU
    }
}

impl Portion {
    /// Project the push-forward of this measure under φ ↦ φ + shift(φ−axis).
    /// The shift should be smooth and periodic. The caller is responsible
    /// for resolving its variation. Returns the activity-weighted shift in
    /// radians, including the mass factor for a partial distribution.
    pub fn remap(&mut self, axis: f64, shift: impl Fn(f64) -> f64) -> Result<f64> {
        let n = 32 * self.0.order;
        let mut out = Spectrum::empty(self.0.order)?;
        let mut moved = 0.;
        for j in 0..n {
            let x = TAU * j as f64 / n as f64;
            let phi = axis + x;
            let w = self.intensity(phi) / n as f64;
            let delta = shift(x);
            let turn = Mode::turn(phi + delta);
            moved += w * delta;
            let mut a = Mode(w, 0.);
            for z in &mut out.z[..=out.order] {
                *z = *z + a;
                a = a * turn;
            }
        }
        if !moved.is_finite()
            || !out.active().iter().all(|z| z.norm().is_finite())
            || (out.z[0].0 - self.total()).abs() > 1e-12
        {
            return Err("invalid phase push");
        }
        out.z[0] = self.0.z[0];
        self.0 = out;
        Ok(moved)
    }

    /// Raw projection of this measure, including its mass in slot zero.
    pub fn moments(&self) -> Vec<[f64; 2]> {
        self.0.active().iter().map(|&Mode(x, y)| [x, y]).collect()
    }
}
