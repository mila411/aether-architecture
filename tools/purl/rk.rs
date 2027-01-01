//! An independent calculation. Absolute displacements and ordinary
//! velocities, pair forces, classical RK4 and a bracketed stationary
//! point. No imports from either experiment crate.
use super::{close, visit, Row};
use std::collections::BTreeMap;
type Array = [[f64; 6]; 16];
fn row(r: Row<'_>) -> [f64; 6] {
    ["x", "y", "r", "a", "b", "p"].map(|k| r.f(k))
}
#[derive(Clone, Copy, Default)]
struct Port {
    at: usize,
    off: bool,
    cancel: bool,
    active: bool,
}
struct Body {
    q: Array,
    input: f64,
}
/// Velocity-dependent term in the contact force. Recompute s from
/// absolute endpoint positions. The longitudinal inertia is sixteen.
fn contact(q: &Array, i: usize) -> (f64, f64) {
    let left = q[(i + 15) % 16];
    let right = q[(i + 1) % 16];
    let d = (left[0] - right[0] - 2.).max(0.);
    let g = -16. * d.powi(7) / ((1. + d * d).powi(5) * 2f64.sqrt());
    (g * (right[5] - left[5]), g * (right[3] - left[3]))
}
fn forces(q: &Array, port: Port) -> (Array, f64) {
    let mut deriv = [[0.; 6]; 16];
    let mut paid = 0.;
    for i in 0..16 {
        deriv[i][..3].copy_from_slice(&q[i][3..]);
        let l = (i + 15) % 16;
        let r = (i + 1) % 16;
        let [u, v, w, _, _, _] = q[i];
        let y = q[r][1] - v;
        let e = q[r][0] - u + y * y / 2.;
        for (k, f) in [(3, e / 16.), (4, y * (e + 1.)), (5, q[r][2] - w)] {
            deriv[i][k] += f;
            deriv[r][k] -= f;
        }
        let changed = port.active && i == port.at;
        if changed && port.off {
            continue;
        }
        let (f, h) = contact(q, i);
        if changed {
            paid = f * (q[l][3] - q[r][3]);
        }
        if !(changed && port.cancel) {
            deriv[l][3] -= f / 16.;
            deriv[r][3] += f / 16.;
        }
        deriv[l][5] += h;
        deriv[r][5] -= h;
    }
    (deriv, paid)
}
fn add(q: &Array, a: &Array, dt: f64) -> Array {
    let mut out = *q;
    for (v, p) in out.iter_mut().zip(a) {
        for (s, t) in v.iter_mut().zip(p) {
            *s += dt * t;
        }
    }
    out
}

#[derive(Clone, Copy, Default)]
struct Well {
    exists: bool,
    side: i8,
}
fn shape(a: f64, b: f64, z: f64, dz: f64) -> Well {
    if a >= 0. {
        return Well::default();
    }
    let mut right = (-a / 3.).sqrt();
    let mut left = -right;
    let derivative = |x: f64| x.powi(3) + a * x + b;
    if derivative(left) <= 0. || derivative(right) >= 0. {
        return Well::default();
    }
    for _ in 0..54 {
        let x = (left + right) / 2.;
        if derivative(x) > 0. {
            left = x;
        } else {
            right = x;
        }
    }
    let barrier = (left + right) / 2.;
    let u = |x: f64| x.powi(4) / 4. + a * x * x / 2. + b * x;
    let side = if u(z) + dz * dz / 2. >= u(barrier) {
        0
    } else if z > barrier {
        1
    } else {
        -1
    };
    Well { exists: true, side }
}

impl Body {
    fn new(start: &Array) -> Self {
        let mut sums = [0.; 6];
        let mut q = [[0.; 6]; 16];
        for (i, x) in start.iter().enumerate() {
            q[i] = [sums[0], sums[1], sums[2], x[3] / 4., x[4], x[5]];
            for (v, s) in sums.iter_mut().zip(x) {
                *v += s;
            }
        }
        for v in sums {
            close(v, 0., 1e-9);
        }
        Self { q, input: 0. }
    }
    fn state(&self, i: usize) -> [f64; 6] {
        let [u, v, w, a, b, p] = self.q[i];
        let z = self.q[(i + 1) % 16];
        [z[0] - u, z[1] - v, z[2] - w, 4. * a, b, p]
    }
    fn energy(&self) -> f64 {
        let mut h = 0.;
        for i in 0..16 {
            let [x, y, z, a, b, p] = self.state(i);
            h += (x + y * y / 2.).powi(2) + y * y + z * z + a * a + b * b + p * p;
        }
        h / 2.
    }
    fn step(&mut self, h: f64, p: Port) {
        let (a, u) = forces(&self.q, p);
        let (b, v) = forces(&add(&self.q, &a, h / 2.), p);
        let (c, w) = forces(&add(&self.q, &b, h / 2.), p);
        let (d, x) = forces(&add(&self.q, &c, h), p);
        for i in 0..16 {
            for j in 0..6 {
                self.q[i][j] += h / 6. * (a[i][j] + d[i][j] + 2. * (b[i][j] + c[i][j]));
            }
        }
        self.input += h / 6. * (u + x + 2. * (v + w));
    }
    fn well(&self, i: usize) -> Well {
        let l = self.q[(i + 15) % 16];
        let r = self.q[(i + 1) % 16];
        let z = self.q[i];
        let d = (r[1] - l[1]) / 2.;
        shape(
            2. + r[0] - l[0] + 3. * d * d,
            d * (2. * z[0] - l[0] - r[0]),
            z[1] - (l[1] + r[1]) / 2.,
            z[4] - (l[4] + r[4]) / 2.,
        )
    }
}

#[derive(Clone, Copy, Default)]
struct Count {
    side: i8,
    seen_clear: bool,
    length: usize,
    longest: usize,
}
#[derive(Default)]
struct Screen {
    sites: [Count; 16],
    records: Vec<(usize, usize, i8)>,
    vacant: usize,
    gap: Option<usize>,
}
impl Screen {
    fn read(&mut self, t: usize, w: &[Well; 16], rate: usize) {
        let mut clear = true;
        for (i, (p, v)) in self.sites.iter_mut().zip(w).enumerate() {
            clear &= !v.exists;
            if !v.exists {
                p.seen_clear = true;
            }
            p.length = if v.side == 0 {
                0
            } else if p.side == v.side {
                p.length + 1
            } else {
                1
            };
            p.side = v.side;
            p.longest = p.longest.max(p.length);
            if p.length == rate + 1 && p.seen_clear {
                self.records.push((t, i, v.side));
            }
        }
        self.vacant = if clear { self.vacant + 1 } else { 0 };
        if !self.records.is_empty() && self.vacant == rate / 2 + 1 && self.gap.is_none() {
            self.gap = Some(t);
        }
    }
}
fn cases(table: &str, group: impl Fn(Row<'_>) -> String, key: &str) -> BTreeMap<String, Array> {
    let mut set = BTreeMap::new();
    visit(table, |r| {
        let e = set.entry(group(r)).or_insert([[f64::NAN; 6]; 16]);
        let q = &mut e[r.u(key)];
        assert!(q[0].is_nan());
        *q = row(r);
    });
    set
}
const R: usize = 512;
const SUB: usize = R / 16;
const H: f64 = 1. / R as f64;
fn maxdiff(x: &Body, q: &Array) -> f64 {
    let mut err = 0.0_f64;
    for (i, v) in q.iter().enumerate() {
        for (a, b) in v.iter().zip(x.state(i)) {
            err = err.max((a - b).abs());
        }
    }
    err
}
pub fn boundaries() {
    let set = cases(
        "boundary",
        |r| format!("{}-{}-{}", r.s("seed"), r.s("arm"), r.s("stage")),
        "i",
    );
    for (seed, t, j) in [(25, 954, 15), (80, 489, 6), (1015, 349, 3), (1796, 621, 8)] {
        for arm in ["return", "first"] {
            let start = &set[&format!("{seed}-{arm}-start")];
            let mut w = Body::new(start);
            let h = w.energy();
            let mut s = Screen::default();
            let mut dense = Screen::default();
            for k in 0..=t * SUB {
                if k != 0 {
                    w.step(H, Port::default());
                }
                let wells = std::array::from_fn(|i| w.well(i));
                dense.read(k, &wells, R);
                if k % SUB == 0 {
                    s.read(k / SUB, &wells, 16);
                }
            }
            let e = maxdiff(&w, &set[&format!("{seed}-{arm}-anchor")]);
            println!(
                "boundary {seed} {arm} {e:.3e} {:?} {:?}",
                s.records, dense.records
            );
            close(h, w.energy(), 1e-7);
            assert!(e < 1e-4);
            assert_eq!(s.records.len(), if arm == "return" { 2 } else { 1 });
            assert_eq!(s.records.last().unwrap().0, t);
            assert_eq!(s.records.last().unwrap().1, j);
            if arm == "first" {
                assert_eq!(
                    dense.records[0].1 == j && dense.records[0].0.abs_diff(t * SUB) <= SUB,
                    seed != 25
                );
            } else {
                assert!(s.gap.is_some_and(|v| v < t - 16));
            }
        }
    }
}
pub fn operations() {
    let set = cases(
        "arrivals",
        |r| format!("{}-{}", r.s("case"), r.s("role")),
        "i",
    );
    visit("local", |r| {
        let c = r.s("case");
        let role = r.s("role");
        if r.u("n") != 0 || role == "twin" {
            return;
        }
        let mut body = Body::new(&set[&format!("{c}-{role}")]);
        let energy = body.energy();
        let direction = r.f("force").signum();
        let at = r.u("tick") * SUB;
        let j = r.u("j");
        let mut s = Screen::default();
        let mut dense = Screen::default();
        let mut whole = false;
        let mut was = false;
        let mut impulse = 0.;
        let mut work = 0.;
        let mut closed = 0;
        let mut error = 0.;
        for k in 0..=at + 8 * R {
            if k != 0 {
                body.step(H, Port::default());
            }
            let wells = std::array::from_fn(|i| body.well(i));
            let v = wells[j];
            let f = contact(&body.q, j).0;
            if k <= at {
                dense.read(k, &wells, R);
                if k % SUB == 0 {
                    s.read(k / SUB, &wells, 16);
                }
            }
            if v.exists && !was {
                whole = true;
            }
            if v.side != 0 {
                whole &= i64::from(v.side) == r.i("side") && f * direction > 0.;
            }
            was = v.exists;
            if (at - R..=at).contains(&k) {
                let a = if k == at - R || k == at { H / 2. } else { H };
                impulse += a * f;
                work += a * f * (body.q[(j + 15) % 16][3] - body.q[(j + 1) % 16][3]);
                assert!(f * direction > 0.);
                assert_eq!(i64::from(v.side), r.i("side"));
            }
            if k == at {
                error = (r.f("force") - f).abs();
            }
            if k > at && !v.exists {
                closed = k;
                break;
            }
        }
        println!(
            "operation {c} {role} {:.3e} {whole} {closed} {impulse:.8} {work:.8} {:?}",
            error, dense.records
        );
        close(energy, body.energy(), 1e-7);
        assert!(closed > at && error < 1e-4);
        assert_eq!(s.records.len(), if role == "return" { 2 } else { 1 });
        assert_eq!(s.records.last().unwrap().0, r.u("tick"));
        if matches!(role, "return" | "first") {
            let design = match c {
                "triple" => 80,
                "whole" => 1118,
                "rare" => 514,
                "push" => 915,
                _ => unreachable!(),
            };
            let arm = if role == "return" { "a" } else { "b" };
            visit("narrow", |x| {
                if x.u("rate") != R || x.u("design") != design {
                    return;
                }
                assert_eq!(x.yes(&format!("clean_{arm}")), whole);
                assert_eq!(x.u(&format!("closed_{arm}")), closed);
                assert_eq!(x.u(&format!("first_{arm}")), dense.records[0].0);
                close(impulse, x.f(&format!("impulse_{arm}")), 5e-6);
                close(work, x.f(&format!("work_{arm}")), 5e-6);
            });
        }
    });
}
/// Reconstruct only the motion emitted at the old chord. The laboratory
/// decomposes this linear, forced wave on the observed path. Use all sixteen
/// normal modes of a periodic line, independent of the split solver.
#[derive(Default)]
struct Radiation {
    modes: [(f64, f64); 16],
}
impl Radiation {
    // Two opposite unit sources at the supports of chord i, projected
    // onto the cosine and sine of mode k.
    fn pair(i: usize, k: usize) -> (f64, f64) {
        let phase = |p: usize| (std::f64::consts::TAU * (k * p % 16) as f64 / 16.).sin_cos();
        let (a, b) = phase(i + 15);
        let (c, d) = phase(i + 1);
        (b - d, a - c)
    }
    fn omega(k: usize) -> f64 {
        2. * (std::f64::consts::PI * k as f64 / 16.).sin()
    }
    // Integrate the two temporal quadratures up to opening. The drive
    // has gone smoothly to zero. Extend by one zero if Simpson needs it.
    fn new(mut drive: Vec<f64>) -> Self {
        assert_eq!(drive.last(), Some(&0.));
        if drive.len() % 2 == 0 {
            drive.push(0.);
        }
        Self {
            modes: std::array::from_fn(|k| {
                let w = Self::omega(k) * H;
                let mut u = 0.;
                let mut v = 0.;
                for (step, &a) in drive.iter().enumerate() {
                    let (sin, cos) = (w * step as f64).sin_cos();
                    let weight = if step == 0 || step + 1 == drive.len() {
                        1.
                    } else if step % 2 == 0 {
                        2.
                    } else {
                        4.
                    };
                    let h = weight * a * H / 3.;
                    u += cos * h;
                    v += sin * h;
                }
                (u, v)
            }),
        }
    }
    fn energy(&self, i: usize) -> f64 {
        self.modes
            .iter()
            .enumerate()
            .map(|(k, &(u, v))| {
                let (a, b) = Self::pair(i, k);
                (u * u + v * v) * (a * a + b * b)
            })
            .sum::<f64>()
            / 32.
    }
    fn shear(&self, i: usize, j: usize, elapsed: f64) -> f64 {
        self.modes
            .iter()
            .enumerate()
            .map(|(k, &(u, v))| {
                let (a, b) = Self::pair(i, k);
                let (c, d) = Self::pair(j, k);
                let (sin, cos) = (elapsed * Self::omega(k)).sin_cos();
                -(a * c + b * d) * (u * cos + v * sin)
            })
            .sum::<f64>()
            / (16. * 2f64.sqrt())
    }
}

#[test]
fn a_unit_impulse_moves_only_the_two_supports_at_release() {
    let wave = Radiation {
        modes: [(1., 0.); 16],
    };
    for i in 0..16 {
        close(wave.energy(i), 1., 1e-14);
        for j in 0..16 {
            let expected = match (i + 16 - j) % 16 {
                0 => -2.,
                2 | 14 => 1.,
                _ => 0.,
            };
            close(wave.shear(i, j, 0.), expected / 2f64.sqrt(), 1e-14);
        }
    }
}

pub fn reaction() {
    let set = cases("separation", |r| r.s("seed").to_owned(), "k");
    visit("release", |r| {
        if r.u("rate") != R
            || !matches!(r.s("arm"), "live" | "off" | "supply")
            || !matches!(r.u("seed"), 18 | 69 | 80 | 306)
        {
            return;
        }
        let mut body = Body::new(&set[r.s("seed")]);
        let energy = body.energy();
        let i = r.u("i");
        let mut port = Port {
            at: i,
            active: true,
            off: r.s("arm") == "off",
            cancel: r.s("arm") == "supply",
        };
        let mut opened = 0;
        let mut s = Screen::default();
        let mut next = None;
        // Compare the complete receiver force from the exchange to the
        // component from the old chord alone at the 17 archived samples.
        let seed = r.u("seed");
        let j = r.u("j");
        let mut drive = Vec::new();
        let mut wave = Radiation::default();
        // At 69 the free line has no record. Use the disconnected
        // copy's first disjoint confirmation as the comparison date.
        let mut tick = 0;
        if r.s("arm") == "live" && seed != 306 {
            let arm = if seed == 69 { "off" } else { "live" };
            visit("lost", |v| {
                if v.u("seed") == seed && v.s("arm") == arm {
                    assert_eq!(v.u("k"), j);
                    tick = v.u("away");
                }
            });
            assert!(tick > 16);
        }
        let mut observations = BTreeMap::new();
        if tick != 0 {
            visit("motion", |v| {
                if v.u("seed") == seed
                    && v.s("arm") == "live"
                    && (tick - 16..=tick).contains(&v.u("tick"))
                {
                    let elapsed = (v.u("tick") - r.u("fork")) * (R / 16);
                    observations.insert(
                        elapsed,
                        (v.f("force"), v.f("source_force"), v.f("source_shear")),
                    );
                }
            });
            assert_eq!(observations.len(), 17);
        }
        let mut worst = 0.0_f64;
        for k in 0..=96 * R {
            if k > 0 {
                body.step(H, port);
                if port.active && 2. + body.q[(i + 1) % 16][0] - body.q[(i + 15) % 16][0] >= 0. {
                    port.active = false;
                    opened = k;
                }
            }
            if port.active {
                drive.push(if port.off { 0. } else { contact(&body.q, i).1 });
            } else if opened == k {
                drive.push(0.);
                wave = Radiation::new(std::mem::take(&mut drive));
                println!(
                    "energy residual {seed} {} {:.12e}",
                    r.s("arm"),
                    wave.energy(i) - r.f("emitted")
                );
                close(wave.energy(i), r.f("emitted"), 1e-8);
            }
            if let Some((full, source, shear)) = observations.remove(&k) {
                assert!(opened > 0 && opened < k);
                let part = wave.shear(i, j, k as f64 * H);
                let d = (body.q[(j + 15) % 16][0] - body.q[(j + 1) % 16][0] - 2.).max(0.);
                let f = -16. * d.powi(7) * part / (1. + d * d).powi(5);
                let g = contact(&body.q, j).0;
                assert!(f * g < 0. && source * full < 0.);
                worst = worst
                    .max((part - shear).abs())
                    .max((g - full).abs())
                    .max((f - source).abs());
            }
            let wells = std::array::from_fn(|j| body.well(j));
            if k <= 48 * R {
                s.read(k, &wells, R);
            } else {
                let n = s.records.len();
                s.read(k, &wells, R);
                if s.records.len() > n && next.is_none() {
                    next = Some(k);
                }
            }
        }
        assert!(observations.is_empty());
        if worst > 0. {
            println!("opposed {seed} {worst:.5e}");
        }
        assert!(worst < 1e-6);
        let id = r.s("seed");
        println!(
            "source {id} {} {opened} {:.9} {:?} {next:?}",
            r.s("arm"),
            body.input,
            s.records
        );
        close(
            body.energy(),
            energy + if port.cancel { body.input } else { 0. },
            1e-7,
        );
        close(body.input, r.f("into"), 1e-6);
        assert_eq!(opened, r.u("open"));
        let first = s
            .records
            .iter()
            .find(|x| x.0 <= 48 * R)
            .map_or(-1, |x| x.0 as i64);
        assert_eq!(first, r.i("any"));
        assert_eq!(next.is_some(), r.i("next") >= 0);
    });
}
