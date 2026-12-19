//! Does the later signal require the asymmetry inside the earlier
//! emitting region? Intervene once, while there is still just one peak.
use super::*;

pub(super) const CUT: f64 = 5.05;
const POINTS: usize = 2048;

#[derive(Clone, Copy)]
pub(super) enum Keep {
    Entire,
    Even,
    Core,
    Dim,
    Edge,
    EraseCore,
    EraseDim,
}

impl Keep {
    pub(super) const ALL: [Self; 7] = [
        Keep::Entire,
        Keep::Even,
        Keep::Core,
        Keep::Dim,
        Keep::Edge,
        Keep::EraseCore,
        Keep::EraseDim,
    ];
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Entire => "intact",
            Self::Even => "even",
            Self::Core => "core",
            Self::Dim => "dim",
            Self::Edge => "edge",
            Self::EraseCore => "erase_core",
            Self::EraseDim => "erase_dim",
        }
    }
    pub(super) fn weight(self, lo: f64, hi: f64, gate: f64, width: f64) -> f64 {
        let taper = |x: f64| {
            let u = (x / width).clamp(0., 1.);
            u * u * (3. - 2. * u)
        };
        let core = taper(lo - gate);
        let dim = taper(gate - hi);
        match self {
            Self::Entire => 1.,
            Self::Even => 0.,
            Self::Core => core,
            Self::Dim => dim,
            Self::Edge => 1. - core - dim,
            Self::EraseCore => 1. - core,
            Self::EraseDim => 1. - dim,
        }
    }
}

struct Cut {
    field: Motion,
    share: Option<f64>,
    residual: f64,
    leak: f64,
}

// Rotate into the measured frame of Z1. Symmetrise corresponding phases
// about this axis. The mean and every cosine coefficient are unchanged.
// A smooth mask on the odd part is projected back to the retained band.
fn intervene(run: &Run, keep: Keep, width: f64) -> Result<Cut> {
    let f = &run.field;
    let axis = f.mean_phase();
    let mut z = f.moments();
    for (k, v) in z.iter_mut().enumerate() {
        let (s, c) = (k as f64 * axis).sin_cos();
        *v = [c * v[0] + s * v[1], 0.];
    }
    let (mut energy, mut share) = (0., 0.);
    let mut reference = Vec::new();
    for i in 0..POINTS / 2 {
        let angle = TAU * (i as f64 + 0.5) / POINTS as f64;
        let a = f.intensity(axis + angle);
        let b = f.intensity(axis - angle);
        let w = keep.weight(a.min(b), a.max(b), run.setup.floor, width);
        let odd = 0.5 * (a - b);
        energy += odd * odd;
        share += w * odd * odd;
        for (m, term) in z.iter_mut().enumerate().skip(1) {
            term[1] += 2. * (m as f64 * angle).sin() * w * odd / POINTS as f64;
        }
        reference.push((angle, 0.5 * (a + b) + w * odd, w));
    }
    let field = Motion::from_moments(run.setup.law, &z, None)?;
    let (mut residual, mut leak) = (0_f64, 0_f64);
    for (angle, target, w) in reference {
        let error = (field.intensity(angle) - target).abs();
        residual = residual.max(error);
        if w == 0. {
            leak = leak.max(error);
        }
    }
    Ok(Cut {
        field,
        share: (energy > 1e-20).then(|| share / energy),
        residual,
        leak,
    })
}

pub(super) fn run() -> Result {
    println!("history,order,dt,width,kept,odd_share,projection_max,leak_max,min_at_cut,t,arcs,contrast_a,contrast_b,joint,reading");
    for (order, rate, width) in [
        (32, 200, 0.16),
        (48, 200, 0.16),
        (64, 400, 0.16),
        (64, 400, 0.08),
        (64, 400, 0.24),
    ] {
        for history in [Quiet, Forward, Reverse] {
            let cfg = Setup {
                order,
                rate,
                ..super::bare::setup(history)
            };
            let mut original = cfg.start()?;
            original.to(CUT)?;
            if original.eyes()?.len() != 1 {
                return Err("expected a single eye for the cut");
            }
            for kept in Keep::ALL {
                let Cut {
                    field,
                    share,
                    residual,
                    leak,
                } = intervene(&original, kept, width)?;
                let low = field.minimum(2048)?;
                let mut replay = Run {
                    field,
                    step: original.step,
                    setup: cfg,
                };
                for t in [CUT, 6., 6.5, 7., 7.5, 8.] {
                    replay.to(t)?;
                    let eyes = replay.eyes()?;
                    let (x, y) = match eyes.as_slice() {
                        [a] if t == CUT => (a.contrast()?, None),
                        [a, b] if t > CUT => (a.contrast()?, Some(b.contrast()?)),
                        _ => return Err("unresolved post-intervention exposure"),
                    };
                    let together = y.and_then(|v| optics::joint(x, v));
                    let sign = match y {
                        Some(_) => together.map_or(0, |z| optics::direction(z, RESOLUTION)),
                        None => optics::direction(x, RESOLUTION),
                    };
                    println!("{},{order},{},{width},{},{},{residual:.8e},{leak:.8e},{low:.10},{t},{},{x:.12},{},{},{sign}",
                        history.name(),1./rate as f64,kept.name(),value(share),eyes.len(),value(y),
                        together.map(|v|format!("{v:.12e}")).unwrap_or_default());
                }
            }
        }
    }
    Ok(())
}
