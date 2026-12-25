//! A transverse wave meets an end free to slide along its guide.
//! Unit speed and impedance. Power is the square of a velocity amplitude.
//! For a ray launched at s and returned at r, wall age is (s+r)/2.
//! K=ds/dr. Reflected velocity = -K times incident velocity.
use crate::Result;

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub speed: f64,
    pub k: f64,
    /// Growth of the *round-trip* delay per unit launch coordinate.
    pub growth: f64,
}
impl Ray {
    pub const PINNED: Self = Self {
        speed: 0.,
        k: 1.,
        growth: 0.,
    };
    pub fn moving(v: f64) -> Result<Self> {
        if !(-1.0 < v && v < 1.) {
            return Err("wall must be slower than the wave");
        }
        Ok(Self::from_speed(v))
    }
    pub(crate) fn from_speed(v: f64) -> Self {
        Self {
            speed: v,
            k: (1. - v) / (1. + v),
            growth: 2. * v / (1. - v),
        }
    }
    pub fn reflect(self, amplitude: f64) -> f64 {
        -self.k * amplitude
    }
    /// Force times speed, expressed per unit wall age.
    pub fn work_rate(self, incident_power: f64) -> f64 {
        2. * self.k * incident_power * self.speed
    }
    /// Return power drawn from a matched part of the drag. A fixed
    /// fraction of drag already present is used to drive this port.
    pub fn witness_power(self, matched_drag: f64) -> f64 {
        matched_drag * self.speed * self.speed / (1. + self.speed)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Slide {
    drag: f64,
    spring: f64,
}
impl Slide {
    pub fn new(drag: f64, spring: f64) -> Result<Self> {
        if !(1e-6..=1e6).contains(&drag) || !(0.0..=1e6).contains(&spring) {
            return Err("require finite positive drag and nonnegative spring");
        }
        Ok(Self { drag, spring })
    }
    pub fn drag(self) -> f64 {
        self.drag
    }
    pub fn stored(self, extension: f64) -> f64 {
        0.5 * self.spring * extension * extension
    }
    pub fn response(self, power: f64, extension: f64) -> Result<Ray> {
        if !(0.0..=1e12).contains(&power)
            || !extension.is_finite()
            || extension < 0.
            || self.spring * extension >= self.drag
        {
            return Err("response outside subsonic operating range");
        }
        Ray::moving(self.at(power, extension).speed)
    }
    /// γv + kx = 2P(1−v)/(1+v). The rationalized root also
    /// handles zero incident power and a returning spring.
    pub(crate) fn at(self, power: f64, x: f64) -> Ray {
        let g = self.drag;
        let f = self.spring * x;
        let rad = (g - f).powi(2) + 4. * power * (3. * g + f + power);
        let v = 2. * (2. * power - f) / (g + f + 2. * power + rad.sqrt());
        Ray::from_speed(v)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Trace {
    /// One-way change at contact with the ray.
    pub x: f64,
    pub heat: f64,
    /// Velocity state for a massive end only.
    pub velocity: f64,
}
impl Trace {
    pub fn delay(self, initial: f64) -> f64 {
        initial + 2. * self.x
    }
    fn advance(self, deriv: Self, step: f64) -> Self {
        Self {
            x: self.x + step * deriv.x,
            heat: self.heat + step * deriv.heat,
            velocity: self.velocity + step * deriv.velocity,
        }
    }
    /// RK4 in launch space. Heat is integrated at the wall with the
    /// coordinate Jacobian, independently of the reflected power.
    pub(crate) fn step(self, slide: Slide, mass: f64, powers: [f64; 3], h: f64) -> Result<Self> {
        let rate = |state: Self, i: f64| -> Result<Self> {
            let (ray, velocity) = if mass == 0. {
                (slide.response(i, state.x)?, 0.)
            } else {
                let ray = Ray::moving(state.velocity)?;
                let force = 2. * i * ray.k - slide.drag * ray.speed;
                (ray, force / (mass * (1. - ray.speed)))
            };
            let v = ray.speed;
            Ok(Self {
                x: 0.5 * ray.growth,
                heat: slide.drag * v * v / (1. - v),
                velocity,
            })
        };
        let a = rate(self, powers[0])?;
        let b = rate(self.advance(a, h * 0.5), powers[1])?;
        let c = rate(self.advance(b, h * 0.5), powers[1])?;
        let d = rate(self.advance(c, h), powers[2])?;
        let value = self
            .advance(a, h / 6.)
            .advance(b, h / 3.)
            .advance(c, h / 3.)
            .advance(d, h / 6.);
        Ray::moving(value.velocity)?;
        slide.response(0., value.x)?;
        Ok(value)
    }
}
