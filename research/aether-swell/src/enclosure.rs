//! An independent, outward-rounded lifetime bound for fixed regions of
//! the shaft experiment. No sampling of a parameter box, no dependence
//! on an integrator or the host math library. The only time partition
//! here belongs to the proof. All arithmetic is nonnegative.
use crate::Result;
pub const SCALE: u128 = 100_000_000_000_000;
const END: u128 = 24;
#[derive(Clone, Copy, Debug)]
pub struct Interval {
    pub low: u128,
    pub high: u128,
}
type I = Interval;
const ZERO: I = I { low: 0, high: 0 };
const ONE: I = I {
    low: SCALE,
    high: SCALE,
};

impl I {
    fn rational(n: u128, d: u128) -> Self {
        let x = n.checked_mul(SCALE).unwrap();
        Self {
            low: x / d,
            high: x.div_ceil(d),
        }
    }
    fn whole(n: u128) -> Self {
        Self::rational(n, 1)
    }
    fn span(a: Self, b: Self) -> Self {
        Self {
            low: a.low.min(b.low),
            high: a.high.max(b.high),
        }
    }
    fn plus(self, b: Self) -> Self {
        Self {
            low: self.low.checked_add(b.low).unwrap(),
            high: self.high.checked_add(b.high).unwrap(),
        }
    }
    fn minus(self, b: Self) -> Self {
        Self {
            low: self.low.checked_sub(b.high).unwrap(),
            high: self.high.checked_sub(b.low).unwrap(),
        }
    }
    fn times(self, b: Self) -> Self {
        Self {
            low: self.low.checked_mul(b.low).unwrap() / SCALE,
            high: self.high.checked_mul(b.high).unwrap().div_ceil(SCALE),
        }
    }
    fn over(self, b: Self) -> Self {
        Self {
            low: self.low.checked_mul(SCALE).unwrap() / b.high,
            high: self.high.checked_mul(SCALE).unwrap().div_ceil(b.low),
        }
    }
    fn square(self) -> Self {
        self.times(self)
    }
    fn root(self) -> Self {
        let lower = self.low.checked_mul(SCALE).unwrap().isqrt();
        let u = self.high.checked_mul(SCALE).unwrap();
        let s = u.isqrt();
        Self {
            low: lower,
            high: s + u128::from(s * s < u),
        }
    }
    /// exp(-x). Enclose the alternating series at x/32 in [0,3/4]
    /// between partial sums of degree 15 and 16. Then square five times.
    fn decay(self) -> Self {
        let r = self.over(Self::whole(32));
        assert!(r.high <= 3 * SCALE / 4);
        let mut sum = ONE;
        let mut term = ONE;
        for i in 1..=15 {
            term = term.times(r).over(Self::whole(i));
            sum = if i % 2 == 1 {
                sum.minus(term)
            } else {
                sum.plus(term)
            };
        }
        let upper = sum.plus(term.times(r).over(Self::whole(16)));
        let mut value = Self::span(sum, upper);
        for _ in 0..5 {
            value = value.square()
        }
        value
    }
    fn extend(self, tail: Self) -> Self {
        Self {
            low: self.low,
            high: self.high.checked_add(tail.high).unwrap(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Nominal,
    Box,
    Weak,
    Heavy,
    Long,
}
#[derive(Clone, Copy, Debug)]
pub struct Certificate {
    pub first_by_four: Interval,
    pub first: Interval,
    pub second: Interval,
    pub locked_second: Interval,
}
fn speed(t: I, z: I) -> I {
    let power = I::whole(2).times(t.square().times(t.decay()).square());
    power
        .times(I::whole(2))
        .over(ONE.plus(ONE.plus(I::whole(4).times(z).times(power)).root()))
}
fn incident(t: I) -> I {
    let u = t.plus(I::rational(1, 2));
    u.square()
        .times(u.times(I::rational(2, 5)).decay())
        .over(I::whole(5))
}

/// Rational parameters are specified in thousandths. Speed rises
/// to t=2 then falls for every impedance. The second amplitude peaks
/// at 9/2. Enclose each range on the entire panel including both
/// parameter endpoints. The proof uses four channels of nonnegative
/// sums with a common upper tail.
pub fn prove(region: Region, subdivisions: u32) -> Result<Certificate> {
    if !matches!(subdivisions, 64 | 128 | 256 | 512 | 1024) {
        return Err("use a supported proof grid");
    }
    let n = u128::from(subdivisions);
    let (zl, zh, dl, dh, pl, ph, sl, sh) = match region {
        Region::Box => (980, 1020, 4000, 4040, 890, 910, 448, 452),
        Region::Nominal => (1000, 1000, 4000, 4000, 900, 900, 450, 450),
        Region::Weak => (100, 100, 4000, 4000, 900, 900, 450, 450),
        Region::Heavy => (3000, 3000, 4000, 4000, 900, 900, 450, 450),
        Region::Long => (1000, 1000, 10000, 10000, 900, 900, 450, 450),
    };
    let m = |x| I::rational(x, 1000);
    let z = I::span(m(zl), m(zh));
    let p = I::span(m(pl), m(ph));
    let s = I::span(m(sl), m(sh));
    let step = I::rational(1, n);
    let peak = I::rational(9, 2);
    let mut first_by_four = ZERO;
    let mut first = ZERO;
    let mut vv = ZERO;
    let mut vb = ZERO;
    let mut prev = ZERO;
    for i in 0..n * END {
        let l = I::rational(i, n);
        let r = I::rational(i + 1, n);
        let next = speed(r, z);
        // A panel never straddles 2. Endpoints enclose its speed.
        let v = I::span(prev, next);
        prev = next;
        let a = l.plus(m(dl));
        let b = r.plus(m(dh));
        let mut ray = I::span(incident(a), incident(b));
        if a.low <= peak.high && b.high >= peak.low {
            ray = I::span(ray, incident(peak))
        }
        first = first.plus(v.times(step));
        if i + 1 == 4 * n {
            first_by_four = first
        }
        vv = vv.plus(v.square().times(step));
        vb = vb.plus(v.times(ray).times(step));
    }
    // Integral of 2 t^4 exp(-2t) beyond END. Both v and b are below
    // one on this tail. The speed is at most the incident power.
    let tail_factor = END.pow(4) + 2 * END.pow(3) + 3 * END.pow(2) + 3 * END;
    let tail = I::whole(END)
        .decay()
        .square()
        .times(I::rational(2 * tail_factor + 3, 2));
    let locked_second = s
        .times(I::rational(2797, 640))
        .times(I::rational(2, 5).decay());
    let extra = ONE.minus(s).times(z).times(vv.extend(tail));
    let loss = I::whole(2)
        .times(p)
        .times(s.times(ONE.minus(s)).times(z).root())
        .times(vb.extend(tail));
    let second = locked_second.plus(extra).minus(loss);
    Ok(Certificate {
        first_by_four,
        first: first.extend(tail),
        second,
        locked_second,
    })
}
