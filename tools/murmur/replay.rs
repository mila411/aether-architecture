//! Replay without importing any simulation code. Physical stretch and
//! speed, scalar constant-force solves, fixed-point contact iteration.
use super::{close, near, visit};
const M: usize = 232;
const B: usize = 4;
const L: usize = 9;
const DT: f64 = 1. / 32.;
type Point = [f64; 2];
#[derive(Clone, Copy)]
struct Site {
    k: f64,
    m: f64,
    up: usize,
}
impl Site {
    fn new(k: f64, m: f64, up: usize) -> Self {
        Self { k, m, up }
    }
}
struct Harmonic {
    i: usize,
    children: Vec<usize>,
    a: f64,
    b: f64,
    c: f64,
}
struct Setup {
    v: Vec<Site>,
    turns: Vec<Harmonic>,
}
#[derive(Clone)]
struct World {
    z: [Point; M],
    stops: Option<[Point; 2]>,
    tick: usize,
    first: [i64; 2],
}
impl World {
    fn zero() -> Self {
        Self {
            z: [[0.; 2]; M],
            stops: None,
            tick: 0,
            first: [-1; 2],
        }
    }
    fn reverse(&mut self) {
        for v in &mut self.z {
            v[1] = -v[1];
        }
    }
    fn fit(&mut self) {
        self.stops = Some([[1.5, 0.]; 2]);
    }
    fn drift(&mut self) {
        if let Some(bodies) = &mut self.stops {
            for (b, s) in bodies.iter_mut().zip([-1., 1.]) {
                let x = s * self.z[L][0];
                let [q, v] = *b;
                let mut u = v;
                let mut q1 = q;
                for _ in 0..9 {
                    q1 = q + DT * (v + u) * 0.25;
                    u = v + DT * 0.5 * secant(x - q, x - q1);
                }
                *b = [q1, u];
            }
        }
    }
}
/// Integrate the piecewise linear force over a straight displacement.
fn secant(old: f64, new: f64) -> f64 {
    let high = old.max(new);
    let low = old.min(new);
    if high <= 0. {
        0.
    } else if low >= 0. {
        2. * (old + new)
    } else {
        2. * high * high / (high - low)
    }
}
impl Setup {
    fn new() -> Self {
        let mut v = Vec::new();
        for i in 0_usize..9 {
            let k = match i {
                B => 1.,
                0 | 3 | 5 | 8 => 8.,
                _ => 4.,
            };
            v.push(Site::new(
                k,
                if i == B { 8. } else { 1. },
                if i < B {
                    i + 1
                } else if i == B {
                    M
                } else {
                    i - 1
                },
            ));
        }
        v.push(Site::new(1., 1., B));
        for i in 0..9 {
            let mut parent = i;
            for _ in 0..if i % 4 == 0 { 72 } else { 1 } {
                v.push(Site::new(4., 0.25, parent));
                parent = v.len() - 1;
            }
        }
        assert_eq!(v.len(), M);
        let mut turns = vec![];
        for parity in [0, 1, 0] {
            for i in (0..M).rev() {
                let (mut j, mut depth) = (i, 0);
                while j != B {
                    j = v[j].up;
                    depth += 1;
                }
                if depth % 2 != parity {
                    continue;
                }
                let children: Vec<_> = (0..M).filter(|&j| v[j].up == i).collect();
                let k = v[i].k + children.iter().map(|&j| v[j].k).sum::<f64>();
                let omega = (k / v[i].m).sqrt();
                let angle = omega * DT * if parity == 0 { 0.5 } else { 1. };
                let a = angle.sin() / omega;
                let b = (1. - angle.cos()) / k;
                let c = angle.cos();
                turns.push(Harmonic {
                    i,
                    children,
                    a,
                    b,
                    c,
                });
            }
        }
        Self { v, turns }
    }
    fn step(&self, x: &mut World) {
        x.tick += 1;
        x.drift();
        for t in &self.turns {
            let i = t.i;
            let [old, v] = x.z[i];
            let f = t
                .children
                .iter()
                .map(|&j| self.v[j].k * x.z[j][0])
                .sum::<f64>()
                - self.v[i].k * old;
            let mut actual = f;
            if let Some([[left, _], [right, _]]) = x.stops {
                if i == B || i == L {
                    let sign = if i == B { -1. } else { 1. };
                    let tip = x.z[L][0];
                    let trial = tip + sign * (t.a * v + t.b * f);
                    if tip.min(trial) < -left || tip.max(trial) > right {
                        for _ in 0..12 {
                            let load = tip + sign * (t.a * v + t.b * actual);
                            let l = secant(-tip - left, -load - left);
                            let r = secant(tip - right, load - right);
                            actual = f + sign * (l - r);
                        }
                    }
                }
            }
            let dx = t.a * v + t.b * actual;
            x.z[i] = [old + dx, t.c * v + t.a * actual / self.v[i].m];
            for &j in &t.children {
                x.z[j][0] -= dx;
            }
            if let Some(stops) = x.stops {
                if i == B || i == L {
                    for (j, s) in [-1., 1.].into_iter().enumerate() {
                        if x.first[j] < 0 && s * x.z[L][0] > stops[j][0] {
                            x.first[j] = x.tick as i64;
                        }
                    }
                }
            }
        }
        x.drift();
    }
    fn advance(&self, x: &mut World, tick: usize) {
        assert!(tick >= x.tick);
        while x.tick < tick {
            self.step(x);
        }
    }
    fn normalized(&self, x: &World) -> Vec<f64> {
        x.z.iter()
            .zip(&self.v)
            .flat_map(|([a, b], p)| [p.k.sqrt() * a, p.m.sqrt() * b])
            .collect()
    }
    fn world(&self, z: &[f64]) -> World {
        let mut x = World::zero();
        for ((pair, v), a) in x.z.iter_mut().zip(&self.v).zip(z.chunks_exact(2)) {
            *pair = [a[0] / v.k.sqrt(), a[1] / v.m.sqrt()];
        }
        x
    }
    fn heat(&self, x: &World) -> f64 {
        x.z.iter()
            .zip(&self.v)
            .skip(10)
            .map(|([s, v], p)| 0.5 * (p.k * s * s + p.m * v * v))
            .sum()
    }
    fn light(&self, c: f64, cut: bool) -> World {
        let mut x = World::zero();
        x.z[0][1] = 20_f64.sqrt();
        x.z[8][1] = 20_f64.sqrt() * c;
        if cut {
            self.advance(&mut x, 32 * 32);
            x.z[..10].fill([0.; 2]);
            x.tick = 0;
        }
        x
    }
    fn rows(&self) -> [Vec<f64>; 2] {
        [B, L].map(|i| {
            let mut x = World::zero();
            x.z[i][0] = 1.;
            self.advance(&mut x, 320);
            x.reverse();
            self.normalized(&x)
        })
    }
}
/// The draw convention is a part of the initial condition.
struct Seed(u64);
impl Seed {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(11400714819323198485);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(13787848793156543929);
        x = (x ^ (x >> 27)).wrapping_mul(10723151780598845931);
        ((x ^ (x >> 31)) >> 12) as f64 * 2_f64.powi(-52) + 2_f64.powi(-53)
    }
    fn gaussian(&mut self, start: usize) -> Vec<f64> {
        let mut v = vec![0.; start];
        while v.len() < 2 * M {
            let (a, b) = (self.next() * 2. - 1., self.next() * 2. - 1.);
            let r = a * a + b * b;
            if r < 1. && r > 0. {
                let scale = (-2. * r.ln() / r).sqrt();
                v.extend([scale * a, scale * b]);
            }
        }
        v
    }
}
fn inner(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y).map(|(x, y)| x * y).sum()
}
fn length(v: &mut [f64], target: f64) {
    let scale = target / inner(v, v).sqrt();
    for p in v {
        *p *= scale;
    }
}
/// Reconstruct the three longest chosen histories by reversing each
/// spring separately. Only the seeds, aperture and energy come from the design.
fn conditioned(w: &Setup, key: &str, seed: u64, energy: f64) -> World {
    let project = |z: &mut [f64]| match key {
        "Whole" => {}
        "Bath" => z[..20].fill(0.),
        "Seated" => {
            z[8..10].fill(0.);
            z[18..20].fill(0.);
        }
        _ => panic!(),
    };
    let d = match key {
        "Bath" => 444,
        "Seated" => 460,
        _ => 464,
    };
    let radius = (2. * energy).sqrt();
    let [mut u, mut v] = w.rows();
    project(&mut u);
    project(&mut v);
    let a = 1. / (radius * inner(&u, &u).sqrt());
    let b = 1. / (radius * inner(&v, &v).sqrt());
    length(&mut u, 1.);
    length(&mut v, 1.);
    let rho = inner(&u, &v);
    for (x, y) in v.iter_mut().zip(&u) {
        *x -= y * rho;
    }
    length(&mut v, 1.);
    let angle = rho.acos();
    let left = angle - b.acos();
    let right = a.acos();
    let n = (d / 2 - 1) as i32;
    let peak = 1. - a * a - (b - a * rho).powi(2) / (1. - rho * rho);
    let mut src = Seed(seed);
    let mut chosen = None;
    for _ in 0..100_000 {
        let phi = left + src.next() * (right - left);
        let frac = 1. - (a / phi.cos()).max(b / (angle - phi).cos()).powi(2);
        if src.next() * peak.powi(n) <= frac.powi(n) {
            let y = frac * (src.next().ln() / n as f64).exp();
            chosen = Some((phi, y));
            break;
        }
    }
    let (phi, y) = chosen.unwrap();
    let mut z = src.gaussian(0);
    project(&mut z);
    let (h, l) = (inner(&u, &z), inner(&v, &z));
    for i in 0..z.len() {
        z[i] -= u[i] * h + v[i] * l;
    }
    length(&mut z, radius * y.sqrt());
    for i in 0..z.len() {
        z[i] += radius * (1. - y).sqrt() * (u[i] * phi.cos() + v[i] * phi.sin());
    }
    w.world(&z)
}
fn compare(w: &Setup, x: &World, r: super::Row<'_>) {
    near(r.f("hand"), x.z[B][0]);
    near(r.f("p_b"), x.z[B][1] * 8_f64.sqrt());
    near(r.f("tip"), x.z[L][0]);
    near(r.f("p_tip"), x.z[L][1]);
    let s = w.normalized(x);
    near(0.5 * inner(&s, &s), r.f("energy"));
    near(w.heat(x), r.f("bath"));
}
/// Replay the loaded pair from the 232 published initial pairs without
/// sharing the projection algorithm. Then follow every conditional twin.
fn double(w: &Setup, past: &World, energy: f64) {
    let mut a = Vec::new();
    let mut b = Vec::new();
    visit("initial", |r| {
        assert_eq!(r.u("site") * 2, a.len());
        a.extend([r.f("s_written"), r.f("p_written")]);
        b.extend([r.f("s_constructed"), r.f("p_constructed")]);
    });
    for z in [&a, &b] {
        assert_eq!(z.len(), 2 * M);
        assert!(z[..20].iter().all(|&x| x == 0.));
        close(0.5 * inner(z, z), energy, 1e-10);
    }
    close(inner(&a, &b), 0., 1e-10);
    for (u, v) in a.iter().zip(w.normalized(past)) {
        close(*u, v, 1e-10);
    }
    let mut q = [w.world(&a), w.world(&b)];
    for z in &mut q {
        z.fit();
    }
    let mut first = [0; 4];
    let mut word = Vec::new();
    let sign = |u: f64| i32::from(u >= 1.) - i32::from(u <= -1.);
    let mut count = 0;
    visit("double", |r| {
        let tick = r.u("tick");
        count += 1;
        for x in &mut q {
            w.advance(x, tick);
        }
        let read = |x: &World| {
            let [l, p] = x.stops.unwrap();
            [
                x.z[B][0],
                8f64.sqrt() * x.z[B][1],
                x.z[L][0],
                x.z[L][1],
                l[1].powi(2) * 0.5,
                p[1].powi(2) * 0.5,
            ]
        };
        let [old, new] = q.each_ref().map(read);
        for (a, k) in old
            .into_iter()
            .zip(["hand", "p_b", "tip", "p_tip", "k_minus", "k_plus"])
        {
            close(r.f(k), a, 1e-10);
        }
        for (a, k) in new.into_iter().zip([
            "other_hand",
            "other_b",
            "other_tip",
            "other_p",
            "other_minus",
            "other_plus",
        ]) {
            close(r.f(k), a, 1e-10);
        }
        let gap = |i: usize| (old[i] - new[i]).abs();
        let d = (0..4).map(gap).fold(0., f64::max);
        let k = gap(4).max(gap(5));
        close(r.f("difference"), d, 1e-10);
        close(r.f("work"), k, 1e-10);
        if tick <= 18 * 32 {
            assert!(d < 1e-10 && k < 1e-10);
        }
        for (i, h) in [1e-9, 1e-6, 0.01].into_iter().enumerate() {
            if first[i] == 0 && d > h {
                first[i] = tick;
            }
        }
        let marks = |a: [f64; 6]| [sign(a[0]), sign(a[2])];
        if first[3] == 0 && marks(old) != marks(new) {
            first[3] = tick;
        }
        if tick <= 384 {
            assert_eq!(tick, word.len());
            word.push(marks(old));
        }
    });
    assert_eq!(count, 1409);
    assert_eq!(word.len(), 385);
    for x in q {
        assert_eq!(x.first, [419, 500]);
    }
    assert_eq!(first, [715, 750, 816, 905]);
    visit("precision", |r| {
        assert!(r.f("error") < 1e-9 && r.yes("clear"));
        if r.s("test") == "rebuilt" || r.s("test") == "fixed" && r.u("rate") == 32 {
            assert!(r.f("err_18") < 1e-10 && r.f("work_18") < 1e-10);
            assert!(r.u("fine") > 18 * r.u("rate"));
        } else if matches!(r.s("test"), "fixed" | "swapped") {
            assert!((0.0007..0.0011).contains(&r.f("err_18")));
        }
        if r.s("test") != "wide" {
            assert_eq!(r.u("minus"), r.u("other_minus"));
            assert_eq!(r.u("plus"), r.u("other_plus"));
        }
        if r.s("test") == "fixed" && r.u("rate") == 32 {
            assert_eq!(["fine", "mid", "coarse", "sign"].map(|k| r.u(k)), first);
        }
    });
    let mut seeds = std::collections::BTreeSet::new();
    visit("matches", |r| {
        if r.u("history_end") == 41 {
            assert!(seeds.insert((r.s("ensemble").to_owned(), r.u("seed"))));
        }
    });
    let n = seeds.len();
    let mut hits = [0; 3];
    let mut counts = [[0_usize; 4]; 3];
    let mut dense = Vec::new();
    visit("sequence", |r| {
        let (key, seed) = (r.s("ensemble"), r.u("seed"));
        assert!(seeds.remove(&(key.to_owned(), seed)));
        let mut x = conditioned(w, key, seed as u64, energy);
        x.fit();
        // Check the same 144 samples on four nested grids with both
        // receivers installed. The original grid observes every eighth tick.
        let population = ["Whole", "Seated", "Bath"]
            .iter()
            .position(|&p| p == key)
            .unwrap();
        let mut first = [usize::MAX; 4];
        for (tick, &marks) in word.iter().enumerate() {
            w.advance(&mut x, tick);
            if marks != [sign(x.z[B][0]), sign(x.z[L][0])] {
                for (slot, stride) in first.iter_mut().zip([8, 4, 2, 1]) {
                    if tick % stride == 0 {
                        *slot = (*slot).min(tick);
                    }
                }
            }
        }
        assert!(first[0] > 320);
        for (n, date) in counts[population].iter_mut().zip(first) {
            *n += usize::from(date > 320);
        }
        if first[3] > 320 {
            dense.push((population, seed, first[3]));
        }
        assert_eq!((r.u("prefix"), r.u("loaded_prefix")), (41, 41));
        w.advance(&mut x, 4096);
        assert_eq!(x.first, [r.i("hit_minus"), r.i("hit_plus")]);
        for (b, key) in x.stops.unwrap().iter().zip(["k_minus", "k_plus"]) {
            close(b[1].powi(2) / 2., r.f(key), 1e-10);
        }
        hits[x.first.iter().filter(|&&v| v >= 0).count()] += 1;
    });
    assert!(seeds.is_empty());
    assert_eq!(hits, [142, 2, 0]);
    assert_eq!(counts, [[11, 3, 3, 2], [64, 24, 6, 3], [69, 23, 5, 3]]);
    dense.sort_unstable();
    assert_eq!(
        dense,
        [
            (0, 179, 333),
            (0, 279, 331),
            (1, 79, 326),
            (1, 331, 325),
            (1, 503, 327),
            (2, 13, 324),
            (2, 69, 333),
            (2, 382, 333)
        ]
    );
    println!("Same time step · matched through 10 at 41, 81, 161 and 321 readings {counts:?}");
    println!("Double · {count} paired frames, first disagreements {first:?}, {n} conditional continuations {hits:?}");
}

pub fn check() {
    let w = Setup::new();
    let past = w.light(1., true);
    let e = w.heat(&past);
    near(e, 19.688329466566);
    double(&w, &past, e);
    let mut matched = [
        ("written", past.clone()),
        ("Whole_longest", conditioned(&w, "Whole", 42, e)),
        ("Seated_longest", conditioned(&w, "Seated", 15, e)),
        ("Bath_longest", conditioned(&w, "Bath", 5, e)),
    ];
    let mut frames = 0;
    visit("episodes", |r| {
        if let Some((_, z)) = matched.iter_mut().find(|(k, _)| *k == r.s("case")) {
            w.advance(z, (r.f("time") * 32.) as usize);
            compare(&w, z, r);
            frames += 1;
        }
    });
    assert_eq!(frames, 4 * 305);
    let mut paid = [
        ("intact_like", w.light(1., false)),
        ("cut_like", past.clone()),
        ("intact_unlike", w.light(-1., false)),
        ("intact_alone", w.light(0., false)),
    ];
    for (_, x) in &mut paid {
        x.fit();
    }
    let mut checked = 0;
    visit("flight", |r| {
        if let Some((_, x)) = paid.iter_mut().find(|(k, _)| *k == r.s("case")) {
            w.advance(x, r.u("tick"));
            let [[l, v], [p, u]] = x.stops.unwrap();
            near(x.z[B][0], r.f("hand"));
            near(x.z[L][0], r.f("tip"));
            near(l, r.f("q_minus"));
            near(p, r.f("q_plus"));
            near(u, r.f("v_plus"));
            near(v, r.f("v_minus"));
            near(w.heat(x), r.f("internal"));
            checked += 1;
        }
    });
    assert_eq!(checked, 3 * 705 + 577);
    visit("output", |r| {
        if let Some((_, x)) = paid.iter().find(|(k, _)| *k == r.s("case")) {
            assert_eq!(x.first, [r.i("hit_minus"), r.i("hit_plus")]);
        }
    });
    let mut hits = 0;
    visit("strokes", |r| {
        if !r.s("case").ends_with("_plain") {
            return;
        }
        let mut z =
            Seed(r.u("seed") as u64).gaussian(if r.s("case") == "Whole_plain" { 0 } else { 20 });
        length(&mut z, (2. * e).sqrt());
        let mut x = w.world(&z);
        x.fit();
        w.advance(&mut x, 128 * 32);
        assert_eq!(x.first, [r.i("hit_minus"), r.i("hit_plus")]);
        for (b, k) in x.stops.unwrap().iter().zip(["k_minus", "k_plus"]) {
            close(b[1] * b[1] / 2., r.f(k), 1e-10);
        }
        hits += 1;
    });
    assert_eq!(hits, 3);
    println!("Independent elastic replay · {frames} readings, {checked} moving output records, {hits} screened candidates");
}
