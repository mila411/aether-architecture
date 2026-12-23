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
    v.iter()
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
        .collect()
}

/// Count closed affine pieces touching an absolute minimum of the
/// primitive of u minus its mean. A single minimum can touch two pieces.
pub(crate) fn surviving(arcs: &[Arc]) -> Option<usize> {
    let w = integers(arcs.iter().map(|a| a.width))?;
    let v = integers(arcs.iter().flat_map(|a| [a.start, a.finish]))?;
    let mut len = 0i128;
    let mut integral = 0i128;
    for (&width, p) in w.iter().zip(v.chunks_exact(2)) {
        len = len.checked_add(width)?;
        integral = integral.checked_add(width.checked_mul(p[0].checked_add(p[1])?)?)?;
    }
    let centre = |x: i128| x.checked_mul(len)?.checked_mul(2)?.checked_sub(integral);
    let mut height = 0i128;
    let mut best: Option<(i128, i128)> = None;
    let mut count = 0usize;
    for (&width, p) in w.iter().zip(v.chunks_exact(2)) {
        let (a, b) = (centre(p[0])?, centre(p[1])?);
        if a <= 0 && b >= 0 {
            let den = b.checked_sub(a)?.max(1);
            let num = height
                .checked_mul(den)?
                .checked_sub(width.checked_mul(a.checked_mul(a)?)?)?;
            let order = match best {
                None => Ordering::Less,
                Some((u, d)) => num.checked_mul(d)?.cmp(&u.checked_mul(den)?),
            };
            match order {
                Ordering::Less => {
                    best = Some((num, den));
                    count = 1;
                }
                Ordering::Equal => count += 1,
                Ordering::Greater => {}
            }
        }
        height = height.checked_add(width.checked_mul(a.checked_add(b)?)?)?;
    }
    (height == 0 && count > 0).then_some(count)
}
