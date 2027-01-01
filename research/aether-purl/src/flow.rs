//! Split the physical velocity equations. With reciprocal gains this is a
//! canonical split in a shifted third momentum. Even the controlled steps
//! only need the present local velocities and slopes.
use super::{coupling, slope, Medium, Sea, FRAC_1_SQRT_2};
use aether_loom::Line;

const A: f64 = 0.784_513_610_477_557_3;
const B: f64 = 0.235_573_213_359_358_13;
const C: f64 = -1.177_679_984_178_871;
const D: f64 = 1. - 2. * (A + B + C);

pub(super) const KICKS: [f64; 8] = [A, B, C, D, C, B, A, 0.];

/// Only used by the counterfactual step. Muting detaches both ways.
/// Driving without a reaction needs an external power supply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Free,
    Detached(usize),
    Driven(usize),
}
#[derive(Clone, Copy, Debug)]
pub struct Exchange<const N: usize> {
    /// Signed contributions to work on the third field at each chord.
    pub into: [f64; N],
    pub external: f64,
}

impl Medium {
    pub fn step<const N: usize>(self, w: &mut Sea<N>) {
        self.compose::<false, N>(w, Control::Free, |_, _| {});
    }
    pub fn inspect<const N: usize>(self, w: &mut Sea<N>, see: impl FnMut(&Line<N>, &Line<N>)) {
        self.compose::<false, N>(w, Control::Free, see);
    }
    pub fn measure<const N: usize>(self, w: &mut Sea<N>, control: Control) -> Exchange<N> {
        self.compose::<true, N>(w, control, |_, _| {})
    }
    /// Control ledger and geometric inspection of exactly the same drifts.
    pub fn account<const N: usize>(
        self,
        w: &mut Sea<N>,
        control: Control,
        see: impl FnMut(&Line<N>, &Line<N>),
    ) -> Exchange<N> {
        self.compose::<true, N>(w, control, see)
    }
    fn compose<const AUDIT: bool, const N: usize>(
        self,
        w: &mut Sea<N>,
        control: Control,
        mut see: impl FnMut(&Line<N>, &Line<N>),
    ) -> Exchange<N> {
        assert!(N >= 6);
        if let Control::Detached(i) | Control::Driven(i) = control {
            assert!(i < N);
        }
        let mut out = Exchange {
            into: [0.; N],
            external: 0.,
        };
        let mut last = 0.;
        for c in KICKS {
            let h = 0.5 * self.dt * (last + c);
            let old = w.line;
            for (i, z) in w.line.0.iter_mut().enumerate() {
                let q = old.0[(i + 1) % N];
                z.x += h * self.axial * (q.a - z.a);
                z.y += h * (q.b - z.b);
            }
            see(&old, &w.line);
            // While a and b are fixed, the source integrates exactly to
            // minus the change in the local velocity potential.
            let delta: [f64; N] = std::array::from_fn(|i| {
                let l = (i + N - 1) % N;
                let s = |x: &Line<N>| 2. + x.0[l].x + x.0[i].x;
                if AUDIT && control == Control::Detached(i) {
                    0.
                } else {
                    self.gain * FRAC_1_SQRT_2 * (coupling(s(&w.line)) - coupling(s(&old)))
                }
            });
            let mut mean = [0.; N];
            for (i, q) in w.wave.iter_mut().enumerate() {
                let old = q.p;
                q.p += delta[(i + 1) % N] - delta[(i + N - 1) % N];
                if AUDIT {
                    mean[i] = 0.5 * (old + q.p);
                }
            }
            if AUDIT {
                for (i, d) in delta.into_iter().enumerate() {
                    out.into[i] += d * (mean[(i + N - 1) % N] - mean[(i + 1) % N]);
                }
            }
            if c == 0. {
                break;
            }
            self.kick::<AUDIT, N>(w, control, c * self.dt);
            last = c;
        }
        if let Control::Driven(i) = control {
            out.external = out.into[i];
        }
        out
    }
    // Third kinetic half-step, potential kick, third kinetic half-step.
    // The two recoil kicks can be combined using the mean third speed.
    fn kick<const AUDIT: bool, const N: usize>(self, w: &mut Sea<N>, control: Control, h: f64) {
        let k = h * self.speed;
        let old = w.wave;
        for (i, v) in w.wave.iter_mut().enumerate() {
            v.r += 0.5 * k * (old[(i + 1) % N].p - v.p);
        }
        let mid = w.wave;
        let mut mean = [0.; N];
        for (i, q) in w.wave.iter_mut().enumerate() {
            q.p += k * (q.r - mid[(i + N - 1) % N].r);
            mean[i] = 0.5 * (old[i].p + q.p);
        }
        let after = w.wave;
        let forces: [_; N] = std::array::from_fn(|i| {
            let z = w.line.0[i];
            let e = z.stretch();
            let l = (i + N - 1) % N;
            let free = !AUDIT || (control != Control::Detached(i) && control != Control::Driven(i));
            let g = if free {
                self.gain * slope(2. + w.line.0[l].x + z.x)
            } else {
                0.
            };
            let shear = (mean[(i + 1) % N] - mean[l]) * FRAC_1_SQRT_2;
            (self.axial * e, (1. + e) * z.y, self.axial * g * shear)
        });
        for (i, z) in w.line.0.iter_mut().enumerate() {
            let j = (i + 1) % N;
            let p = forces[(i + N - 1) % N];
            let q = forces[i];
            z.a += h * ((q.0 - p.0) + (p.2 - forces[j].2));
            z.b += h * (q.1 - p.1);
            w.wave[i].r += 0.5 * k * (after[j].p - after[i].p);
        }
    }
}
