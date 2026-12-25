//! Plane layers on a circle. The directional cosine c is uniform in [-1,1].
//! A carrier keeps its signed transverse component along x = x0 + c t.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    A,
    B,
    P,
    Q,
    S,
    D,
}

impl Launch {
    pub const ALL: [Self; 6] = [Self::A, Self::B, Self::P, Self::Q, Self::S, Self::D];

    pub fn profile(self) -> Profile {
        let knots: &[i32] = match self {
            // The original press preparations in docs/ebb/STAMP.md.
            Self::A => &[0, 1, 2, 3, 1, 0, -1, -3, -2, -1],
            Self::B => &[0, 1, 3, 2, 1, 0, -1, -2, -3, -1],
            Self::P => &[0, 1, 0, 1, 0, -1, 0, -1],
            Self::Q => &[0, 1, 0, -1, 0, 1, 0, -1],
            // Equal incoming motion throughout the first turn of the clock.
            Self::S => &[0, 1, 0, -1, 0, 1, 0, -1, 0, -1, 0, 1, 0, -1, 0, 1],
            Self::D => &[0, 1, 0, 1, 0, -1, 0, -1, 0, -1, 0, -1, 0, 1, 0, 1],
        };
        Profile::new(knots.iter().copied().map(f64::from).collect()).unwrap()
    }
}

/// One continuous closed polygon with unit knot spacing.
#[derive(Clone, Debug)]
pub struct Profile {
    knots: Vec<f64>,
    primitive: Vec<f64>,
    energy: f64,
}

/// Angular averages of f, c f and f²/2. The latter includes both visible
/// and unresolved energy. The flux of energy is a different observable.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Reading {
    pub light: f64,
    pub flux: f64,
    pub energy: f64,
    pub energy_flux: f64,
}

impl Reading {
    pub fn optical(self) -> f64 {
        0.5 * self.light * self.light
    }

    /// A negative rounding residual is retained.
    pub fn internal(self) -> f64 {
        self.energy - self.optical()
    }

    // Integrate an affine angular section by Simpson, including c f².
    pub(crate) fn add(&mut self, a: f64, b: f64, l: f64, r: f64) {
        let w = (b - a) / 12.;
        let m = (l + r) / 2.;
        self.light += (b - a) * (l + r) / 4.;
        self.flux += w * (a * l + 2. * (a + b) * m + b * r);
        self.energy += w * (l * l + l * r + r * r);
        self.energy_flux += w * (a * l * l + 2. * (a + b) * m * m + b * r * r) / 2.;
    }
}

impl Profile {
    pub fn new(knots: Vec<f64>) -> Result<Self, &'static str> {
        if !(2..=512).contains(&knots.len()) || !knots.iter().all(|u| u.abs() <= 64.) {
            return Err("supply 2 to 512 finite unit-spaced samples, each in [-64,64]");
        }
        let mut primitive = vec![0.];
        let mut energy = 0.;
        for (i, &a) in knots.iter().enumerate() {
            let b = knots[(i + 1) % knots.len()];
            primitive.push(primitive[i] + (a + b) / 2.);
            energy += (a * a + a * b + b * b) / 6.;
        }
        Ok(Self {
            knots,
            primitive,
            energy,
        })
    }

    pub fn knots(&self) -> &[f64] {
        &self.knots
    }
    pub fn length(&self) -> f64 {
        self.knots.len() as f64
    }
    pub fn half(&self) -> f64 {
        self.length() / 2.
    }
    pub fn energy(&self) -> f64 {
        self.energy
    }
    pub fn integral(&self) -> f64 {
        self.primitive[self.knots.len()]
    }
    pub fn mean(&self) -> f64 {
        self.integral() / self.length()
    }

    fn line(&self, x: f64) -> (usize, f64, f64, f64) {
        let y = x.rem_euclid(self.length());
        let i = y.floor() as usize;
        let j = i % self.knots.len();
        let a = self.knots[j];
        (
            i,
            y - i as f64,
            a,
            self.knots[(j + 1) % self.knots.len()] - a,
        )
    }

    pub fn at(&self, x: f64) -> f64 {
        let (_, d, a, m) = self.line(x);
        a + d * m
    }

    fn area(&self, x: f64) -> f64 {
        let (i, d, a, m) = self.line(x);
        self.primitive[i] + d * (a + d * m / 2.)
    }

    /// Average over the causal interval. Remove complete turns before
    /// subtracting primitives, so an exact null needs no display threshold.
    pub fn light(&self, x: f64, t: f64) -> f64 {
        let t = t.abs();
        if t == 0. {
            return self.at(x);
        }
        if t < 0.25 {
            // A narrow interval meets at most one corner. Avoid differencing
            // two large nearly equal primitive values.
            let offset = x - x.round();
            if offset.abs() >= t {
                return self.at(x);
            }
            let k = x.round();
            let a = self.at(k);
            let l = t - offset;
            let r = t + offset;
            return a + ((self.at(k - 1.) - a) * l * l + (self.at(k + 1.) - a) * r * r) / (4. * t);
        }
        let width = 2. * t;
        let count = (width / self.length()).floor();
        let rest = width % self.length();
        if rest == 0. {
            return self.mean();
        }
        // A tiny negative remainder plus the length can round to the
        // length itself. area() sees zero there, so the turn test must
        // use the same representative even when the mean is nonzero.
        let mut start = (x - t).rem_euclid(self.length());
        if start == self.length() {
            start = 0.;
        }
        let area = if start + rest >= self.length() {
            self.integral()
        } else {
            0.
        } + (self.area(start + rest) - self.area(start));
        (count * self.integral() + area) / width
    }

    /// Full current state projected on a few measured quantities. This
    /// independent integral does not use the moving-window primitive.
    pub fn read(&self, x: f64, t: f64) -> Reading {
        let mut out = Reading::default();
        let mut knots = vec![-1., 1.];
        crossings(&mut knots, x, t);
        sections(&mut knots, |a, b| {
            out.add(a, b, self.at(x - a * t), self.at(x - b * t))
        });
        out
    }

    /// Resolve every change of the light's spatial polynomial. Boole's
    /// five-point rule integrates the squared quadratic on each arc.
    pub fn optical(&self, t: f64) -> f64 {
        self.square_distance(None, t)
    }

    /// Half the integral of the squared difference of the whole light.
    pub fn distance(&self, other: &Self, t: f64) -> f64 {
        assert_eq!(self.length(), other.length());
        self.square_distance(Some(other), t)
    }

    fn square_distance(&self, other: Option<&Self>, t: f64) -> f64 {
        let mut sum = 0.;
        let mut cuts = vec![0., self.length()];
        for i in 0..self.knots.len() {
            for r in [-t, t] {
                cuts.push((i as f64 + r).rem_euclid(self.length()));
            }
        }
        sections(&mut cuts, |a, b| {
            let f = |i: f64| {
                let x = a + (b - a) * (i / 4.);
                let d = self.light(x, t) - other.map_or(0., |w| w.light(x, t));
                d * d
            };
            sum += (b - a) * (7. * (f(0.) + f(4.)) + 32. * (f(1.) + f(3.)) + 12. * f(2.)) / 180.;
        });
        sum
    }

    /// Signed optical energy difference (self minus reference) at the first
    /// blackout plus s. This instrument takes a local elapsed time. It needs
    /// two balanced integer drawings of identical pointwise magnitude.
    /// For s <= 1/2, the only unequal contributions are in disjoint
    /// neighbourhoods of zeroes. Each involves just two adjacent slopes.
    pub fn gap_after_dark(&self, reference: &Self, s: f64) -> Result<f64, &'static str> {
        if self.length() != reference.length()
            || self.integral() != 0.
            || reference.integral() != 0.
            || !(0. ..=0.5).contains(&s)
        {
            return Err("equal periods, balanced motion and flight in [0,1/2] required");
        }
        let n = self.knots.len();
        let mut sum = 0.;
        for i in 0..n {
            let (a, b) = (&self.knots, &reference.knots);
            let l = (i + n - 1) % n;
            let r = (i + 1) % n;
            if a[i].abs() != b[i].abs() || a[i].fract() != 0. || a[i] * a[r] != b[i] * b[r] {
                return Err("pointwise magnitude or integer constraint violated");
            }
            if a[i] == 0. {
                sum += a[l] * a[r] - b[l] * b[r]
            }
        }
        let gap = sum * s.powi(5) / (15. * (self.half() + s).powi(2));
        if s > 0. && sum != 0. && !gap.is_normal() {
            return Err("gap outside normal range");
        }
        Ok(gap)
    }

    /// A deliberately discrete velocity control.
    pub fn comb(&self, x: f64, t: f64, n: usize) -> f64 {
        assert!(n > 0);
        (0..n)
            .map(|j| {
                let c = (2. * j as f64 + 1. - n as f64) / n as f64;
                self.at(x - c * t)
            })
            .sum::<f64>()
            / n as f64
    }
}

// Intersections of x - speed*c with integer lines in an angular slice.
// These functions enumerate finite drawings, never elapsed clock ticks.
pub(crate) fn crossings(cuts: &mut Vec<f64>, x: f64, speed: f64) {
    assert!(x.is_finite() && x.abs() <= 1e9 && speed.abs() <= 1e5);
    if speed == 0. {
        return;
    }
    for k in (x - speed.abs()).ceil() as i64..=(x + speed.abs()).floor() as i64 {
        let c = (x - k as f64) / speed;
        if c.abs() < 1. {
            cuts.push(c)
        }
    }
}

pub(crate) fn sections(cuts: &mut [f64], mut f: impl FnMut(f64, f64)) {
    cuts.sort_unstable_by(f64::total_cmp);
    for w in cuts.windows(2) {
        if w[0] < w[1] {
            f(w[0], w[1]);
        }
    }
}
