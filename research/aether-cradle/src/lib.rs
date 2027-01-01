#![forbid(unsafe_code)]
//! A closed, transverse chamber with two reciprocal receivers.
//! Displacements are spring extensions scaled by sqrt(k), momenta
//! are speeds scaled by sqrt(m). No reservoir or clock drives a step.
pub mod gauge;
pub mod joint;
pub mod lab;
pub mod sight;

use std::ops::Range;

pub const A: usize = 0;
pub const B: usize = 4;
pub const C: usize = 8;
pub const L: usize = 9;
pub const U: usize = 10;
pub const V: usize = 11;
pub const F: usize = 12;
pub const ROOT8: f64 = 2. * std::f64::consts::SQRT_2;

#[derive(Clone, Debug, PartialEq)]
pub struct State(Vec<f64>);
impl State {
    pub fn values(&self) -> &[f64] {
        &self.0
    }
    pub fn spring(&self, i: usize) -> f64 {
        self.0[2 * i]
    }
    pub fn speed(&self, i: usize) -> f64 {
        self.0[2 * i + 1]
    }
    pub fn pair(&self, i: usize) -> f64 {
        energy(&self.0[2 * i..2 * i + 2])
    }
    pub fn energy(&self) -> f64 {
        energy(&self.0)
    }
    pub fn reverse(&mut self) {
        for v in self.0.iter_mut().skip(1).step_by(2) {
            *v = -*v;
        }
    }
}
pub fn energy(z: &[f64]) -> f64 {
    0.5 * z.iter().map(|v| v * v).sum::<f64>()
}

/// A third, bound body against a weighted position of the first two.
/// weight=1/2 puts it over their midpoint. All three masses are one.
#[derive(Debug, Clone, Copy)]
pub struct Bridge {
    pub weight: f64,
    pub stiffness: f64,
}
impl Default for Bridge {
    fn default() -> Self {
        Self {
            weight: 0.5,
            stiffness: 1.,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Setting {
    pub rate: usize,
    pub swapped: bool,
    pub depths: [usize; 3],
    pub k: [f64; 2],
    /// Spring stretches are y_i - reach_i * X. Zero disconnects one body.
    pub reach: [f64; 2],
    pub bridge: Option<Bridge>,
}
impl Default for Setting {
    fn default() -> Self {
        Self {
            rate: 32,
            swapped: false,
            depths: [72; 3],
            k: [4.; 2],
            reach: [1.; 2],
            bridge: None,
        }
    }
}

/// During one move, the speed component in a unit direction b
/// turns against a unit direction a of the incident spring strains.
#[derive(Debug)]
struct Turn {
    momentum: [(usize, f64); 2],
    axis: Vec<(usize, f64)>,
    sin: f64,
    loss: f64,
}
impl Turn {
    fn single(i: usize, m: f64, edges: Vec<(usize, f64)>, h: f64) -> Self {
        let mut a = edges;
        for (_, c) in &mut a {
            *c /= m.sqrt();
        }
        Self::new([(i, 1.), (i, 0.)], a, h)
    }
    fn new(mut momentum: [(usize, f64); 2], mut axis: Vec<(usize, f64)>, h: f64) -> Self {
        let w = axis.iter().map(|(_, c)| c * c).sum::<f64>().sqrt();
        for (j, c) in &mut axis {
            *j *= 2;
            *c /= w;
        }
        for (j, _) in &mut momentum {
            *j = 2 * *j + 1;
        }
        let angle = w * h;
        Self {
            momentum,
            axis,
            sin: angle.sin(),
            loss: -2. * (angle / 2.).sin().powi(2),
        }
    }

    #[inline]
    fn apply(&self, x: &mut State, dir: f64) {
        let z = &mut x.0;
        let [(i, a), (j, b)] = self.momentum;
        let p = if b == 0. { z[i] } else { a * z[i] + b * z[j] };
        let r = self.axis.iter().map(|&(l, c)| z[l] * c).sum::<f64>();
        let sn = self.sin * dir;
        let dp = self.loss * p + sn * r;
        let dr = self.loss * r - sn * p;
        z[i] += a * dp;
        if b != 0. {
            z[j] += b * dp;
        }
        for &(l, c) in &self.axis {
            z[l] += c * dr;
        }
    }
}

/// The h/2 passes are time symmetric. Every turn acts on a local star.
/// A joint can exchange energy only when one of its ends actually moves.
pub struct Cradle {
    setting: Setting,
    size: usize,
    first: usize,
    passes: [Vec<Turn>; 2],
    branch: [Range<usize>; 9],
    pair: Vec<Turn>,
    probe: Option<Turn>,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Flow {
    /// Gross transfers at the common port. Both fields are nonnegative.
    pub out: f64,
    pub back: f64,
    /// Work through each attachment from the port.
    pub links: [f64; 2],
    /// Change of the follower's pair due to the motion of its base.
    pub forward: f64,
    pub reverse: f64,
}
impl Flow {
    pub fn net(self) -> f64 {
        self.out - self.back
    }
}
fn debit(v: f64, y: f64) -> f64 {
    0.5 * (y - v) * (y + v)
}

impl Cradle {
    /// Construction 46 with the midpoint spring selected on the cold line.
    pub fn tuned() -> Self {
        Self::new(Setting {
            bridge: Some(Bridge {
                stiffness: 0.5,
                weight: 0.5,
            }),
            ..Setting::default()
        })
        .expect("fixed tuned setting")
    }
    pub fn new(s: Setting) -> Result<Self, &'static str> {
        let valid = |x: f64| (0.01..=64.).contains(&x);
        if !(4..=65536).contains(&s.rate)
            || s.depths.iter().any(|&n| n > 4096)
            || s.k.iter().any(|&v| !valid(v))
            || s.reach.iter().any(|v| !(0.0..=1.).contains(v))
            || s.bridge
                .is_some_and(|v| !(0.0..=1.).contains(&v.weight) || !valid(v.stiffness))
        {
            return Err("invalid time grid, material or coupling");
        }
        let first = F + usize::from(s.bridge.is_some());
        let mut edges = vec![Vec::new(); first];
        let mut mass = vec![1.; first];
        let mut odd = vec![false; first];
        mass[B] = 8.;
        for i in 0..=C {
            let d = i.abs_diff(B);
            let k: f64 = match d {
                0 => 1.,
                1 | 4 => 8.,
                _ => 4.,
            };
            odd[i] = d % 2 == 1;
            edges[i].push((i, -k.sqrt()));
            if i != B {
                edges[if i < B { i + 1 } else { i - 1 }].push((i, k.sqrt()));
            }
        }
        edges[B].push((L, 1.));
        edges[L].push((L, -1.));
        odd[L] = true;
        let mut branch = std::array::from_fn(|_| 0..0);
        for (i, range) in branch.iter_mut().enumerate() {
            let n = if i % 4 == 0 { s.depths[i / 4] } else { 1 };
            let start = edges.len();
            let mut parent = i;
            for _ in 0..n {
                let j = edges.len();
                edges[parent].push((j, 2.));
                edges.push(vec![(j, -2.)]);
                mass.push(0.25);
                odd.push(!odd[parent]);
                parent = j;
            }
            *range = 2 * start..2 * edges.len();
        }
        for (j, i) in [U, V].into_iter().enumerate() {
            let c = s.k[j].sqrt() * s.reach[j];
            edges[B].push((i, -c));
            edges[L].push((i, c));
        }
        let size = 2 * edges.len();
        let h = 1. / s.rate as f64;
        let mut passes = [vec![], vec![]];
        for (i, a) in edges.into_iter().enumerate() {
            if (U..first).contains(&i) {
                continue;
            }
            let full = odd[i] != s.swapped;
            passes[usize::from(full)].push(Turn::single(
                i,
                mass[i],
                a,
                if full { h } else { 0.5 * h },
            ));
        }
        let pair = if let Some(bridge) = s.bridge {
            // Two orthogonal displacement directions at the receiver.
            // A symmetric split never gives one of the bodies the first turn.
            let mode = |side: f64, len: f64| {
                let n = std::f64::consts::FRAC_1_SQRT_2;
                let edges = vec![
                    (U, -n * s.k[0].sqrt()),
                    (V, -n * side * s.k[1].sqrt()),
                    (
                        F,
                        n * (bridge.weight + side * (1. - bridge.weight)) * bridge.stiffness.sqrt(),
                    ),
                ];
                Turn::new([(U, n), (V, side * n)], edges, len * h)
            };
            vec![mode(-1., 0.25), mode(1., 0.5), mode(-1., 0.25)]
        } else {
            vec![
                Turn::single(U, 1., vec![(U, -s.k[0].sqrt())], h * 0.5),
                Turn::single(V, 1., vec![(V, -s.k[1].sqrt())], h * 0.5),
            ]
        };
        let probe = s
            .bridge
            .map(|v| Turn::single(F, 1., vec![(F, -v.stiffness.sqrt())], h * 0.25));
        Ok(Self {
            setting: s,
            size,
            first,
            passes,
            branch,
            pair,
            probe,
        })
    }

    pub fn setting(&self) -> Setting {
        self.setting
    }
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn internal(&self) -> Range<usize> {
        2 * self.first..self.size
    }
    pub fn branch(&self, site: usize) -> Range<usize> {
        self.branch[site].clone()
    }
    pub fn receivers(&self) -> Range<usize> {
        2 * U..2 * self.first
    }
    pub fn blank(&self) -> State {
        State(vec![0.; self.size])
    }
    pub fn state(&self, z: Vec<f64>) -> Result<State, &'static str> {
        if z.len() != self.size || !(0.0..=1e50).contains(&energy(&z)) {
            return Err("incompatible or nonfinite state");
        }
        Ok(State(z))
    }
    pub fn unit(&self, index: usize) -> State {
        let mut x = self.blank();
        x.0[index] = 1.;
        x
    }
    pub fn received(&self, x: &State) -> f64 {
        assert_eq!(self.size, x.0.len());
        energy(&x.0[self.receivers()])
    }

    fn ends<const COUNT: bool>(&self, x: &mut State, dir: f64, f: &mut Flow) {
        if let Some(star) = &self.probe {
            star.apply(x, dir);
        }
        for turn in &self.pair {
            if COUNT && self.probe.is_some() {
                let old = x.spring(F);
                turn.apply(x, dir);
                let w = debit(old, x.spring(F));
                f.forward += w.max(0.);
                f.reverse += (-w).max(0.);
            } else {
                turn.apply(x, dir);
            }
        }
        if let Some(star) = &self.probe {
            star.apply(x, dir);
        }
    }

    #[inline]
    fn advance<const COUNT: bool>(
        &self,
        x: &mut State,
        dir: f64,
        f: &mut Flow,
        joints: impl FnMut(usize, &mut State),
    ) {
        self.split::<COUNT>(x, dir, f, joints, |x, f| self.ends::<COUNT>(x, dir, f));
    }
    #[inline]
    fn split<const COUNT: bool>(
        &self,
        x: &mut State,
        dir: f64,
        f: &mut Flow,
        mut joints: impl FnMut(usize, &mut State),
        mut half: impl FnMut(&mut State, &mut Flow),
    ) {
        assert_eq!(self.size, x.0.len());
        half(x, f);
        for phase in [0, 1, 0] {
            joints(phase, x);
            for t in &self.passes[phase] {
                if COUNT && [2 * B + 1, 2 * L + 1].contains(&t.momentum[0].0) {
                    let before = [x.spring(U), x.spring(V)];
                    t.apply(x, dir);
                    let a = debit(before[0], x.spring(U));
                    let b = debit(before[1], x.spring(V));
                    f.links[0] += a;
                    f.links[1] += b;
                    f.out += (a + b).max(0.);
                    f.back += (-(a + b)).max(0.);
                } else {
                    t.apply(x, dir);
                }
            }
        }
        half(x, f);
    }
    pub fn step(&self, x: &mut State) {
        self.advance::<false>(x, 1., &mut Flow::default(), |_, _| {});
    }
    /// Adjoint of one complete step, for the outside laboratory.
    pub fn back(&self, x: &mut State) {
        self.advance::<false>(x, -1., &mut Flow::default(), |_, _| {});
    }
    pub fn run(&self, x: &mut State, n: usize) {
        for _ in 0..n {
            self.step(x);
        }
    }
    pub fn metered(&self, x: &mut State, f: &mut Flow) {
        self.advance::<true>(x, 1., f, |_, _| {});
    }
}
