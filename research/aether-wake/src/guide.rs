//! The signal travels for eight contacts. Loading a single point vs loading
//! every point equally are different boundary conditions even on a dark guide.
use crate::{lab::aged, opposite::WINDOW, power, Law, Line, Pair, N, ZERO};

pub const FLIGHT: usize = 8;
pub const DURATION: usize = 160;
pub const TRANSMIT: f64 = 1. / 1048576.;

#[derive(Copy, Clone, Debug)]
pub enum Inlet {
    Matched,
    One,
    Uniform,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Response {
    pub received: f64,
    pub reflected: f64,
    pub emitted: f64,
    pub motion: f64,
    pub common: f64,
    pub residual: f64,
}

/// Run a single line, given a finite signed pulse train. No decision from
/// the source or knowledge of its preparation is available here.
pub fn listen(rays: &[Pair; WINDOW], mut w: Line, law: Law, inlet: Inlet) -> [Response; DURATION] {
    let init = w.energy();
    let mut balance = init;
    std::array::from_fn(|t| {
        let input = t
            .checked_sub(FLIGHT)
            .and_then(|i| rays.get(i))
            .copied()
            .unwrap_or(ZERO);
        let mut sent = [ZERO; N];
        for (j, v) in w.0.iter_mut().enumerate() {
            let ray = match inlet {
                Inlet::Uniform => input * (N as f64).sqrt().recip(),
                _ if j == 0 => input,
                Inlet::Matched => ZERO,
                Inlet::One => continue,
            };
            (*v, sent[j]) = v.mix(ray, TRANSMIT);
        }
        let reflected = power(&sent);
        let emitted = w.step(law).energy();
        let motion = w.energy();
        balance += input.power() - reflected - emitted;
        let residual = (balance - motion).abs();
        assert!(residual < 1e-9);
        Response {
            received: input.power(),
            reflected,
            emitted,
            motion,
            common: w.common(),
            residual,
        }
    })
}

/// The reference level also applies to cold controls.
pub fn reference() -> (Line, f64) {
    let source = aged(Law::default());
    (source, source.energy() * 0.001)
}
