//! Checked binary arithmetic for section impulses and the final balance.
//! A binary64 comparison of two separately rounded sums was creating
//! finite strokes on a tail that only approaches its price at infinity.
use crate::Field;

// Integer times 2^exponent, stripped of factors of two. A checked
// failure never becomes a comparison result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dyadic(i128, i32);
impl Dyadic {
    fn new(n: i128, e: i32) -> Self {
        if n == 0 {
            return Self(0, 0);
        }
        let k = n.trailing_zeros();
        Self(n >> k, e + k as i32)
    }
    pub(crate) fn value(self) -> Option<f64> {
        if self.0 == 0 {
            return Some(0.);
        }
        let v = self.0 as f64 * 2f64.powi(self.1);
        (v != 0. && v.is_finite()).then_some(v)
    }
    pub(crate) fn of(x: f64) -> Self {
        let b = x.to_bits();
        let exp = ((b >> 52) & 2047) as i32;
        let mut m = i128::from(b & ((1 << 52) - 1));
        if exp > 0 {
            m |= 1 << 52;
        }
        Self::new(if x < 0. { -m } else { m }, exp.max(1) - 1075)
    }
    pub(crate) fn mul(self, b: Self) -> Option<Self> {
        Some(Self::new(self.0.checked_mul(b.0)?, self.1 + b.1))
    }
    fn times(self, n: i128) -> Option<Self> {
        self.mul(Self::new(n, 0))
    }
    pub(crate) fn add(self, b: Self) -> Option<Self> {
        if self.0 == 0 {
            return Some(b);
        }
        if b.0 == 0 {
            return Some(self);
        }
        if self.1 > b.1 {
            return b.add(self);
        }
        let d = b.1 - self.1;
        if d >= 127 {
            return None;
        }
        let rhs = b.0.checked_mul(1i128 << d)?;
        Some(Self::new(self.0.checked_add(rhs)?, self.1))
    }
    pub(crate) fn sub(self, b: Self) -> Option<Self> {
        self.add(Self(b.0.checked_neg()?, b.1))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Energy(Dyadic, Dyadic);
impl Energy {
    // Excess above uniform drift = (4 L S - 3 P²)/(24 L).
    // S is six times kinetic energy, P twice the momentum.
    pub fn of(u: &Field) -> Option<Self> {
        let (mut l, mut s, mut p) = (Dyadic(0, 0), Dyadic(0, 0), Dyadic(0, 0));
        for a in u.parts() {
            let w = Dyadic::of(a.width);
            let x = Dyadic::of(a.start);
            let y = Dyadic::of(a.finish);
            l = l.add(w)?;
            p = p.add(w.mul(x.add(y)?)?)?;
            let v = x.mul(x)?.add(x.mul(y)?)?.add(y.mul(y)?)?;
            s = s.add(w.mul(v)?)?;
        }
        Some(Self(
            l.mul(s)?.times(4)?.sub(p.mul(p)?.times(3)?)?,
            l.times(24)?,
        ))
    }
    // Remaining *field* energy when this price would be paid.
    pub fn remainder(self, fraction: f64, price: f64, n: usize) -> Option<f64> {
        let share = Dyadic::of(fraction);
        let paid = Dyadic::of(price).times(n as i128)?;
        let r = self.0.mul(share)?.sub(self.1.mul(paid)?)?;
        if r.0 == 0 {
            return Some(0.);
        }
        let d = self.1.mul(share)?;
        let v = r.0 as f64 / d.0 as f64 * 2f64.powi(r.1 - d.1);
        (v.is_finite() && v != 0.).then_some(v)
    }
}
