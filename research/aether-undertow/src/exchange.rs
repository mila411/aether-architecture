//! Opposite velocities can hand motion to a stationary local coordinate.
//! Retain one exact spatial harmonic on a circle of length 2*pi. This
//! subspace is invariant under the local PDE in docs/undertow/EXCHANGE.md.
use std::f64::consts::PI;

/// The two streams have values a cos(x) +/- b sin(x). The local motion
/// is g sin(x). Orthogonality gives a common unit for the three energies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub a: f64,
    pub b: f64,
    pub g: f64,
}

impl State {
    pub const COLD: Self = Self {
        a: 1.,
        b: 0.,
        g: 0.,
    };

    pub fn energy(self) -> f64 {
        self.a * self.a + self.b * self.b + self.g * self.g
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past {
    Cold,
    /// A second launch with prearranged correlations and occupied local motion.
    Prepared,
}

#[derive(Clone, Copy, Debug)]
pub struct Material {
    coupling: f64,
    rate: f64,
    first: f64,
}

#[derive(Debug, Default)]
pub struct Cut {
    pub light: f64,
    pub flux: f64,
    pub variance: f64,
    pub odd: f64,
    pub local: f64,
    /// Time derivative of the stationary energy fraction. Positive for
    /// absorption from the odd component, negative on return to it.
    pub local_rate: f64,
    pub signed_local: f64,
    pub curvature: f64,
    pub total: f64,
    pub standing: f64,
    pub stream_gap: f64,
    pub local_gap: f64,
    pub density_gap: f64,
}

fn minimum() -> f64 {
    let (mut lo, mut hi) = (PI, 1.5 * PI);
    for _ in 0..56 {
        let x = (lo + hi) * 0.5;
        if x * x.cos() < x.sin() {
            lo = x;
        } else {
            hi = x;
        }
    }
    (lo + hi) * 0.5
}

impl Material {
    pub fn new(coupling: f64) -> Result<Self, &'static str> {
        if !(0.0..=16.0).contains(&coupling) {
            return Err("expected a coupling in [0,16]");
        }
        let rate = (1. + coupling * coupling).sqrt();
        Ok(Self {
            coupling,
            rate,
            first: minimum() / rate,
        })
    }

    pub fn critical() -> Self {
        let z = minimum();
        Self::new((-z.sin() / z).sqrt()).unwrap()
    }

    pub fn coupling(self) -> f64 {
        self.coupling
    }

    pub fn trough(self) -> f64 {
        self.first
    }

    /// The generator is c times the cross product with (coupling, 0, 1).
    /// This propagator has no access to a launch, a cut date or a reader.
    pub fn advance(self, input: State, c: f64, elapsed: f64) -> State {
        assert!((0. ..=1.).contains(&c) && elapsed.is_finite());
        let State { a, b, g } = input;
        let u = self.coupling;
        let angle = self.rate * c * elapsed;
        assert!(angle.is_finite());
        let s = angle.sin() / self.rate;
        let h = 2. * ((angle * 0.5).sin() / self.rate).powi(2);
        let change = (a - u * g) * h + b * s;
        State {
            a: a - change,
            b: b * angle.cos() + (a - u * g) * s,
            g: g + u * change,
        }
    }

    /// A reflection of the initial vector in the row that will measure g
    /// at the cold trough. This is a preparation cost paid at time zero.
    pub fn launch(self, c: f64, past: Past) -> State {
        assert!((0. ..=1.).contains(&c));
        if past == Past::Cold {
            return State::COLD;
        }
        let theta = c * self.rate * self.first;
        let beta = self.coupling / self.rate;
        let delta = 2. * (theta * 0.5).sin().powi(2);
        let h = beta / self.rate * delta;
        State {
            a: 1. - 2. * h * h,
            b: -2. * h * beta * theta.sin(),
            g: -2. * h * (1. - beta * beta * delta),
        }
    }

    pub fn cold_light(self, age: f64) -> f64 {
        let z = self.rate * age;
        let sinc = if z == 0. { 1. } else { z.sin() / z };
        (self.coupling.powi(2) + sinc) / self.rate.powi(2)
    }

    /// Integrate the moving and stationary coordinates independently.
    /// Kernel weights on [0,1] sum to one. Gaps compare the same material
    /// with its cold launch. No gaps or integrals feed back into the flow.
    pub fn cut(self, past: Past, age: f64, panels: usize) -> Cut {
        assert!((1..=1024).contains(&panels));
        // Symmetric Gauss rule on each panel.
        const NODES: [(f64, f64); 2] = [
            (0.3399810435848563, 0.6521451548625461),
            (0.8611363115940526, 0.34785484513745385),
        ];
        let mut r = Cut::default();
        let mut data = Vec::with_capacity(4 * panels);
        for i in 0..panels {
            for (d, weight) in NODES {
                for pos in [-d, d] {
                    let c = (2. * i as f64 + 1. + pos) / (2 * panels) as f64;
                    let w = weight / (2 * panels) as f64;
                    let v = self.advance(self.launch(c, past), c, age);
                    let cold = self.advance(State::COLD, c, age);
                    let u = self.coupling;
                    r.light += w * v.a;
                    r.flux += w * c * v.b;
                    r.odd += w * v.b.powi(2);
                    r.local += w * v.g.powi(2);
                    r.signed_local += w * v.g;
                    r.local_rate += w * 2. * u * c * v.b * v.g;
                    r.curvature -= w * c * c * (v.a - u * v.g);
                    r.total += w * v.energy();
                    r.standing += w * u * (u * v.a + v.g) / self.rate.powi(2);
                    r.stream_gap = r.stream_gap.max((v.a - cold.a).hypot(v.b - cold.b));
                    r.local_gap = r.local_gap.max((v.g - cold.g).abs());
                    // Maximum over x of the difference of the two local
                    // energy densities for this c, in units of 1/2.
                    let even = v.a.powi(2) - cold.a.powi(2);
                    let rest = v.b.powi(2) + v.g.powi(2) - (cold.b.powi(2) + cold.g.powi(2));
                    r.density_gap = r.density_gap.max(even.abs()).max(rest.abs());
                    data.push((w, v.a));
                }
            }
        }
        r.variance = data.iter().map(|(w, a)| w * (a - r.light).powi(2)).sum();
        r
    }
}
