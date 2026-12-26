//! Directed integer enclosures. No floating point, transcendental
//! library, floating trajectory or archived sample enters these bounds.
use crate::Result;
use std::ops::{Add, Div, Mul, Neg, Sub};

pub const SCALE: i128 = 100_000_000_000_000;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Bound {
    pub lo: i128,
    pub hi: i128,
}
fn num(n: i128) -> Bound {
    let x = n.checked_mul(SCALE).unwrap();
    Bound { lo: x, hi: x }
}
impl Bound {
    fn widen(self, d: i128) -> Self {
        assert!(d >= 0);
        Self {
            lo: self.lo.checked_sub(d).unwrap(),
            hi: self.hi.checked_add(d).unwrap(),
        }
    }
    fn mag(self) -> i128 {
        self.lo
            .checked_abs()
            .unwrap()
            .max(self.hi.checked_abs().unwrap())
    }
    fn quotient(lo: i128, hi: i128, d: i128) -> Self {
        assert!(d > 0);
        Self {
            lo: lo.div_euclid(d),
            hi: hi.div_euclid(d) + i128::from(hi.rem_euclid(d) != 0),
        }
    }
}
impl Add for Bound {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self {
            lo: self.lo.checked_add(b.lo).unwrap(),
            hi: self.hi.checked_add(b.hi).unwrap(),
        }
    }
}
impl Sub for Bound {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + (-b)
    }
}
impl Neg for Bound {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            lo: self.hi.checked_neg().unwrap(),
            hi: self.lo.checked_neg().unwrap(),
        }
    }
}
impl Mul for Bound {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let p = [
            self.lo.checked_mul(b.lo).unwrap(),
            self.lo.checked_mul(b.hi).unwrap(),
            self.hi.checked_mul(b.lo).unwrap(),
            self.hi.checked_mul(b.hi).unwrap(),
        ];
        Self::quotient(*p.iter().min().unwrap(), *p.iter().max().unwrap(), SCALE)
    }
}
impl Div<i128> for Bound {
    type Output = Self;
    fn div(self, d: i128) -> Self {
        Self::quotient(self.lo, self.hi, d)
    }
}

// Divide the angle by 16, use alternating series on [-1,1] and
// double four times. The next omitted terms bound each truncation.
fn trig(t: Bound) -> (Bound, Bound) {
    let x = t / 16;
    assert!(x.mag() <= SCALE);
    let a = -(x * x);
    let (mut s, mut c) = (x, num(1));
    let (mut u, mut v) = (x, num(1));
    for i in 1..=8 {
        u = u * a / (2 * i * (2 * i + 1));
        v = v * a / (2 * i * (2 * i - 1));
        s = s + u;
        c = c + v;
    }
    s = s.widen((u * a / (18 * 19)).mag());
    c = c.widen((v * a / (18 * 17)).mag());
    for _ in 0..4 {
        (s, c) = (num(2) * s * c, c * c - s * s);
    }
    (s, c)
}

fn rates(x: Bound) -> [Bound; 4] {
    let r = num(6) * x * (num(1) - x) / 5;
    let v = num(3) * (num(1) - num(2) * x) / 20;
    let w = num(5) * x * x * x * (num(-60) + x * (num(195) + x * (num(-204) + num(70) * x)));
    let t = num(40) * x * x * x * x * (num(-15) + x * (num(39) + x * (num(-34) + num(10) * x)));
    let k = num(7350) / 144;
    let (s, c) = trig(t / 2 + k * x * (x / 2 - num(3) / 7));
    let d = w / 2 + k * (x - num(3) / 7) / 8;
    let b = v * c - r * d * s;
    let j = v * s + r * d * c;
    let g = r * (w - d) * c - v * s;
    let f = r * (w - d) * s + v * c;
    [b * b, j * j, (g + f) * (g + f) / 2, (g - f) * (g - f) / 2]
}

/// Composite midpoint plus the uniform second derivative bound in
/// BOUNDS.md. Order is B, C, sum, difference for the positive stroke.
fn stroke(n: i128) -> [Bound; 4] {
    let mut values = [num(0); 4];
    for i in 0..n {
        for (sum, x) in values.iter_mut().zip(rates(num(2 * i + 1) / (2 * n))) {
            *sum = *sum + x;
        }
    }
    let error = (num(8 * 64000) / (24 * n * n)).hi;
    values.map(|y| (num(8) * y / n).widen(error))
}

// X,Y in the frame of the straight ray, angular speed, sin(2θ),
// cos(2θ), and the integrated difference in downstream travel.
type Row = [Bound; 6];
const ORDER: usize = 5;
fn product(p: &[Row; ORDER + 1], k: usize, i: usize, j: usize) -> Bound {
    (0..=k).fold(num(0), |v, h| v + p[h][i] * p[k - h][j])
}
fn coeff(y: Row) -> [Row; ORDER + 1] {
    let mut p = [[num(0); 6]; ORDER + 1];
    p[0] = y;
    let mut radius = [num(0); ORDER];
    for k in 0..ORDER {
        radius[k] = product(&p, k, 0, 0) + product(&p, k, 1, 1);
        let drag = (0..=k).fold(num(0), |v, h| v + radius[h] * p[k - h][2]);
        let one = if k == 0 { num(1) } else { num(0) };
        p[k + 1] = [
            one - product(&p, k, 2, 1),
            product(&p, k, 2, 0),
            -num(100) * (num(2) * p[k][1] + drag) / 7,
            num(2) * product(&p, k, 2, 4),
            -num(2) * product(&p, k, 2, 3),
            p[k][3],
        ]
        .map(|x| x / (k + 1) as i128);
    }
    p
}

fn step(y: Row, n: i128) -> Result<Row> {
    let margin = SCALE / 4;
    let tube = coeff(y.map(|x| x.widen(margin)));
    // A first exit would take longer than this step, coordinate by coordinate.
    if tube[1].iter().any(|f| (*f / n).mag() >= margin) {
        return Err("Taylor tube failed");
    }
    let p = coeff(y);
    Ok(std::array::from_fn(|i| {
        let mut a = tube[ORDER][i];
        for k in (0..ORDER).rev() {
            a = p[k][i] + a / n
        }
        a
    }))
}

#[derive(Clone, Copy, Debug)]
pub struct Certificate {
    pub prior: [Bound; 4],
    pub short: [[Bound; 2]; 2],
    pub long: [[Bound; 2]; 2],
    /// Sign of the difference of final progress relative to
    /// outstanding work, multiplied by both positive deficits.
    pub static_race: [Bound; 2],
}

/// Rows follow the positive then negative preparation. A passage at
/// the short cut precedes any passage strictly beyond that cut.
pub fn certify() -> Result<Certificate> {
    let prior = stroke(8192);
    let [b, c, _, _] = prior;
    let n = 1000;
    let mut y = [num(0), num(0), num(5), num(0), num(1), num(0)];
    let totals = |t: Bound, d: Bound| [d, -d].map(|x| [b + (t + x) / 2, c + (t - x) / 2]);
    let mut short = [[num(0); 2]; 2];
    for k in 1..=n {
        y = step(y, n)?;
        if k == 3 * n / 10 {
            short = totals(num(k) / n, y[5])
        }
    }
    let long = totals(num(1), y[5]);
    let static_race = long.map(|[x, z]| (x - b) * (num(1) - c) - (z - c) * (num(1) - b));
    if prior.iter().any(|x| x.lo <= 0 || x.hi >= SCALE)
        || short[0][0].lo <= SCALE
        || short[0][1].hi >= SCALE
        || short[1][1].lo <= SCALE
        || short[1][0].hi >= SCALE
        || long
            .iter()
            .flatten()
            .any(|x| x.lo <= SCALE || x.hi >= 2 * SCALE)
        || long[0][0].hi >= long[0][1].lo
        || long[1][1].hi >= long[1][0].lo
        || static_race[0].hi >= 0
        || static_race[1].lo <= 0
    {
        return Err("unresolved race");
    }
    Ok(Certificate {
        prior,
        short,
        long,
        static_race,
    })
}

/// Uniform bounds for either axial inquiry, both handednesses, and
/// every strictly positive amplitude up to 1/8. See BOUNDS.md.
#[derive(Clone, Copy, Debug)]
pub struct Weak {
    pub offset_error: Bound,
    pub in_light_ceiling: Bound,
    pub selected_floor: Bound,
    pub other_ceiling: Bound,
}
impl Certificate {
    pub fn weak(&self) -> Result<Weak> {
        let l = num(315) / 1000; // upper bound on pi/10
        let e2 = num(1) / 64;
        let im = num(100) / 7;
        let speed = num(5) + e2 * l * l * im;
        let slow = num(5) - e2 * im * (l * l + speed * l * l * l / 3);
        let offset_error = e2 * im * (l * l * l * l / 12 + speed * l * l * l * l * l / 60);
        // Both leading lengths exceed 0.117. Normalized amplitude
        // errors below 0.00025 leave over 99% in the intended exit.
        if offset_error.hi >= SCALE / 4000
            || slow.lo <= 0
            || self.prior[2..]
                .iter()
                .any(|m| m.lo < 39 * SCALE / 100 || m.hi > 47 * SCALE / 100)
        {
            return Err("unresolved preparation or weak inquiry");
        }
        let total = num(1) + l * speed;
        let in_light_ceiling = num(47) / 100 + e2 * l * total * total;
        let selected_floor = num(39) / 100 + num(7) * slow * slow * num(99) / 20000;
        let other_ceiling = in_light_ceiling + num(7) * speed * speed / 20000;
        if selected_floor.lo <= SCALE || other_ceiling.hi >= SCALE {
            return Err("unresolved weak release");
        }
        Ok(Weak {
            offset_error,
            in_light_ceiling,
            selected_floor,
            other_ceiling,
        })
    }
}

/// Upper or lower bounds on sum work at two *absolute* ages. They
/// bracket the whole-turn time even before fitting a numerical amplitude.
#[derive(Clone, Copy, Debug)]
pub struct Dated {
    pub old_ceiling_at_20000: Bound,
    pub old_floor_at_50000: Bound,
    pub slow_ceiling_at_50000: Bound,
    pub fast_floor_at_20000: Bound,
}
impl Certificate {
    pub fn dated(&self) -> Result<Dated> {
        let weak = self.weak()?;
        let z = num(1023) / 1024;
        let r = num(6) * z * (num(1) - z) / 5;
        let w = num(5) * z * z * z * (num(-60) + z * (num(195) + z * (num(-204) + num(70) * z)));
        let angle =
            num(40) * z * z * z * z * (num(-15) + z * (num(39) + z * (num(-34) + num(10) * z)));
        let (s, c) = trig(angle / 2 + num(7350) * z * (z / 2 - num(3) / 7) / 144);
        let energy = num(7) * w * w / 200;
        let release = energy * (s + c) * (s + c) / 2;
        let other = energy * (s - c) * (s - c) / 2;
        let rate = num(200) * r * r / 7;
        let elapsed = |age| num(age) - z * num(8);
        let upper = |x: Bound| x - x * x / 2 + x * x * x / 6;
        let low = num(77) / 100; // 1-exp(-1.8) > 1-1/(1+1.8+1.8²/2) > 0.77
        let old_ceiling_at_20000 = self.prior[2] + release * upper(rate * elapsed(20000));
        let old_floor_at_50000 = self.prior[2] - num(201 * 201) / (10000 * 128) + low * release;
        // For reversal |q| / amplitude lies in [0.116,0.118]. Bound
        // the leading norm by squaring (2-sqrt(2))/5, then apply the
        // uniform displacement error. Energy can grow by at most the
        // incoming energy left over after the two radial powers.
        let slow_x = num(200 * 118 * 118 * 50000) / (7 * 1000000 * 256 * 256);
        let fast_x = num(200 * 116 * 116 * 19990) / (7 * 1000000 * 64 * 64);
        let maximum = num(7) / 8 + num(315) / (1000 * 64);
        let slow_ceiling_at_50000 = weak.in_light_ceiling + maximum * upper(slow_x);
        let fast_floor_at_20000 = num(39) / 100 + low * (weak.selected_floor - num(39) / 100);
        if (rate * elapsed(50000)).lo <= 18 * SCALE / 10
            || fast_x.lo <= 18 * SCALE / 10
            || (other + self.prior[3]).hi >= SCALE
            || (release + self.prior[2]).hi >= 2 * SCALE
            || self.prior[..2]
                .iter()
                .any(|p| (*p + num(315) / (1000 * 64)).hi >= SCALE)
            || (weak.in_light_ceiling + maximum).hi >= 2 * SCALE
            || old_ceiling_at_20000.hi >= SCALE
            || old_floor_at_50000.lo <= SCALE
            || slow_ceiling_at_50000.hi >= SCALE
            || fast_floor_at_20000.lo <= SCALE
        {
            return Err("dated comparison unresolved");
        }
        Ok(Dated {
            old_ceiling_at_20000,
            old_floor_at_50000,
            slow_ceiling_at_50000,
            fast_floor_at_20000,
        })
    }
}
