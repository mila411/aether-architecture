//! A second calculation in absolute displacements and ordinary speeds.
//! The only shared data are the archived states, dates and material ratio.
use super::{close, visit};
use std::collections::BTreeMap;
type State<const N: usize> = [[f64; 4]; N];
type Grad<const N: usize> = (State<N>, f64);
#[derive(Clone, Copy)]
struct Body<const N: usize> {
    q: State<N>,
    rho: f64,
    bill: f64,
}
fn add<const N: usize>(mut x: State<N>, dx: &State<N>, step: f64) -> State<N> {
    for (a, b) in x.iter_mut().zip(dx) {
        for (p, &v) in a.iter_mut().zip(b) {
            *p += step * v;
        }
    }
    x
}
fn lengths<const N: usize>(q: &State<N>, i: usize) -> (f64, f64) {
    let j = (i + 1) % N;
    (q[j][0] - q[i][0], q[j][1] - q[i][1])
}
fn forces<const N: usize>(q: &State<N>, rho: f64, off: Option<usize>) -> Grad<N> {
    let mut v = [[0.; 4]; N];
    let mut work = 0.;
    for i in 0..N {
        let j = (i + 1) % N;
        let (x, y) = lengths(q, i);
        let t = x + y * y / 2.;
        let fy = (1. + t) * y;
        let mut fx = t;
        if let Some(site) = off {
            if i == site || j == site {
                let d = (q[(site + 1) % N][1] - q[(site + N - 1) % N][1]) / 2.;
                fx = x + d * d / 2.;
                work += (fx - t) * (q[i][2] - q[j][2]);
            }
        }
        v[i][0] = q[i][2];
        v[i][1] = q[i][3];
        v[i][2] += rho * rho * fx;
        v[j][2] -= rho * rho * fx;
        v[i][3] += fy;
        v[j][3] -= fy;
    }
    (v, work)
}
fn well(a: f64, b: f64, z: f64, v: f64) -> Option<i8> {
    if a >= 0. {
        return None;
    }
    let mut right = (-a / 3.).sqrt();
    let mut left = -right;
    let slope = |s: f64| s.powi(3) + a * s + b;
    if slope(left) <= 0. || slope(right) >= 0. {
        return None;
    }
    for _ in 0..54 {
        let k = (left + right) / 2.;
        if slope(k) > 0. {
            left = k;
        } else {
            right = k;
        }
    }
    let top = (left + right) / 2.;
    let u = |s: f64| s.powi(4) / 4. + a * s * s / 2. + b * s;
    Some(if u(z) + v * v / 2. >= u(top) {
        0
    } else if z > top {
        1
    } else {
        -1
    })
}
impl<const N: usize> Body<N> {
    fn new(s: &State<N>, rho: f64) -> Self {
        let mut q = [[0.; 4]; N];
        let (mut u, mut v) = (0., 0.);
        for (i, &[x, y, a, b]) in s.iter().enumerate() {
            q[i] = [u, v, rho * a, b];
            u += x;
            v += y;
        }
        close(u, 0., 1e-10);
        close(v, 0., 1e-10);
        Self { q, rho, bill: 0. }
    }
    fn delta(&self, s: &State<N>) -> f64 {
        let mut peak = 0.0_f64;
        for (i, p) in s.iter().enumerate() {
            let (x, y) = lengths(&self.q, i);
            let w = self.q[i];
            for (a, b) in p.iter().zip([x, y, w[2] / self.rho, w[3]]) {
                peak = peak.max((a - b).abs());
            }
        }
        peak
    }
    fn mark(&self, i: usize) -> Option<i8> {
        let (l, m, r) = (self.q[(i + N - 1) % N], self.q[i], self.q[(i + 1) % N]);
        let d = (r[1] - l[1]) / 2.;
        well(
            2. + r[0] - l[0] + 3. * d * d,
            d * (2. * m[0] - l[0] - r[0]),
            m[1] - (r[1] + l[1]) / 2.,
            m[3] - (r[3] + l[3]) / 2.,
        )
    }
    fn clear(&self) -> bool {
        (0..N).all(|i| self.mark(i).is_none())
    }
    fn energy(&self) -> f64 {
        let mut h = 0.;
        for i in 0..N {
            let (x, y) = lengths(&self.q, i);
            let [_, _, u, v] = self.q[i];
            h += (x + y * y / 2.).powi(2) + y * y + (u / self.rho).powi(2) + v * v;
        }
        h / 2.
    }
    fn step(&mut self, h: f64, off: Option<usize>) {
        let f = |q: &State<N>| forces(q, self.rho, off);
        let (a, u) = f(&self.q);
        let (b, v) = f(&add(self.q, &a, h / 2.));
        let (c, x) = f(&add(self.q, &b, h / 2.));
        let (d, y) = f(&add(self.q, &c, h));
        for i in 0..N {
            for k in 0..4 {
                self.q[i][k] += h * (a[i][k] + 2. * (b[i][k] + c[i][k]) + d[i][k]) / 6.;
            }
        }
        self.bill += h * (u + 2. * (v + x) + y) / 6.;
    }
}
const KEYS: [usize; 6] = [14, 91, 322, 336, 1526, 1624];
const RATE: i64 = 512;
const SUB: i64 = RATE / 16;
const DT: f64 = 1. / (RATE as f64);

pub fn thermal() {
    let mut data = BTreeMap::new();
    visit("snapshots", |r| {
        let v = data
            .entry((r.u("seed"), r.i("t")))
            .or_insert([[[0.; 4]; 16]; 2]);
        for (k, end) in ["a", "b"].into_iter().enumerate() {
            v[k][r.u("site")] = ["x", "y", "a", "b"].map(|s| r.f(&format!("{s}_{end}")));
        }
    });
    assert_eq!(data.len(), 24);
    let mut worst = 0.0_f64;
    let mut cnt = 0;
    visit("refine", |r| {
        let seed = r.u("seed");
        if !KEYS.contains(&seed) || r.u("rate") != 64 {
            return;
        }
        let (old, new) = (r.u("site"), r.u("dest"));
        let (quiet, end) = (r.i("quiet"), r.i("meet"));
        let pair = &data[&(seed, 0)];
        for i in 0..16 {
            for k in 0..4 {
                if k != 1 || !(i == old || (i + 1) % 16 == old) {
                    assert_eq!(pair[0][i][k], pair[1][i][k]);
                }
            }
        }
        close(
            Body::new(&pair[0], 0.25).energy(),
            Body::new(&pair[1], 0.25).energy(),
            1e-10,
        );
        for (j, initial) in pair.iter().enumerate() {
            let side = (r.i("side") as i8) * if j == 0 { 1 } else { -1 };
            let next = r.i(if j == 0 { "a" } else { "b" }) as i8;
            let mut w = Body::new(initial, 0.25);
            let mut back = w;
            for _ in 0..RATE {
                assert_eq!(back.mark(old), Some(side));
                back.step(-DT, None);
            }
            assert_eq!(back.mark(old), Some(side));
            let h = w.energy();
            for k in 1..=end * SUB {
                w.step(DT, None);
                if ((quiet - 8) * SUB..=quiet * SUB).contains(&k) {
                    assert!(w.clear());
                }
                if k + RATE >= end * SUB {
                    assert_eq!(w.mark(new), Some(next));
                }
                if k == quiet * SUB || k == end * SUB {
                    worst = worst.max(w.delta(&data[&(seed, k / SUB)][j]));
                }
            }
            assert_eq!(w.mark(old), None);
            close(h, w.energy(), 1e-8);
            cnt += 1;
        }
    });
    assert_eq!(cnt, 12);
    println!(
        "RK4 · {cnt} thermal histories, largest gap or arrival component difference {worst:.3e}"
    );
    assert!(worst < 2e-6);
    price(&data[&(1624, 0)][0]);
}

/// Bracket a disappearance directly on smaller grids, independently
/// of the tick at which the archived calculation noticed it.
fn price(p: &State<16>) {
    for rate in [512, 1024, 2048] {
        let mut times = [0.; 3];
        for (j, limit) in [0, rate / 4, rate * 8].into_iter().enumerate() {
            let mut w = Body::new(p, 0.25);
            let h = w.energy();
            let dt = 1. / (rate as f64);
            let mut timely = true;
            let mut clear = true;
            let mut held = true;
            let mut run = [0; 2];
            let mut peak = [0; 2];
            let mut when = [None; 2];
            for k in 1..=48 * rate {
                w.step(dt, (k <= limit).then_some(14));
                if times[j] == 0. && w.mark(14).is_none() {
                    times[j] = k as f64 * dt;
                }
                if (40 * rate / 16..=48 * rate / 16).contains(&k) {
                    clear &= w.clear();
                }
                if k >= 3 * rate {
                    let side = w.mark(6);
                    for (ix, d) in [1, -1].into_iter().enumerate() {
                        run[ix] = if side == Some(d) { run[ix] + 1 } else { 0 };
                        peak[ix] = peak[ix].max(run[ix]);
                        if run[ix] > rate {
                            when[ix].get_or_insert(k);
                        }
                    }
                }
                if (690 * rate / 16..=706 * rate / 16).contains(&k) {
                    timely &= w.mark(6) == Some(1);
                    held &= w.mark(6).is_some();
                }
            }
            close(w.energy(), h + w.bill, 1e-8);
            if j < 2 {
                assert!(clear);
                assert_eq!(timely, j == 0);
                assert_eq!(when[0].is_some(), j == 0);
                assert_eq!(when[1], None);
            }
            if rate == 2048 {
                println!("Longest runs (+,−), in intervals after quiet {:?}, first full unit ends at {when:?}",peak.map(|n|(n-1).max(0)));
                println!("Case 1624 · off for {limit} ticks, cost {:.9}, old lost by {:.9}, new shape throughout {held}, retained {timely}",w.bill,times[j]);
            }
        }
        assert!(
            times[0] + 1. / (rate as f64) < times[1].min(times[2]),
            "{times:?}"
        );
    }
}

pub fn forward() {
    let mut data = BTreeMap::new();
    visit("launch", |r| {
        let key = (r.f("temp") > 0., r.u("copy"), r.i("t"));
        let v = data.entry(key).or_insert([[0.; 4]; 12]);
        v[r.u("site")] = ["x", "y", "a", "b"].map(|s| r.f(s));
    });
    assert_eq!(data.len(), 24);
    let mut deltas = [0.0_f64; 5];
    for hot in [false, true] {
        let end = if hot { 146 } else { 145 };
        for j in 0..2 {
            let get = |t: i64| &data[&(hot, j, t)];
            let mut w = Body::new(get(-384), 1.);
            let h = w.energy();
            let sign = if j == 0 { -1 } else { 1 };
            let mut changed = None;
            for k in 1 - 384 * SUB..=384 * SUB {
                w.step(DT, None);
                if (-end * SUB..=(-end + 16) * SUB).contains(&k) {
                    assert_eq!(w.mark(5), Some(sign));
                }
                if k.abs() <= RATE / 4 {
                    assert!(w.clear());
                }
                if ((end - 16) * SUB..=end * SUB).contains(&k) {
                    assert_eq!(w.mark(8), Some(sign));
                }
                if k == 0 {
                    let mut alt = w;
                    let [a, b, ..] = &mut alt.q;
                    std::mem::swap(&mut a[3], &mut b[3]);
                    changed = Some(alt);
                } else if (1..=end * SUB).contains(&k) {
                    let c = changed.as_mut().unwrap();
                    c.step(DT, None);
                    if k >= (end - 16) * SUB {
                        assert_eq!(c.mark(8), Some(-sign));
                    }
                }
                for (n, at) in [-end, 16 - end, 0, end, 384].into_iter().enumerate() {
                    if k == at * SUB {
                        deltas[n] = deltas[n].max(w.delta(get(at)));
                    }
                }
            }
            close(h, w.energy(), 1e-6);
        }
    }
    println!("RK4 · four complete flights, component differences {deltas:?}");
    for (actual, limit) in deltas.into_iter().zip([5e-7, 5e-7, 2e-6, 2e-5, 1e-3]) {
        assert!(actual < limit);
    }
}
impl<const N: usize> Body<N> {
    fn triple(&self, i: usize) -> f64 {
        let mut value = 0.;
        for j in [(i + N - 1) % N, i, (i + 1) % N] {
            let [_, _, u, v] = self.q[j];
            value += (u / self.rho).powi(2) + v * v;
            if j != (i + 1) % N {
                let (x, y) = lengths(&self.q, j);
                value += y * y + (x + y * y / 2.).powi(2);
            }
        }
        value / 2.
    }
}
/// Re-detect the first two one-unit events in chronological order.
/// Keep adjacent and equal-site repeats and refuse simultaneous hits.
pub fn single() {
    let mut data = BTreeMap::new();
    visit("pulses", |r| {
        data.entry((r.u("seed"), r.u("copy")))
            .or_insert([[0.; 4]; 12])[r.u("site")] = ["x", "y", "a", "b"].map(|s| r.f(s));
    });
    let mut count = 0;
    visit("blind", |r| {
        if !matches!(r.s("pair"), "repeat" | "reverse") {
            return;
        }
        let seed = r.u("seed");
        let j = r.u("copy");
        let p = &data[&(seed, j)];
        let mut w = Body::new(p, 1.);
        let h = w.energy();
        let mut seen = [false; 12];
        let mut last = [0_i8; 12];
        let mut span = [0; 12];
        let mut times = Vec::new();
        let (old, new) = (r.u("i"), r.u("j"));
        let (left, right) = (r.i("first") * SUB, r.i("second") * SUB);
        let mut quiet = 0;
        let mut start = None;
        let mut held = [true; 2];
        for k in 0..=right {
            if k != 0 {
                w.step(DT, None);
            }
            if (left - RATE..=left).contains(&k) {
                held[0] &= w.mark(old) == Some(r.i("a") as i8);
            }
            if (right - RATE..=right).contains(&k) {
                held[1] &= w.mark(new) == Some(r.i("b") as i8);
            }
            if ((r.i("gap") - 8) * SUB..=r.i("gap") * SUB).contains(&k) {
                assert!(w.clear());
            }
            if k % SUB != 0 {
                continue;
            }
            let mut hits = 0;
            for i in 0..12 {
                let a = w.mark(i);
                seen[i] |= a.is_none();
                let side = a.unwrap_or(0);
                span[i] = if side == 0 {
                    0
                } else if side != last[i] {
                    1
                } else {
                    span[i] + 1
                };
                last[i] = side;
                if seen[i] && span[i] == 17 {
                    hits += 1;
                    times.push((k, i, side));
                }
            }
            assert!(hits <= 1);
            if !times.is_empty() && w.clear() {
                quiet += 1;
            } else {
                quiet = 0;
            }
            if quiet == 9 && start.is_none() {
                start = Some((k / SUB, w.triple(new)));
            }
        }
        assert_eq!(
            times,
            [(left, old, r.i("a") as i8), (right, new, r.i("b") as i8)]
        );
        assert_eq!(w.mark(old), None);
        let (end, origin) = start.unwrap();
        let gain = w.triple(new) - origin;
        assert_eq!(end, r.i("gap"));
        close(w.energy(), h, 1e-6);
        assert_eq!(held, [true, true]);
        close(gain, r.f("gain"), 2e-4);
        println!("RK4 · {seed}/{j}, dense holds {held:?}, gain {gain:.7}");
        count += 1;
    });
    assert_eq!(count, 6);
}
