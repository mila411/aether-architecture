//! Exact check for the *last* finite loss of a piece. It supplies no
//! event time. Conservation of the minima of the centred primitive is
//! used only to distinguish a tie from a very distant intersection.
use crate::Arc;
use std::cmp::Ordering;

// Every finite binary64 number is a signed integer times a power of two.
// Use the smallest common dyadic unit that fits these data. The fallback
// is an undecided certificate, never a rounded vote for an infinite wait.
fn integers(values: impl Iterator<Item = f64>) -> Option<Vec<i128>> {
    let v = values
        .map(|x| {
            if x == 0. {
                return (0i128, 0);
            }
            let bits = x.abs().to_bits();
            let e = (bits >> 52) as i32;
            let mut m = bits & ((1u64 << 52) - 1);
            if e > 0 {
                m |= 1u64 << 52;
            }
            let shift = m.trailing_zeros();
            let n = i128::from(m >> shift);
            (if x < 0. { -n } else { n }, e.max(1) + shift as i32)
        })
        .collect::<Vec<_>>();
    let base = v
        .iter()
        .filter(|p| p.0 != 0)
        .map(|p| p.1)
        .min()
        .unwrap_or(0);
    let mut scaled = v
        .iter()
        .map(|&(i, e)| {
            if i == 0 {
                return Some(0);
            }
            let shift = (e - base) as u32;
            if shift >= 127 {
                return None;
            }
            i.checked_mul(1i128 << shift)
        })
        .collect::<Option<Vec<_>>>()?;
    reduce(&mut scaled)?;
    Some(scaled)
}

// Equal sample spacings may have an odd common factor of 53 bits.
// It has no effect on a comparison of actions.
fn reduce(values: &mut [i128]) -> Option<()> {
    let mut d = 0;
    for &v in values.iter() {
        let mut k = v.checked_abs()?;
        while k != 0 {
            (d, k) = (k, d % k);
        }
        if d == 1 {
            return Some(());
        }
    }
    if d > 1 {
        for a in values {
            *a /= d;
        }
    }
    Some(())
}

// Compare rational heights with positive denominators without forming
// either cross product. Remainders are nonnegative even below zero.
fn compare((mut a, mut b): (i128, i128), (mut c, mut d): (i128, i128)) -> Ordering {
    let mut reverse = false;
    loop {
        let mut order = a.div_euclid(b).cmp(&c.div_euclid(d));
        let r = a.rem_euclid(b);
        let s = c.rem_euclid(d);
        if order == Ordering::Equal && (r == 0 || s == 0) {
            order = r.cmp(&s);
        }
        if order != Ordering::Equal || r == 0 {
            return if reverse { order.reverse() } else { order };
        }
        (a, b, c, d) = (b, r, d, s);
        reverse = !reverse;
    }
}

/// Count closed affine pieces touching an absolute minimum of the
/// primitive of u minus its mean. A single minimum can touch two pieces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Certificate {
    pub count: usize,
    // Store the mean as a sum so subtraction of a nearby velocity
    // retains the small offset that drives a late crossing.
    pub anchor: f64,
    pub offset: f64,
}
impl Certificate {
    pub fn relative(self, c: f64) -> f64 {
        (self.anchor - c) + self.offset
    }
}

pub(crate) fn surviving(arcs: &[Arc]) -> Option<Certificate> {
    integers_only(arcs).or_else(|| {
        zero_mean(arcs).map(|count| Certificate {
            count,
            anchor: 0.,
            offset: 0.,
        })
    })
}

fn integers_only(arcs: &[Arc]) -> Option<Certificate> {
    let w = integers(arcs.iter().map(|a| a.width))?;
    let v = integers(arcs.iter().flat_map(|a| [a.start, a.finish]))?;
    let mut len = 0i128;
    let mut integral = 0i128;
    for (&width, p) in w.iter().zip(v.chunks_exact(2)) {
        len = len.checked_add(width)?;
        integral = integral.checked_add(width.checked_mul(p[0].checked_add(p[1])?)?)?;
    }
    let centre = |x: i128| {
        if integral == 0 {
            Some(x)
        } else {
            x.checked_mul(len)?.checked_mul(2)?.checked_sub(integral)
        }
    };
    let mut centred = v.iter().copied().map(centre).collect::<Option<Vec<_>>>()?;
    let (anchor, offset) = if integral == 0 {
        (0., 0.)
    } else {
        let (j, &near) = centred
            .iter()
            .enumerate()
            .min_by_key(|(_, x)| x.unsigned_abs())?;
        let k = v.iter().position(|&x| x != 0)?;
        let value = |i: usize| {
            if i % 2 == 0 {
                arcs[i / 2].start
            } else {
                arcs[i / 2].finish
            }
        };
        let unit = value(k) / v[k] as f64;
        let offset = (-(near as f64) / (2. * len as f64)) * unit;
        if !offset.is_finite() || (near != 0 && offset == 0.) {
            return None;
        }
        (value(j), offset)
    };
    reduce(&mut centred)?;
    let mut height = 0i128;
    let mut best: Option<(i128, i128, i128)> = None;
    let mut count = 0usize;
    for (&width, p) in w.iter().zip(centred.chunks_exact(2)) {
        let (a, b) = (p[0], p[1]);
        if a <= 0 && b >= 0 {
            // Store an integer height minus a proper fraction.
            // Multiplying the accumulated height by the local slope
            // denominator can needlessly overflow at a tiny drift.
            let (whole, rem, den) = if a == 0 {
                (height, 0, 1)
            } else if b == 0 {
                (height.checked_add(width.checked_mul(a)?)?, 0, 1)
            } else {
                let d = b.checked_sub(a)?;
                let n = width.checked_mul(a.checked_mul(a)?)?;
                (height.checked_sub(n / d)?, n % d, d)
            };
            let order = match best {
                None => Ordering::Less,
                Some((h, r, d)) => whole.cmp(&h).then_with(|| compare((r, d), (rem, den))),
            };
            match order {
                Ordering::Less => {
                    best = Some((whole, rem, den));
                    count = 1;
                }
                Ordering::Equal => count += 1,
                Ordering::Greater => {}
            }
        }
        height = height.checked_add(width.checked_mul(a.checked_add(b)?)?)?;
    }
    (height == 0 && count > 0).then_some(Certificate {
        count,
        anchor,
        offset,
    })
}

// When one common fixed-point scale is too wide, try a second,
// deliberately restricted certificate. Only profiles whose doubled
// primitive can be accumulated *exactly* and closes at zero qualify.
fn sum(a: f64, b: f64) -> Option<f64> {
    let (big, small) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
    let s = big + small;
    (s.is_finite() && s - big == small).then_some(s)
}

fn product(a: f64, b: f64) -> Option<f64> {
    // These bounds keep even the least nonzero product residual
    // normal. A fused multiply-add then detects every inexact product.
    let ok = |n: f64| n == 0. || (2f64.powi(-400)..=2f64.powi(400)).contains(&n.abs());
    if !ok(a) || !ok(b) {
        return None;
    }
    let p = a * b;
    (a.mul_add(b, -p) == 0.).then_some(p)
}

fn zero_mean(arcs: &[Arc]) -> Option<usize> {
    let (mut height, mut low, mut count) = (0., f64::INFINITY, 0);
    for a in arcs {
        let change = product(a.width, sum(a.start, a.finish)?)?;
        let end = sum(height, change)?;
        if a.start <= 0. && a.finish >= 0. {
            let value = if a.start == 0. {
                height
            } else if a.finish == 0. {
                end
            } else {
                // The interior zero is accepted only if its distance
                // from the left endpoint is exactly representable.
                let delta = sum(a.finish, -a.start)?;
                let rise = product(-a.start, a.width)?;
                let x = rise / delta;
                if product(x, delta)? != rise {
                    return None;
                }
                sum(height, product(x, a.start)?)?
            };
            if value < low {
                low = value;
                count = 1;
            } else if value == low {
                count += 1;
            }
        }
        height = end;
    }
    (height == 0. && count > 0).then_some(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_fallback_accepts_no_rounded_cancellation() {
        assert_eq!(sum(1., 2f64.powi(-54)), None);
        assert_eq!(product(1. + f64::EPSILON, 1. + f64::EPSILON), None);
        assert_eq!(product(2f64.powi(-600), 2f64.powi(-600)), None);
        assert_eq!(sum(0.25, -0.5), Some(-0.25));
        assert_eq!(product(0.25, -0.5), Some(-0.125));
        for profile in crate::Cascade::ALL {
            for k in 1..=12 {
                let u = profile.truncate(k).unwrap();
                assert_eq!(
                    zero_mean(u.parts()),
                    integers_only(u.parts()).map(|x| x.count)
                );
            }
        }
    }
}
