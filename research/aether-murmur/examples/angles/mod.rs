//! Two simultaneous marks in a prepared ensemble. All conditioning
//! lives here. The physical apparatus has no test for a rare event.
use aether_murmur::{
    lab::{dot, scale, Blank, Draw},
    Chamber, State, HAND, TIP,
};
use std::f64::consts::PI;

pub fn project(w: &Chamber, kind: Blank, z: &mut [f64]) {
    match kind {
        Blank::Whole => {}
        Blank::Seated => {
            z[HAND..HAND + 2].fill(0.);
            z[TIP..TIP + 2].fill(0.);
        }
        Blank::Bath => z[w.visible()].fill(0.),
    }
}

pub struct Pair {
    pub gains: [f64; 2],
    pub theta: f64,
    unit: [Vec<f64>; 2],
    dim: usize,
    kind: Blank,
}
struct Sector {
    low: f64,
    high: f64,
    peak: f64,
    min: f64,
    a: f64,
    b: f64,
    angle: f64,
}
impl Sector {
    fn radius_squared(&self, phi: f64) -> f64 {
        (self.a / phi.cos())
            .max(self.b / (phi - self.angle).cos())
            .powi(2)
            .min(1.)
    }
}
impl Pair {
    pub fn new(w: &Chamber, kind: Blank, rows: &[State; 4]) -> Option<Self> {
        let [mut u, mut v] = [0, 2].map(|i| rows[i].values().to_vec());
        project(w, kind, &mut u);
        project(w, kind, &mut v);
        let gains = [dot(&u, &u).sqrt(), dot(&v, &v).sqrt()];
        if gains.contains(&0.) {
            return None;
        }
        scale(&mut u, 0.5);
        scale(&mut v, 0.5);
        let c = dot(&u, &v).clamp(-1., 1.);
        if c.abs() >= 1. - 1e-14 {
            return None;
        }
        for (x, y) in v.iter_mut().zip(&u) {
            *x -= c * y;
        }
        scale(&mut v, 0.5);
        Some(Self {
            gains,
            theta: c.acos(),
            unit: [u, v],
            dim: w.dimension(kind),
            kind,
        })
    }
    fn sector(&self, e: f64, h: f64) -> Option<Sector> {
        let [a, b] = self.gains.map(|g| h / (g * (2. * e).sqrt()));
        if a >= 1. || b >= 1. {
            return None;
        }
        let angle = self.theta;
        let low = (-a.acos()).max(angle - b.acos());
        let high = a.acos().min(angle + b.acos());
        if low >= high {
            return None;
        }
        // The intersection of the two active half-plane boundaries,
        // clamped when the closest point lies on just one of them.
        let peak = ((b - a * angle.cos()) / (a * angle.sin()))
            .atan()
            .clamp(0., angle)
            .clamp(low, high);
        let mut s = Sector {
            low,
            high,
            peak,
            min: 0.,
            a,
            b,
            angle,
        };
        s.min = s.radius_squared(peak);
        Some(s)
    }
    /// Positive on both springs. Independent of which sign the old
    /// sources happened to choose. No factor of two for the other pole.
    pub fn joint(&self, e: f64, h: f64) -> f64 {
        let Some(s) = self.sector(e, h) else {
            return 0.;
        };
        let f = |x: f64| (1. - s.radius_squared(x)).powi((self.dim / 2 - 1) as i32);
        let mut sum = 0.;
        let crossing = ((s.b - s.a * self.theta.cos()) / (s.a * self.theta.sin()))
            .atan()
            .clamp(s.low, s.high);
        for (l, r) in [(s.low, crossing), (crossing, s.high)] {
            let delta = (r - l) / 512.;
            let mut sub = f(l) + f(r);
            for i in 1..512 {
                sub += if i % 2 == 0 { 2. } else { 4. } * f(l + delta * i as f64);
            }
            sum += sub * delta / 3.;
        }
        sum / (2. * PI)
    }
    /// Sample a direction conditional on two positive marks. This is
    /// importance sampling for an illustration, never a frequency count.
    pub fn draw(&self, w: &Chamber, draw: &mut Draw, e: f64, h: f64) -> State {
        let s = self.sector(e, h).unwrap();
        let n = (self.dim / 2 - 1) as f64;
        assert!(s.min < 1.);
        let mut chosen = None;
        for _ in 0..100_000 {
            let phi = s.low + (s.high - s.low) * draw.fraction();
            let x = s.radius_squared(phi);
            if draw.fraction() <= ((1. - x) / (1. - s.min)).powf(n) {
                let r = (1. - (1. - x) * draw.fraction().powf(1. / n)).sqrt();
                chosen = Some((phi, r));
                break;
            }
        }
        let (phi, r) = chosen.expect("rare draw budget");
        let mut z = vec![0.; w.size()];
        draw.normals(&mut z);
        project(w, self.kind, &mut z);
        for u in &self.unit {
            let c = dot(&z, u);
            for (v, b) in z.iter_mut().zip(u) {
                *v -= c * b;
            }
        }
        scale(&mut z, e * (1. - r * r));
        for (u, f) in self.unit.iter().zip([phi.cos(), phi.sin()]) {
            for (v, b) in z.iter_mut().zip(u) {
                *v += (2. * e).sqrt() * r * f * b;
            }
        }
        assert!((s.radius_squared(s.peak) - s.min).abs() < 1e-12);
        w.state(z).unwrap()
    }
}
