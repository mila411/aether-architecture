//! Prepared pulses and external observations. The machine knows neither
//! the names nor the expected number of strokes.
use crate::{
    bench::{Bench, Reading, Step},
    spacing, Result, CATCH,
};

#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub at: f64,
    pub wave: [f64; 2],
}
pub const A: Pulse = Pulse {
    at: 1.,
    wave: [0.5, 0.5],
};
pub const B: Pulse = Pulse {
    at: 1.75,
    wave: [0.5, -0.5],
};
impl Pulse {
    pub fn later(self, d: f64) -> Self {
        Self {
            at: self.at + d,
            ..self
        }
    }
    pub fn scaled(self, x: f64) -> Self {
        Self {
            wave: self.wave.map(|v| x * v),
            ..self
        }
    }
}

/// No incoming power on this interval. The sum of light and work
/// must come from the moving end's kinetic and elastic energy.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ring {
    pub start: f64,
    pub stop: f64,
    pub kinetic: f64,
    pub elastic: f64,
    pub remaining: f64,
    pub light: f64,
    pub work: f64,
}
impl Ring {
    pub fn residual(self) -> f64 {
        self.kinetic + self.elastic - self.remaining - self.light - self.work
    }
}
#[derive(Clone, Debug)]
pub struct Trial {
    pub cut: Reading,
    pub dark: Reading,
    pub crossings: Vec<f64>,
    pub first_answer: Option<f64>,
    pub first_return: Option<f64>,
    pub ring: Option<Ring>,
}

/// A screen at the bearing, in the laboratory controls only. The
/// crossing strip belongs to the earlier part. Even in the control
/// no reaction can be used before traversing the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Window {
    All,
    Before,
    After,
    /// Admit only returns whose cause precedes the next illumination.
    Early(f64),
    /// The same causal interval restricted to light leaving after payment.
    Earned(f64),
    /// As in Earned, but divert all incoming light at the load
    /// during the selected emission interval.
    Ring(f64),
}

impl Bench {
    pub fn run(
        self,
        n: usize,
        cut: f64,
        pulses: &[Pulse],
        record: impl FnMut(usize, [f64; 2], Step),
    ) -> Result<Trial> {
        self.control(n, cut, pulses, Window::All, record)
    }
    pub fn control(
        self,
        n: usize,
        cut: f64,
        pulses: &[Pulse],
        window: Window,
        mut record: impl FnMut(usize, [f64; 2], Step),
    ) -> Result<Trial> {
        let h = spacing(n)?;
        if !((1.0..=32.).contains(&cut)
            && (cut / h).fract() == 0.
            && !pulses.is_empty()
            && pulses.len() <= 16)
        {
            return Err("invalid exposure");
        }
        if let Window::Early(t) | Window::Earned(t) | Window::Ring(t) = window {
            if !(t > 0. && t <= cut && (t / h).fract() == 0.) {
                return Err("unresolved screen");
            }
        }
        let mut machine = self.start(n)?;
        let mut last = 0;
        for p in pulses {
            if !(p.at >= 0.
                && p.at + 0.5 <= cut
                && (p.at / h).fract() == 0.
                && p.wave.iter().all(|v| v.abs() <= 2.))
            {
                return Err("resolve each pulse on the grid");
            }
            last = last.max(((p.at + 0.5) / h) as usize);
        }
        let mut dark = None;
        let mut crossings = Vec::new();
        let mut ring = None;
        let (mut first_answer, mut first_return) = (None, None);
        let mut absorbed = 0.;
        for k in 0..(cut / h) as usize {
            let t = h * k as f64;
            let mut input = [0.; 2];
            for p in pulses.iter().filter(|p| (p.at..p.at + 0.5).contains(&t)) {
                input[0] += p.wave[0];
                input[1] += p.wave[1];
            }
            let paid = crossings.first().is_some_and(|&at| t - self.flight >= at);
            let pass = match window {
                Window::All => true,
                Window::Before => !paid,
                Window::After => paid,
                Window::Early(t2) => t < t2 + 2. * self.flight,
                Window::Earned(t2) | Window::Ring(t2) => paid && t < t2 + 2. * self.flight,
            };
            let shade =
                matches!(window,Window::Ring(t2) if !crossings.is_empty() && t<t2+self.flight);
            let initial = machine.body();
            let s = machine.screen(input, pass, shade)?;
            if shade {
                let q = ring.get_or_insert_with(|| Ring {
                    start: t,
                    kinetic: initial.kinetic(),
                    elastic: initial.elastic(),
                    ..Ring::default()
                });
                q.stop = t + h;
                q.remaining = machine.body().stored();
                q.light += h * s.answer * s.answer;
                q.work += s.work;
                if s.arriving != 0. || q.residual().abs() > 1e-10 {
                    return Err("dark interval failed");
                }
            }
            if s.answer.abs() > 1e-12 {
                first_answer.get_or_insert(t);
            }
            if s.returning.abs() > 1e-12 {
                first_return.get_or_insert(t);
            }
            if s.work > 0. {
                while ((crossings.len() + 1) as f64) * CATCH <= absorbed + s.work {
                    let amount = (crossings.len() + 1) as f64 * CATCH - absorbed;
                    crossings.push(t + h * amount / s.work);
                }
            }
            absorbed += s.work;
            if k + 1 == last {
                dark = Some(machine.read()?);
            }
            record(k, input, s);
        }
        Ok(Trial {
            cut: machine.read()?,
            dark: dark.ok_or("no exposure")?,
            crossings,
            first_answer,
            first_return,
            ring,
        })
    }
}
