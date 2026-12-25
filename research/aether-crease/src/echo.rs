//! The receiver sends a fraction of its own primary return straight
//! back down the line. One orthogonal component makes one more trip.
//! No trigger, countdown, or injection of a new source after birth.
use crate::{
    alias::{leaky_integrals, History},
    guide::Slide,
    Result,
};
pub const START: f64 = -8.;
pub const LAG: f64 = 16.;
pub const LEAK: f64 = 0.08;
pub const CAPACITY: f64 = 12.;
#[derive(Default, Clone, Copy, Debug)]
pub struct Entry {
    pub s: f64,
    pub arrival: f64,
    pub length: f64,
    pub primary: f64,
    pub echo: f64,
    pub dose: f64,
    pub sent_back: f64,
    pub heat: f64,
    pub first_out: f64,
    pub echo_out: f64,
    pub charge: f64,
    pub motor: f64,
}
impl Entry {
    pub fn residual(self) -> f64 {
        self.dose + self.sent_back - self.heat - self.first_out - self.echo_out
    }
}
struct Input {
    ds: f64,
    f: f64,
    e: f64,
    k: f64,
    growth: f64,
    heat: f64,
}
impl Input {
    fn rate(&self) -> [f64; 6] {
        let f = self.f * self.f;
        let e = self.e * self.e;
        [self.growth, f, e, self.heat, self.k * f, self.k * e].map(|y| y * self.ds)
    }
}
pub struct Echo {
    data: Vec<Entry>,
    fraction: f64,
    first_echo: f64,
}
impl Echo {
    fn record(&self, t: f64) -> Option<(&Entry, &Entry, f64)> {
        if self.data.is_empty() || t < self.data[0].arrival {
            return None;
        }
        let n = self.data.partition_point(|p| p.arrival < t);
        let a = &self.data[n.saturating_sub(1)];
        let b = self.data.get(n)?;
        let f = if n == 0 {
            0.
        } else {
            (t - a.arrival) / (b.arrival - a.arrival)
        };
        Some((a, b, f))
    }
    /// Before the optical front, a vacant guide supplies no field.
    /// The detector receives the reflected primary after splitting.
    pub fn receive(&self, t: f64) -> Result<[f64; 2]> {
        if !t.is_finite() || t > self.last().arrival {
            return Err("invalid receiver coordinate");
        }
        let Some((a, b, x)) = self.record(t) else {
            return Ok([0.; 2]);
        };
        Ok([
            ((1. - x) * a.primary + x * b.primary) * (1. - self.fraction).sqrt(),
            (1. - x) * a.echo + x * b.echo,
        ])
    }
    pub fn records(&self) -> &[Entry] {
        &self.data
    }
    pub fn last(&self) -> Entry {
        *self.data.last().expect("nonempty optical line")
    }
    pub fn first_echo(&self) -> Option<f64> {
        (self.fraction > 0.).then_some(self.first_echo)
    }
    pub fn new(world: History, fraction: f64, per_unit: u32) -> Result<Self> {
        if !(0.0..=1.).contains(&fraction) || !(16..=2048).contains(&per_unit) {
            return Err("invalid recirculation or sample count");
        }
        let wall = Slide::new(2., 0.)?;
        let mut line = Self {
            data: Vec::with_capacity((88 * per_unit) as usize + 1),
            fraction,
            first_echo: 0.,
        };
        let h = 1. / per_unit as f64;
        let sample = |line: &Self, x: f64| -> Result<Input> {
            let l = world.point(x);
            // A common C1 launch from rest. This changes only the
            // shared, subcritical leading tail of the source family.
            let z = ((x - START) / 4.).clamp(0., 1.);
            let f = l.amp * z * z * (3. - 2. * z);
            let e = if l.s < START + LAG {
                0.
            } else {
                let (a, b, q) = line.record(l.s).ok_or("feedback outran the light")?;
                fraction.sqrt() * ((1. - q) * a.primary + q * b.primary)
            };
            let ray = wall.response(f * f + e * e, 0.)?;
            Ok(Input {
                ds: l.ds,
                f,
                e,
                k: ray.k,
                growth: ray.growth,
                heat: 2. * ray.speed.powi(2) / (1. - ray.speed),
            })
        };
        let mut prev = sample(&line, START)?;
        let mut old = Entry {
            s: START,
            length: LAG,
            arrival: START + LAG,
            ..Entry::default()
        };
        line.data.push(old);
        for i in 1..=88 * per_unit {
            let x = START + h * i as f64;
            let mid = sample(&line, x - h / 2.)?;
            let next = sample(&line, x)?;
            let [a, b, c] = [prev.rate(), mid.rate(), next.rate()];
            let [delay, dose, sent, heat, primary, echo] =
                std::array::from_fn(|j| h * (a[j] + 4. * b[j] + c[j]) / 6.);
            let s = world.point(x).s;
            let length = old.length + delay;
            let arrival = s + length;
            let dr = arrival - old.arrival;
            let (area, moment) = leaky_integrals(LEAK, dr);
            let pump = primary * (1. - fraction) / dr;
            let exposure = area * old.charge + moment * pump;
            let new = Entry {
                s,
                length,
                arrival,
                primary: -next.k * next.f,
                echo: -next.k * next.e,
                dose: old.dose + dose,
                sent_back: old.sent_back + sent,
                heat: old.heat + heat,
                first_out: old.first_out + primary,
                echo_out: old.echo_out + echo,
                charge: old.charge + pump * dr - LEAK * exposure,
                motor: old.motor + echo * exposure / (CAPACITY * dr),
            };
            // Read the head of the second component afterwards. No
            // drive or boundary law receives this diagnostic.
            if old.s < START + LAG && s >= START + LAG {
                line.first_echo = old.arrival + dr * (START + LAG - old.s) / (s - old.s);
            }
            line.data.push(new);
            prev = next;
            old = new;
        }
        Ok(line)
    }
}
