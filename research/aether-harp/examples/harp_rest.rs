#![forbid(unsafe_code)]
//! An integer enclosure of the scatter following a binary64 dark section.
//! Two real material parameters are left free. See REST.md for the proof.
//! The final ordinary launch below is a separate check at the box centre.
use aether_harp::{lab::Lab, Harp, Setup, Spring};
use std::{
    env,
    fmt::Write,
    fs,
    ops::{Add, Mul, Neg, Sub},
    path::PathBuf,
};
const S: i128 = 1 << 88;
const LIMIT: i128 = 1 << 106;
const ZERO: A = A {
    c: 0,
    x: 0,
    y: 0,
    r: 0,
};
const ONE: A = A { c: S, ..ZERO };
const H: A = A { c: S / 32, ..ZERO };
const Y: A = A { c: S / 8, ..ZERO };

// floor(ab/S). Arithmetic right shift rounds towards negative infinity.
// With both operands below 2^106 in absolute value the high halves
// fit in 63 signed bits plus sign. Each cross term is below 2^106.
fn down(a: i128, b: i128) -> i128 {
    assert!(a.abs() < LIMIT && b.abs() < LIMIT);
    let mask = (1 << 44) - 1;
    let (u, v) = (a >> 44, b >> 44);
    let (i, j) = (a & mask, b & mask);
    let cross = u * j + v * i;
    u * v + (cross >> 44) + ((((cross & mask) << 44) + i * j) >> 88)
}
fn up(a: i128, b: i128) -> i128 {
    -down(-a, b)
}

// Represents (c + x X + y Y + e)/S for every |X|,|Y|<=1, |e|<=r.
// X,Y are shared across all cells and times. Each residual is independent.
#[derive(Clone, Copy, Debug)]
struct A {
    c: i128,
    x: i128,
    y: i128,
    r: i128,
}
impl A {
    fn exact(v: i128) -> Self {
        assert!(v.abs() < LIMIT);
        Self { c: v, ..ZERO }
    }
    fn integer(v: i128) -> Self {
        Self::exact(v.checked_mul(S).unwrap())
    }
    fn binary(v: f64) -> Self {
        assert!(v.is_finite() && v.abs() < 1000.);
        let raw = v * S as f64;
        // Multiplication by this power of two is exact, including for subnormals.
        Self {
            c: raw as i128,
            r: i128::from(raw.fract() != 0.),
            ..ZERO
        }
    }
    fn width(self) -> i128 {
        self.x.abs() + self.y.abs() + self.r
    }
    fn mag(self) -> i128 {
        self.c.abs() + self.width()
    }
    fn lo(self) -> i128 {
        self.c - self.width()
    }
    fn hi(self) -> i128 {
        self.c + self.width()
    }
    fn inv(self) -> Self {
        // Any dyadic c with |1-c*a|<=1/2 works. The floating estimate
        // supplies a guess only, even if inaccurate. The check is integer.
        assert!(self.c.abs() > 0);
        let k = Self::exact(((S as f64) * (S as f64) / (self.c as f64)) as i128);
        let defect = ONE - k * self;
        let t = defect.mag();
        assert!(t <= S / 2);
        let mut q = k * (ONE + defect);
        q.r += up(2 * k.c.abs(), up(t, t));
        q
    }
}
impl Add for A {
    type Output = Self;
    fn add(self, v: Self) -> Self {
        assert!(self.mag() < LIMIT && v.mag() < LIMIT);
        Self {
            c: self.c + v.c,
            x: self.x + v.x,
            y: self.y + v.y,
            r: self.r + v.r,
        }
    }
}
impl Neg for A {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            c: -self.c,
            x: -self.x,
            y: -self.y,
            r: self.r,
        }
    }
}
impl Sub for A {
    type Output = Self;
    fn sub(self, v: Self) -> Self {
        self + (-v)
    }
}
impl Mul for A {
    type Output = Self;
    fn mul(self, v: Self) -> Self {
        if self.mag() == 0 || v.mag() == 0 {
            return ZERO;
        }
        assert!(self.mag() < LIMIT && v.mag() < LIMIT);
        Self {
            c: down(self.c, v.c),
            x: down(self.x, v.c) + down(v.x, self.c),
            y: down(self.y, v.c) + down(v.y, self.c),
            // Each of five rounded products above contributes <1 unit.
            r: 5 + up(self.c.abs(), v.r) + up(v.c.abs(), self.r) + up(self.width(), v.width()),
        }
    }
}

#[derive(Clone, Copy)]
struct Body {
    q: A,
    p: A,
}
impl Body {
    fn energy(self) -> A {
        let z = self.q * self.q - ONE;
        A::integer(4) * self.p * self.p + z * z
    }
}
const TWO: A = A { c: 2 * S, ..ZERO };
const EIGHTH: A = A { c: S / 8, ..ZERO };
struct Material {
    tau: A,
    scale: A,
    gear: A,
}
impl Material {
    // q is measured in d, p in omega*d. beta is h times the local gain.
    fn meet(&self, z: &mut Body, u: A) -> A {
        let beta = if u.mag() <= Y.c {
            ZERO
        } else {
            assert!(u.lo() > Y.c);
            H * self.gear * (ONE - Y * u.inv())
        };
        let v = self.tau;
        let q = z.q;
        let force = |s: A| EIGHTH * (q + s) * (q * q + s * s - TWO);
        let drive = if beta.mag() == 0 {
            ZERO
        } else {
            beta * u * self.scale.inv()
        };
        let rhs = TWO * z.p + drive;
        let denom = TWO + beta * beta;
        let inv = if beta.mag() == 0 {
            A::exact(S / 2)
        } else {
            denom.inv()
        };
        // The slope of F(m)=denom*m-rhs+tau*G(q,q+tau*m)
        // is >=2-tau^2/4>1. Thus |m| <= |F(0)|. Every subsequent
        // substitution contains that same root, without a stopping test.
        assert!(v.lo() > 0 && v.hi() <= S / 2);
        let mut m = A {
            r: (v * force(q) - rhs).mag(),
            ..ZERO
        };
        for _ in 0..12 {
            m = (rhs - v * force(q + v * m)) * inv;
        }
        let s = q + v * m;
        z.p = z.p + drive - beta * beta * m - v * force(s);
        z.q = s;
        beta * self.scale * m
    }
}

const START: usize = 352;
const FIRST: usize = 392;
const SECOND: usize = 648;
const END: usize = 655;
const I: usize = 3;
struct Road {
    press: [[[A; 8]; 7]; 2],
    outside: i128,
    early: f64,
}
impl Road {
    fn load(replay: Option<PathBuf>, seed: &mut String) -> Self {
        let mut s = Setup {
            n: 32,
            ..Setup::default()
        };
        s.load.gear = 0.;
        let mut h = Harp::new(s).unwrap();
        let mut early = 0_f64;
        for _ in 0..START {
            for i in 0..64 {
                early = early.max(h.local_speed(i).abs())
            }
            h.step().unwrap();
        }
        assert!(early < 0.125 && h.inventory().light() == 0.);
        let [front, back] = h.skins();
        assert!(back
            .waves()
            .0
            .iter()
            .chain(back.waves().1)
            .all(|&v| v == 0.));
        let (mut right, mut left) = ([0.; 512], [0.; 512]);
        if let Some(path) = replay {
            let text = fs::read_to_string(path).unwrap();
            let mut rows = text.lines();
            assert_eq!(rows.next(), Some("site,right,left"));
            for k in 0..512 {
                let mut row = rows.next().unwrap().split(',');
                assert_eq!(row.next().unwrap().parse::<usize>(), Ok(k));
                for dst in [&mut right[k], &mut left[k]] {
                    let raw = row.next().unwrap();
                    assert_eq!(raw.len(), 16);
                    *dst = f64::from_bits(u64::from_str_radix(raw, 16).unwrap());
                    assert!(dst.is_finite() && dst.abs() < 1.);
                }
                assert!(row.next().is_none());
            }
            assert!(rows.next().is_none());
        } else {
            right.copy_from_slice(front.waves().0);
            left.copy_from_slice(front.waves().1);
        }
        writeln!(seed, "site,right,left").unwrap();
        for k in 0..512 {
            writeln!(
                seed,
                "{k},{:016x},{:016x}",
                right[k].to_bits(),
                left[k].to_bits()
            )
            .unwrap();
        }
        let mut press = [[[ZERO; 8]; 7]; 2];
        let mut outside = 0;
        for t in START..768 {
            for i in 0..64 {
                let k = 224 + i;
                let age = t - START;
                let u = A::binary(right[(k + 512 - age) % 512]) + A::binary(left[(k + age) % 512]);
                if let (Some(b), true) = (
                    [FIRST, SECOND]
                        .iter()
                        .position(|&s| (s..s + 7).contains(&t)),
                    (28..36).contains(&i),
                ) {
                    press[b][t - [FIRST, SECOND][b]][i - 28] = u
                } else {
                    outside = outside.max(u.mag());
                }
            }
        }
        assert!(outside < Y.c);
        Self {
            press,
            outside,
            early,
        }
    }
    fn strike(&self, b: usize, a: &Material, x: &mut [Body; 8]) -> i128 {
        let mut plus = [ZERO; 8];
        let mut minus = [ZERO; 8];
        let mut bound = 0;
        for row in self.press[b] {
            let mut m = 0;
            for k in 0..8 {
                let u = row[k] + plus[k] + minus[k];
                let j = a.meet(&mut x[k], u);
                m = m.max(j.mag());
                plus[k] = plus[k] - j;
                minus[k] = minus[k] - j;
            }
            plus.rotate_right(1);
            plus[0] = ZERO;
            minus.rotate_left(1);
            minus[7] = ZERO;
            bound += 2 * m;
        }
        bound
    }
}

struct BoxTest {
    target: i128,
    f: f64,
    gear: f64,
    width: f64,
    fixed_gear: bool,
    mix: [i128; 4],
    bits: u32,
}
fn test(row: &mut String, road: &Road, b: BoxTest) {
    let radius = S >> b.bits;
    let f = A {
        x: radius,
        ..A::binary(b.f)
    };
    let gear = A {
        y: if b.fixed_gear { 0 } else { radius },
        ..A::binary(b.gear)
    };
    let width = A {
        y: if b.fixed_gear { radius } else { 0 },
        ..A::binary(b.width)
    };
    assert!(gear.lo() > 0 && width.lo() > 0);
    assert!(f.r == 0 && gear.r == 0 && width.r == 0);
    let a = Material {
        tau: f * A::exact(S / 2048),
        scale: gear * width * A::integer(8000).inv(),
        gear,
    };
    assert!(a.scale.lo() > 0);
    let mut x = [Body { q: -ONE, p: ZERO }; 8];
    let mut bound = road.strike(0, &a, &mut x);
    let e1 = x[I].energy();
    assert!(e1.lo() > S);
    let mut far = false;
    for _ in FIRST + 7..SECOND {
        for z in &mut x {
            a.meet(z, ZERO);
        }
        far |= x[I].q.lo() > 0;
    }
    assert!(far);
    bound += road.strike(1, &a, &mut x);
    let slack = Y.c - road.outside - bound;
    assert!(slack > 0);
    let neighbour = x[I + 1].energy().lo();
    assert!(neighbour > 0);
    let [u, v, w, j] = b.mix;
    assert_ne!(u * j - v * w, 0);
    let q = x[I].q - A::integer(b.target);
    let p = x[I].p;
    let lhs = A::integer(u) * q + A::integer(v) * p;
    let rhs = A::integer(w) * q + A::integer(j) * p;
    let l = lhs.x - lhs.y.abs() - lhs.c.abs() - lhs.r;
    let r = rhs.y - rhs.x.abs() - rhs.c.abs() - rhs.r;
    assert!(
        l > 0 && r > 0,
        "target {} margins {l},{r} for radius {radius}, residuals {lhs:?} {rhs:?}",
        b.target
    );

    // Distinct question. What happens at the rounded centre in the
    // ordinary full solver, with no substitutions of measured fields?
    let omega = b.f / 64.;
    let d = b.width * b.gear / (8000. * omega);
    let mut s = Setup {
        n: 32,
        ..Setup::default()
    };
    s.load.spring = Spring::Wells { d, omega };
    s.load.gear = b.gear;
    let barrier = s.load.barrier().unwrap();
    let mut l0 = Lab::new(s);
    l0.through(FIRST + 7);
    let first = s.load.density(l0.world().pairs()[31]) / barrier;
    let v0 = l0.through(END);
    let z = l0.world().pairs()[31];
    let second = s.load.density(z) / barrier;
    let next = s.load.density(l0.world().pairs()[32]) / barrier;
    let mut released = 0;
    for t in END + 1..=32 * 32 {
        let out = l0.step();
        if released == 0 && out.cells[31].drive != 0. {
            released = t;
        }
    }
    l0.audit();
    write!(
        row,
        "{},{:.17e},{:.17e},{:.17e},{},{},{},{},{},{},{},{},{},{},{},{}",
        b.target,
        b.f,
        b.width,
        b.gear,
        b.bits,
        u,
        v,
        w,
        j,
        radius,
        f.c,
        gear.c,
        width.c,
        if b.fixed_gear { "w" } else { "gear" },
        slack,
        road.outside
    )
    .unwrap();
    for proof in [
        e1.lo(),
        neighbour,
        lhs.c,
        lhs.x,
        lhs.y,
        lhs.r,
        rhs.c,
        rhs.x,
        rhs.y,
        rhs.r,
        l,
        r,
    ] {
        write!(row, ",{proof}").unwrap();
    }
    for val in [
        road.early,
        omega,
        d,
        first,
        z.q / d - b.target as f64,
        z.p / (omega * d),
        second,
        next,
        v0.receiver,
        l0.balance_error,
        l0.momentum_error,
        l0.work_error,
    ] {
        write!(row, ",{val:.16e}").unwrap();
    }
    writeln!(row, ",{released}").unwrap();
}

fn main() {
    let mut args = env::args_os().skip(1);
    let dir = PathBuf::from(
        args.next()
            .expect("harp_rest NEW_DIRECTORY [DARK_SECTION.csv]"),
    );
    let replay = args.next().map(PathBuf::from);
    assert!(args.next().is_none());
    let mut seed = String::new();
    let r = Road::load(replay, &mut seed);
    let mut row=String::from("target,f,w,gear,bits,a,b,c,d,radius,f0,g0,w0,axis,slack,outside,first_lower,neighbour_lower,c1,x1,y1,r1,c2,x2,y2,r2,margin1,margin2,early,omega,width,first,offset,speed,residual,neighbour,held,energy_error,p_error,work_error,next_contact\n");
    for b in [
        BoxTest {
            target: 1,
            f: 30.009_668_913_207_225,
            gear: 1.100_663_394_228_902_1,
            width: 42.,
            fixed_gear: false,
            mix: [-6, 10, 9, 158],
            bits: 29,
        },
        BoxTest {
            target: -1,
            f: 76.313_478_237_902_13,
            gear: 1.065_232_920_675_354,
            width: 76.,
            fixed_gear: false,
            mix: [-1, 83, 35, 276],
            bits: 29,
        },
        BoxTest {
            target: -1,
            f: 43.661_732_348_508_92,
            gear: 1.091_979_640_075_313_7,
            width: 42.,
            fixed_gear: false,
            mix: [-5, 18, 11, 157],
            bits: 29,
        },
        // Hold g=35/32 fixed. Only the spring parameters vary.
        BoxTest {
            target: 1,
            f: 30.882_336_095_113_402,
            gear: 1.09375,
            width: 43.891_032_212_815_41,
            fixed_gear: true,
            mix: [1111, 19829, 2419, 42917],
            bits: 26,
        },
        BoxTest {
            target: -1,
            f: 43.428_855_796_208_86,
            gear: 1.09375,
            width: 41.715_886_896_382_06,
            fixed_gear: true,
            mix: [1804, 24972, 2208, 30455],
            bits: 26,
        },
    ] {
        test(&mut row, &r, b);
    }
    let width = row.lines().next().unwrap().split(',').count();
    assert!(row.lines().all(|line| line.split(',').count() == width));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("rest_seed.csv"), seed).unwrap();
    fs::write(dir.join("rest.csv"), row).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_products_round_out_in_both_directions() {
        for i in [-S - 1, -S + 1, -1, 0, 1, S - 1, S + 1] {
            for j in [-129, -3, 0, 1, 128] {
                assert_eq!(down(i, j), (i * j).div_euclid(S));
                assert_eq!(up(i, j), -(-i * j).div_euclid(S));
            }
            assert_eq!(down(i, -2 * S), -2 * i);
            assert_eq!(up(i, S), i);
        }
        assert_eq!(down(S - 1, S + 1), S - 1);
        assert_eq!(up(S - 1, S + 1), S);
        assert_eq!(down(1 - S, 1 + S), -S);
    }
    #[test]
    fn shared_symbols_carry_dependence() {
        let a = A {
            c: S,
            x: S >> 18,
            y: -(S >> 20),
            r: 0,
        };
        let b = a * a.inv() - ONE;
        assert!(b.lo() <= 0 && b.hi() >= 0 && b.mag() < S >> 30);
        assert_eq!((a - a).mag(), 0);
    }
}
