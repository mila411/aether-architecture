//! A second solver for the reference and fitted midpoint rigs.
//! State here is absolute position and physical velocity. Recompute
//! forces from positions, sweeping each independent colour backwards.
use super::near;
const B: usize = 4;
const L: usize = 9;
const U: usize = 10;
const V: usize = 11;
const F: usize = 12;
fn sq(x: f64) -> f64 {
    x * x
}
fn potential(s: f64, k: f64) -> f64 {
    0.5 * k * sq(s)
}
#[derive(Clone, Copy)]
struct Move {
    c: f64,
    a: f64,
    b: f64,
}
impl Move {
    fn new(k: f64, m: f64, h: f64) -> Self {
        if k == 0. {
            return Self {
                c: 1.,
                a: h,
                b: 0.5 * h * h / m,
            };
        }
        let w = (k / m).sqrt();
        let (s, c) = (h * w).sin_cos();
        Self {
            c,
            a: s / w,
            b: (1. - c) / k,
        }
    }
    fn apply(self, v: &mut f64, force: f64, m: f64) -> f64 {
        let d = self.a * *v + self.b * force;
        *v = self.c * *v + self.a * force / m;
        d
    }
}
struct Site {
    i: usize,
    m: f64,
    moves: Move,
    other: Vec<(usize, f64)>,
}
pub struct Rig {
    base: usize,
    k: f64,
    tree: Vec<(usize, usize, f64)>,
    road: [Vec<Site>; 2],
    body: Move,
    common: Move,
    opposite: Move,
    follower: Move,
}
#[derive(Clone)]
pub struct Body {
    pub(super) q: Vec<f64>,
    pub(super) v: Vec<f64>,
    pub sent: f64,
    pub back: f64,
    pub rise: f64,
    pub fall: f64,
}
impl Rig {
    pub fn new(k: f64) -> Self {
        let dt = 1. / 32.;
        let base = 12 + usize::from(k > 0.);
        let mut tree = Vec::new();
        let mut colour = vec![0; base];
        for (i, col) in colour.iter_mut().take(9).enumerate() {
            let n = B.abs_diff(i);
            if n != 0 {
                tree.push((
                    i,
                    if i < B { i + 1 } else { i - 1 },
                    if n == 1 || n == 4 { 8. } else { 4. },
                ));
            }
            *col = i % 2;
        }
        colour[L] = 1;
        tree.push((L, B, 1.));
        for i in 0..9 {
            let mut p = i;
            for _ in 0..if i == 0 || i == 4 || i == 8 { 72 } else { 1 } {
                let n = colour.len();
                tree.push((n, p, 4.));
                colour.push(1 - colour[p]);
                p = n;
            }
        }
        let mut road = [vec![], vec![]];
        for (i, &phase) in colour.iter().enumerate().rev() {
            if (U..base).contains(&i) {
                continue;
            }
            let other = tree
                .iter()
                .filter_map(|&(a, b, k)| {
                    if a == i {
                        Some((b, k))
                    } else if b == i {
                        Some((a, k))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            let stiff = other.iter().map(|a| a.1).sum::<f64>()
                + match i {
                    B => 9.,
                    L => 8.,
                    _ => 0.,
                };
            let m = mass(i, base);
            road[phase].push(Site {
                i,
                m,
                other,
                moves: Move::new(stiff, m, dt * if phase == 1 { 1. } else { 0.5 }),
            });
        }
        Self {
            base,
            k,
            tree,
            road,
            body: Move::new(4., 1., dt / 2.),
            common: Move::new(8. + k, 2., dt / 2.),
            opposite: Move::new(8., 2., dt / 4.),
            follower: Move::new(k, 1., dt / 4.),
        }
    }
    pub fn dim(&self) -> usize {
        2 * (self.base + 222)
    }
    pub fn state(&self, z: &[f64]) -> Body {
        assert_eq!(z.len(), self.dim());
        let mut q = vec![0.; z.len() / 2];
        let v = z
            .chunks_exact(2)
            .enumerate()
            .map(|(i, x)| x[1] / mass(i, self.base).sqrt())
            .collect();
        q[B] = z[2 * B];
        // Reconstruct from B outwards, then attach the columns.
        for (i, p, k) in self
            .tree
            .iter()
            .take(4)
            .rev()
            .chain(&self.tree[4..])
            .copied()
        {
            q[i] = q[p] + z[2 * i] / k.sqrt();
        }
        for i in [U, V] {
            q[i] = q[L] - q[B] + z[2 * i] / 2.;
        }
        if self.k > 0. {
            q[F] = 0.5 * (q[U] + q[V]) + z[2 * F] / self.k.sqrt();
        }
        Body {
            q,
            v,
            back: 0.,
            sent: 0.,
            rise: 0.,
            fall: 0.,
        }
    }
    pub fn vector(&self, x: &Body) -> Vec<f64> {
        let mut z = vec![0.; self.dim()];
        for (i, &v) in x.v.iter().enumerate() {
            z[2 * i + 1] = v * mass(i, self.base).sqrt();
        }
        z[2 * B] = x.q[B];
        for &(i, p, k) in &self.tree {
            z[2 * i] = k.sqrt() * (x.q[i] - x.q[p]);
        }
        for i in [U, V] {
            z[2 * i] = 2. * x.link(i);
        }
        if self.k > 0. {
            z[2 * F] = self.k.sqrt() * x.offset();
        }
        z
    }
    fn move_f(&self, x: &mut Body) {
        let force = -self.k * x.offset();
        x.q[F] += self.follower.apply(&mut x.v[F], force, 1.);
    }
    fn ends(&self, x: &mut Body) {
        if self.k == 0. {
            for i in [V, U] {
                let force = -4. * x.link(i);
                x.q[i] += self.body.apply(&mut x.v[i], force, 1.);
            }
            return;
        }
        self.move_f(x);
        // Physical midpoint and half difference each carry mass two.
        // Only midpoint travel changes the follower's spring extension.
        let mut r = (x.q[U] - x.q[V]) * 0.5;
        let mut vr = (x.v[U] - x.v[V]) * 0.5;
        for _ in 0..2 {
            r += self.opposite.apply(&mut vr, -8. * r, 2.);
        }
        let mut m = (x.q[U] + x.q[V]) * 0.5;
        let mut vm = (x.v[U] + x.v[V]) * 0.5;
        let old = potential(x.q[F] - m, self.k);
        let force = -8. * (m - x.extension()) + self.k * (x.q[F] - m);
        m += self.common.apply(&mut vm, force, 2.);
        let payment = potential(x.q[F] - m, self.k) - old;
        x.rise += payment.max(0.);
        x.fall += (-payment).max(0.);
        x.q[U] = m + r;
        x.q[V] = m - r;
        x.v[U] = vm + vr;
        x.v[V] = vm - vr;
        self.move_f(x);
    }
    pub fn step(&self, x: &mut Body) {
        self.road_step(x, None);
    }
    pub fn road_step(&self, x: &mut Body, joints: Option<bool>) {
        self.ends(x);
        self.between(x, joints);
        self.ends(x);
    }
    /// One road pass between local receiver half steps. This lets a
    /// separate validation rig supply its own moving attachments.
    pub(super) fn between(&self, x: &mut Body, joints: Option<bool>) {
        for phase in [0, 1, 0] {
            for site in &self.road[phase] {
                let i = site.i;
                if let Some(turned) = joints {
                    let [a, c] = self.joints();
                    if (a - 1..=a).contains(&i) || (c - 1..=c).contains(&i) {
                        let link = if i <= a { a } else { c };
                        Self::sweep(
                            x,
                            i,
                            link,
                            if link == c { 8 } else { 0 },
                            link == c && turned,
                            if phase == 0 { 1. / 64. } else { 1. / 32. },
                        );
                        continue;
                    }
                }
                let mut force = 0.;
                for &(p, k) in &site.other {
                    force += k * (x.q[p] - x.q[i]);
                }
                if i == B || i == L {
                    let tension = 4. * (x.link(U) + x.link(V));
                    force += if i == B { -x.q[B] - tension } else { tension };
                    let before = x.extension();
                    x.q[i] += site.moves.apply(&mut x.v[i], force, site.m);
                    let dx = x.extension() - before;
                    // Integrate tension along this displacement.
                    let paid = -0.5 * dx * (tension + 4. * (x.link(U) + x.link(V)));
                    x.sent += paid.max(0.);
                    x.back += (-paid).max(0.);
                } else {
                    x.q[i] += site.moves.apply(&mut x.v[i], force, site.m);
                }
            }
        }
    }
    pub fn verify(&self, x: &Body, total: f64) {
        let mut e = 0.5 * sq(x.q[B]);
        for &(i, j, k) in &self.tree {
            e += potential(x.q[i] - x.q[j], k);
        }
        for i in [U, V] {
            e += potential(x.link(i), 4.);
        }
        if self.k > 0. {
            e += potential(x.offset(), self.k);
        }
        for (i, &v) in x.v.iter().enumerate() {
            e += 0.5 * mass(i, self.base) * sq(v);
        }
        near(e, total);
    }
}
fn mass(i: usize, base: usize) -> f64 {
    if i == B {
        8.
    } else if i >= base {
        0.25
    } else {
        1.
    }
}
impl Body {
    fn extension(&self) -> f64 {
        self.q[L] - self.q[B]
    }
    fn link(&self, i: usize) -> f64 {
        self.q[i] - self.extension()
    }
    fn offset(&self) -> f64 {
        self.q[F] - 0.5 * (self.q[U] + self.q[V])
    }
    pub fn local(&self) -> [f64; 4] {
        [self.q[B], self.v[B], self.extension(), self.v[L]]
    }
    pub fn uv(&self) -> [f64; 4] {
        [2. * self.link(U), self.v[U], 2. * self.link(V), self.v[V]]
    }
    pub fn follower(&self, k: f64) -> [f64; 2] {
        [k.sqrt() * self.offset(), self.v[F]]
    }
}

// Reference nonlinear crossing. Here we find a possible interior
// minimum and bracket the zero in time. No tangent substitution.
impl Rig {
    pub fn joints(&self) -> [usize; 2] {
        [self.base + 1, self.base + 151]
    }
    pub fn lengths(&self, x: &Body) -> [f64; 2] {
        self.joints().map(|i| x.q[i] - x.q[i - 1])
    }
    fn sweep(x: &mut Body, i: usize, link: usize, root: usize, flipped: bool, mut h: f64) {
        let sign = if i == link { 1. } else { -1. };
        let fixed = x.q[if i == link { link - 1 } else { link }];
        let span = if i == link {
            x.q[i + 1] - fixed
        } else {
            fixed - x.q[root]
        };
        let mut r = x.q[link] - x.q[link - 1];
        let mut v = sign * x.v[i];
        for _ in 0..4 {
            let plus = if r != 0. {
                r > 0.
            } else if v != 0. {
                v > 0.
            } else {
                span >= 0.
            };
            let side = if plus { 1. } else { -1. };
            let stiff: f64 = if plus == flipped { 2. } else { 8. };
            let omega = ((4. + stiff) / 0.25).sqrt();
            let a = 4. * span / (4. + stiff) - r;
            let at = |t: f64| {
                let (s, c) = (t * omega).sin_cos();
                (r + a * (1. - c) + v * s / omega, omega * a * s + v * c)
            };
            let mut hi = h;
            if side * v < 0. && side * at(h).1 > 0. {
                hi = (-v * side).atan2(a * omega * side) / omega;
            }
            if side * at(hi).0 >= 0. {
                let (y, u) = at(h);
                x.q[i] = fixed + sign * y;
                x.v[i] = sign * u;
                return;
            }
            let mut lo = 0.;
            for _ in 0..56 {
                let mid = 0.5 * (lo + hi);
                if side * at(mid).0 > 0. {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            v = at(hi).1;
            r = 0.;
            h -= hi;
        }
        unreachable!("four crossings");
    }
}
