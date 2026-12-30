//! A section occupies two cold travel steps. Two incident components
//! meet here, including components that will leave in opposite directions.
//! The heat density belongs to this place. Neither creep nor past length
//! is retained as a coordinate. A delay state carries mechanical energy.
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fibre {
    /// Cold inverse stress relaxation time.
    pub rate: f64,
    /// Maximum fractional increase in rate.
    pub soft: f64,
    /// Heat capacity per unit reference length.
    pub capacity: f64,
    /// Signed change of low-frequency travel with temperature.
    pub swell: f64,
    /// Positive compression shortens travel.
    pub compliance: f64,
    /// Response time of the travel coefficient to compression.
    pub lag: f64,
}

impl Default for Fibre {
    fn default() -> Self {
        Self {
            rate: 1. / 16.,
            soft: 15.,
            capacity: 1.,
            swell: 0.,
            compliance: 0.,
            lag: 0.,
        }
    }
}
impl Fibre {
    pub fn ideal() -> Self {
        Self {
            rate: 0.,
            soft: 0.,
            ..Self::default()
        }
    }
    pub fn fixed_rate() -> Self {
        Self {
            soft: 0.,
            ..Self::default()
        }
    }
    pub fn validate(self, h: f64) -> Result<()> {
        if !(1e-9..=1e9).contains(&self.capacity)
            || !(0.0..=1e6).contains(&self.soft)
            || !(0.0..=1e6).contains(&self.rate)
            || !(0.0..=1e6).contains(&self.lag)
            || !(0.0..=0.4).contains(&(self.swell.abs() + self.compliance.abs()))
            || !(1e-12..=1.).contains(&h)
            || h * self.rate * (1. + self.soft) > 1.
        {
            return Err("invalid fibre or step too coarse for the hot rate");
        }
        Ok(())
    }
    /// Saturating thermal mobility. No relaxation time is infinite
    /// in the hot or cold material when the base rate is positive.
    pub fn mobility(self, heat: f64) -> f64 {
        self.rate * (1. + self.soft * (heat / (self.capacity + heat)))
    }
    pub fn stretch(self, heat: f64, compression: f64) -> f64 {
        self.swell * (heat / (self.capacity + heat))
            - self.compliance * (compression / (1. + compression.abs()))
    }
    /// Laboratory coupon. Impose a compression increment, then allow
    /// two steps of local rearrangement under the midpoint stress.
    pub fn coupon(self, old: f64, heat: f64, travel: f64, h: f64, z: f64) -> Result<Coupon> {
        self.validate(h)?;
        if !(0.0..=1e12).contains(&heat)
            || !(1e-6..=1024.).contains(&z)
            || !old.is_finite()
            || !travel.is_finite()
        {
            return Err("invalid coupon");
        }
        let trial = old + travel;
        let (flow, q) = relax(trial, h * self.mobility(heat), z);
        let c = Coupon {
            elastic: trial - flow,
            flow,
            heat: q,
            work: z * 0.5 * (trial + old) * travel,
        };
        if [c.elastic, c.flow, c.heat, c.work]
            .iter()
            .all(|v| v.is_finite())
        {
            Ok(c)
        } else {
            Err("coupon overflow")
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Coupon {
    pub elastic: f64,
    pub flow: f64,
    pub heat: f64,
    pub work: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Section {
    /// Outgoing to B and to the end. One tick to the neighbour.
    pub out: [f64; 2],
    /// Each normalized delay state has the same energy weight as an output.
    pub inside: [f64; 2],
    /// Optional decaying estimate of compression. It sets geometry
    /// and carries no mechanical work or static load.
    pub response: f64,
    pub heat: f64,
}

impl Section {
    pub fn mechanical(&self, h: f64, z: f64) -> f64 {
        2. * z
            * h
            * (self.out[0] * self.out[0]
                + self.out[1] * self.out[1]
                + self.inside[0] * self.inside[0]
                + self.inside[1] * self.inside[1])
    }
    pub fn signed(&self, h: f64) -> f64 {
        h * ((self.out[0] - self.out[1]) + (self.inside[0] - self.inside[1]))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Passage {
    /// Signed material rearrangement, integrated over the road.
    pub flow: f64,
    /// Change of the reference-length sum due to the delay section.
    pub geometry: f64,
    /// Excess frozen low-frequency travel, not a front time.
    pub extension: f64,
    pub heat: f64,
}

#[inline]
fn relax(s: f64, x: f64, z: f64) -> (f64, f64) {
    let d = 2. * x / (1. + x) * s;
    (d, z * (s - 0.5 * d) * d)
}

/// Orthogonal even when the next coefficient changes. For a fixed
/// strain b the filter has delay 1+2b at zero frequency. Add one step
/// to reach the next section. The high-frequency front can be earlier.
#[inline]
fn transit(b: f64, wave: [f64; 2], old: [f64; 2]) -> ([f64; 2], [f64; 2]) {
    let a = -b / (1. + b);
    let c = ((1. - a) * (1. + a)).sqrt();
    let stage = |x: f64, s: f64| (a * x + c * s, c * x - a * s);
    let (f, p) = stage(wave[0], old[0]);
    let (g, q) = stage(wave[1], old[1]);
    ([f, g], [p, q])
}

#[derive(Clone, Debug)]
pub(crate) struct Road {
    pub sections: Vec<Section>,
    pub fibre: Fibre,
}

impl Road {
    pub fn new(n: usize, fibre: Fibre, h: f64) -> Result<Self> {
        fibre.validate(h)?;
        if n == 0 || n % 2 != 0 {
            return Err("the reference flight must contain pairs of steps");
        }
        Ok(Self {
            sections: vec![Section::default(); n / 2],
            fibre,
        })
    }
    pub fn arriving(&self) -> [f64; 2] {
        [
            self.sections[0].out[1],
            self.sections[self.sections.len() - 1].out[0],
        ]
    }

    pub fn advance(&mut self, ends: [f64; 2], h: f64, z: f64) -> Passage {
        if self.fibre.swell == 0. && self.fibre.compliance == 0. {
            self.stream::<false>(ends, h, z)
        } else {
            self.stream::<true>(ends, h, z)
        }
    }

    fn stream<const EXTEND: bool>(&mut self, [mut f, from_b]: [f64; 2], h: f64, z: f64) -> Passage {
        let mut ledger = Passage::default();
        let m = self.fibre;
        // f holds the old left neighbour. g always comes from the
        // untouched right neighbour. No sample moves twice in a step.
        for j in 0..self.sections.len() {
            let g = self.sections.get(j + 1).map_or(from_b, |x| x.out[1]);
            let x = &mut self.sections[j];
            let s = f - g;
            let (d, q) = relax(s, h * m.mobility(x.heat), z);
            let w = [f - 0.5 * d, g + 0.5 * d];
            f = x.out[0];
            if EXTEND {
                let compression = if m.lag > 0. && m.compliance != 0. {
                    x.response += h / (m.lag + h) * (s - x.response);
                    x.response
                } else {
                    s
                };
                let b = m.stretch(x.heat, compression);
                let (out, inside) = transit(b, w, x.inside);
                ledger.geometry += (out[0] - out[1]) + (inside[0] - inside[1])
                    - (x.inside[0] - x.inside[1])
                    - (s - d);
                ledger.extension += b;
                x.out = out;
                x.inside = inside;
            } else {
                x.out = x.inside;
                x.inside = w;
            }
            x.heat += q;
            ledger.flow += d;
            ledger.heat += q;
        }
        ledger.flow *= h;
        ledger.geometry *= h;
        ledger.extension *= 2. * h;
        ledger.heat *= 2. * h;
        ledger
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A step at the port and a normalized delay state share a norm.
    // The signed first moment, not the peak or wavefront, gives DC delay.
    #[test]
    fn the_impulse_has_the_declared_frozen_delay() {
        for b in [-0.4, -0.375, 0., 0.25, 0.4] {
            let mut inside = [0.; 2];
            let (mut dc, mut moment, mut norm) = (0., 0., 0.);
            for n in 0..256 {
                let input = if n == 0 { 1. } else { 0. };
                let (out, next) = transit(b, [input, -input], inside);
                inside = next;
                assert_eq!(out[0], -out[1]);
                dc += out[0];
                norm += out[0].powi(2);
                moment += f64::from(n + 1) * out[0];
            }
            assert!((dc - 1.).abs() < 1e-12);
            assert!((norm - 1.).abs() < 1e-12);
            assert!((moment - 2. * (1. + b)).abs() < 1e-12);
        }
    }
    #[test]
    fn compression_thermal_state_and_response_are_local() -> Result<()> {
        let h = 1. / 128.;
        let m = Fibre {
            lag: 0.25,
            swell: 0.25,
            compliance: 0.125,
            ..Fibre::default()
        };
        let mut w = Road::new(12, m, h)?;
        for n in 1..=6 {
            let ends = if n == 1 { [1., 0.] } else { [0.; 2] };
            let u = w.advance(ends, h, 2.);
            if n == 1 {
                assert!(u.extension < 0. && u.heat > 0.);
                let expected = h / (m.lag + h);
                assert_eq!(w.sections[0].response, expected);
                assert_eq!(u.extension, 2. * h * m.stretch(0., expected));
            }
            assert!(w.sections[n..].iter().all(|x| *x == Section::default()));
        }
        Ok(())
    }
    #[test]
    fn symmetric_motion_has_no_compressive_loss() -> Result<()> {
        let mut line = Road::new(2, Fibre::default(), 1. / 128.)?;
        let u = line.advance([3., 3.], 1. / 128., 2.);
        assert_eq!((u.heat, u.flow), (0., 0.));
        assert_eq!(line.sections[0].inside, [3., 3.]);
        Ok(())
    }
}
