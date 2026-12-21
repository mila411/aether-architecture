#![forbid(unsafe_code)]
//! A homogeneous periodic line. Every bond starts with zero usable work.
//! A positive temperature difference is a resource. The uniform part is not.
pub mod optics;
pub mod seams;

pub const N: usize = 12;
pub type Field = [f64; N];
pub const DARK: Field = [0.; N];
pub const AMBIENT: f64 = 1. / 1024.;
pub const TAP: f64 = 1. / 8.;

pub fn energy(a: &Field) -> f64 {
    a.iter().map(|x| x * x).sum()
}

#[derive(Clone, Copy, Debug)]
pub struct Law {
    /// Each endpoint participates in two simultaneous exchanges.
    pub exchange: f64,
    /// Fraction of reversible equalization work recovered before partial exchange.
    pub recovery: f64,
    pub pressure: f64,
    pub gain: f64,
    pub saturation: f64,
    pub leak: f64,
    pub link: f64,
    pub softening: f64,
    pub loss: f64,
    pub radiation: f64,
    pub reversed: bool,
}

impl Default for Law {
    fn default() -> Self {
        Self {
            exchange: 1. / 16.,
            recovery: 0.875,
            pressure: 0.0003,
            gain: 0.25,
            saturation: 0.002,
            leak: 0.0001,
            link: 0.078125,
            softening: 1.,
            loss: 0.004,
            radiation: 0.125,
            reversed: false,
        }
    }
}

impl Law {
    fn valid(self) -> bool {
        (0.0..=0.5).contains(&self.exchange)
            && (1e-12..=1e6).contains(&self.saturation)
            && (0.0..=1e6).contains(&self.softening)
            && [
                self.recovery,
                self.pressure,
                self.gain,
                self.leak,
                self.link,
                self.loss,
                self.radiation,
            ]
            .into_iter()
            .all(|x| (0.0..=1.).contains(&x))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Receipt {
    pub field: Field,
    pub charged: Field,
    pub spent: Field,
    pub returned: f64,
}

#[derive(Clone, Debug)]
pub struct Sheet {
    law: Law,
    t: Field,
    work: Field,
    v: Field,
    e: Field,
}

/// For unit heat capacities the edge can at most take
/// H + L - 2 sqrt(H L) before simultaneous exchange is weighted.
pub fn edge(h: f64, l: f64, exchange: f64, recovery: f64) -> (f64, f64, f64) {
    let q = exchange * recovery * (h.sqrt() - l.sqrt()).powi(2);
    let flow = 0.5 * exchange * (h - l);
    (-flow - 0.5 * q, flow - 0.5 * q, q)
}

/// Loss of mechanical motion goes to both neighbours of a bond.
fn deposit(t: &mut Field, amounts: &Field) {
    for i in 0..N {
        t[i] += 0.5 * (amounts[i] + amounts[(i + N - 1) % N]);
    }
}

impl Sheet {
    pub fn new(law: Law, t: Field) -> Result<Self, &'static str> {
        if !law.valid() || !t.iter().all(|x| (1e-12..=1e6).contains(x)) {
            return Err("invalid material or initial temperature");
        }
        Ok(Self {
            law,
            t,
            work: DARK,
            v: DARK,
            e: DARK,
        })
    }
    pub fn temperatures(&self) -> &Field {
        &self.t
    }
    pub fn reserves(&self) -> &Field {
        &self.work
    }
    pub fn strain(&self) -> &Field {
        &self.e
    }
    pub fn velocity(&self) -> &Field {
        &self.v
    }
    pub fn stored(&self) -> f64 {
        self.work.iter().sum()
    }
    pub fn heat(&self) -> f64 {
        self.t.iter().sum()
    }
    pub fn motion(&self) -> f64 {
        energy(&self.v) + energy(&self.e)
    }
    pub fn total(&self) -> f64 {
        self.heat() + self.stored() + self.motion()
    }
    pub fn entropy(&self) -> f64 {
        self.t.iter().map(|x| x.ln()).sum()
    }
    pub fn available_heat(&self) -> f64 {
        let log_g = self.entropy() / N as f64;
        log_g.exp()
            * self
                .t
                .iter()
                .map(|t| {
                    let x = t.ln() - log_g;
                    if x.abs() < 1e-5 {
                        x * x * (0.5 + x * (1. / 6. + x / 24.))
                    } else {
                        x.exp_m1() - x
                    }
                })
                .sum::<f64>()
    }
    /// Upper bound on future outgoing light *only with no further inputs*.
    pub fn available(&self) -> f64 {
        self.stored() + self.motion() + self.available_heat()
    }
    /// Counterfactual discharge. A reset never silently deletes energy.
    pub fn quench(&mut self) {
        deposit(&mut self.t, &self.work);
        self.work = DARK;
    }

    /// All incident energy is thermalized. There is no coherent path from
    /// input to output and the sign of an absorbed pulse cannot survive.
    pub fn step(&mut self, incident: &Field) -> Receipt {
        assert!(energy(incident) <= 1e6, "invalid incident energy");
        let mut out = Receipt::default();
        for (t, x) in self.t.iter_mut().zip(incident) {
            *t += x * x;
        }
        let law = self.law;
        let mut delta = DARK;
        let mut back = DARK;
        for i in 0..N {
            let j = (i + 1) % N;
            let (h, l) = (self.t[i], self.t[j]);
            let (left, right, w) = edge(h, l, law.exchange, law.recovery);
            delta[i] += left;
            delta[j] += right;
            out.charged[i] = w;
            self.work[i] += w;
            // The pressure gives a sign to a resting link. Both pressure
            // and gain must draw on the same finite bond credit.
            let e = self.e[i];
            let p = law.pressure * (h.sqrt() - l.sqrt());
            let trial = e + p + law.gain * e / (1. + e * e / law.saturation);
            let change = trial * trial - e * e;
            let paid = change.clamp(0., self.work[i]);
            self.e[i] = if change > paid {
                (e * e + paid).sqrt().copysign(trial)
            } else {
                trial
            };
            self.work[i] -= paid;
            out.spent[i] = paid;
            back[i] = (-change).max(0.) + law.leak * self.work[i];
            self.work[i] *= 1. - law.leak;
        }
        for (t, d) in self.t.iter_mut().zip(delta) {
            *t += d;
        }
        self.couple();
        let escape = law.radiation.sqrt();
        let keep = (1. - law.radiation).sqrt();
        let retain = (1. - law.loss).sqrt();
        for (i, refund) in back.iter_mut().enumerate() {
            out.field[i] = escape * self.e[i];
            self.e[i] *= keep;
            let friction = law.loss * self.v[i] * self.v[i];
            self.t[i] += friction;
            out.returned += friction;
            *refund += law.loss * self.e[i] * self.e[i];
            self.v[i] *= retain;
            self.e[i] *= retain;
        }
        deposit(&mut self.t, &back);
        out.returned += back.iter().sum::<f64>();
        out
    }

    // As in Undertone, each pass is a product of disjoint velocity/strain
    // rotations. Heat changes their angles without paying for extra motion.
    fn couple(&mut self) {
        let mut pairs = [(0., 0.); N];
        for (i, a) in pairs.iter_mut().enumerate() {
            let z =
                self.law.link / (1. + 0.5 * self.law.softening * (self.t[i] + self.t[(i + 1) % N]));
            let c = (1. + z * z).sqrt().recip();
            *a = (c, c * z);
        }
        let first = usize::from(self.law.reversed);
        for side in [first, 1 - first, first] {
            for (i, &(mut c, mut s)) in pairs.iter().enumerate() {
                if side != first {
                    (c, s) = (c * c - s * s, 2. * s * c);
                }
                if side != 0 {
                    s = -s;
                }
                let v = &mut self.v[(i + side) % N];
                let e = &mut self.e[i];
                (*v, *e) = (c * *v - s * *e, s * *v + c * *e);
            }
        }
    }
}
