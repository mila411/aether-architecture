#![forbid(unsafe_code)]
//! Independent free-skin audit. Reverse the side of incidence at x>0
//! while keeping the same preparations. Use energy cells, a bracketed
//! impulse and retarded coordinates instead of the main stepping code.
#[macro_use]
#[path = "support/csv.rs"]
mod csv;

use aether_drum::{
    drum::{Bridge, Profile},
    field::{prepare, Field, Grid, Spot},
    lab::trial,
};
use csv::{table, Check};
use std::{env, f64::consts::PI, fs, path::Path};

const C: f64 = 8.;
const MASS: f64 = 4.;

#[derive(Default, Clone, Copy)]
struct Total {
    value: f64,
    low: f64,
}
impl Total {
    fn add(&mut self, x: f64) {
        let y = self.value + x;
        self.low += if x.abs() > self.value.abs() {
            (self.value - y) + x
        } else {
            (x - y) + self.value
        };
        self.value = y;
    }
    fn get(self) -> f64 {
        self.value + self.low
    }
}

struct Column {
    i: usize,
    side: usize,
    s: f64,
    left: usize,
    cells: Vec<f64>,
}
impl Column {
    // Positive k is impulse in incident coordinates. All depths are
    // advanced at the *same* local midpoint velocity u+k/2.
    fn turn(&mut self, mu: &[f64], u: f64) -> Check<(f64, f64)> {
        let impulse = |k: f64| {
            let v = u + 0.5 * k;
            self.cells
                .iter()
                .zip(mu.windows(2))
                .map(|(e, p)| e * (p[0] - p[1]) / (C - p[1] * v))
                .sum::<f64>()
        };
        let (mut lo, mut hi) = (0., 2. * impulse(-2. * u));
        if !(hi <= C / 4. && u.abs() + hi / 2. < C / 2. && impulse(hi) <= hi) {
            return Err("unresolved normal impulse".into());
        }
        for _ in 0..56 {
            let k = 0.5 * (hi + lo);
            if k == lo || k == hi {
                break;
            }
            if impulse(k) > k {
                lo = k
            } else {
                hi = k
            }
        }
        let k = 0.5 * (hi + lo);
        let v = u + 0.5 * k;
        let mut next = 0.;
        for (e, p) in self.cells.iter_mut().zip(mu.windows(2)) {
            let j = *e * (p[0] - p[1]) / (C - p[1] * v);
            let after = *e - v * j;
            if !(after.is_finite() && after >= 0.) {
                return Err("bad optical energy".into());
            }
            *e = next;
            next = after;
        }
        self.left -= 1;
        Ok((k * self.s, next))
    }
}

#[derive(Default)]
struct Record {
    source: [f64; 2],
    reply: [f64; 2],
    k: f64,
    p: f64,
    length: f64,
    de: f64,
    dp: f64,
}

fn audit(grid: Grid, f: &Field, profile: Profile, reverse: bool) -> Check<Record> {
    let m = grid.rate() / 4;
    let n = grid.len_x();
    let h = grid.h();
    let mu: Vec<_> = (0..=m)
        .map(|j| {
            let t = j as f64 / m as f64;
            if profile == Profile::Cosine {
                (PI * t).cos()
            } else {
                1. - 2. * t
            }
        })
        .collect();
    let mut columns = Vec::new();
    let mut loc = vec![None; n];
    for z in f.planes().iter().flatten() {
        if loc[z.i].is_none() {
            loc[z.i] = Some(columns.len());
            let side = usize::from(grid.x(z.i) > 0.);
            let s = if reverse && side == 1 { -1. } else { 1. };
            columns.push(Column {
                i: z.i,
                side,
                s,
                left: 0,
                cells: vec![0.; m],
            });
        }
    }
    let (mut plus, mut minus) = (vec![0.; n], vec![0.; n]);
    let (mut source, mut reply) = ([Total::default(); 2], [Total::default(); 2]);
    let mut out = Record::default();
    for tick in 0..f.planes().len() + m - 1 {
        if let Some(plane) = f.planes().get(tick) {
            for z in plane {
                let c = &mut columns[loc[z.i].unwrap()];
                c.cells[0] = z.a * z.a;
                c.left = m;
                source[c.side].add(z.a * z.a * h);
            }
        }
        if columns.iter().all(|x| x.left == 0) {
            continue;
        }
        let (mut e, mut p) = (Total::default(), Total::default());
        for c in columns.iter_mut().filter(|c| c.left > 0) {
            // Constant characteristic labels between kicks. Each index
            // is touched at most once per time step in its own array.
            let r = (c.i + n - tick % n) % n;
            let l = (c.i + tick) % n;
            let (j, exit) = c.turn(&mu, c.s * (plus[r] + minus[l]))?;
            plus[r] += j / 2.;
            minus[l] += j / 2.;
            reply[c.side].add(exit * h);
            for (&x, &a) in c.cells.iter().zip(&mu) {
                e.add(x * h);
                p.add(c.s * x * a * h / C);
            }
        }
        let (mut motion, mut momentum) = (Total::default(), Total::default());
        for &u in plus.iter().chain(&minus) {
            motion.add(u * u * h);
            momentum.add(u * h);
        }
        out.source = source.map(Total::get);
        out.reply = reply.map(Total::get);
        out.k = motion.get();
        out.p = momentum.get();
        e.add(out.k);
        p.add(out.p);
        for a in 0..2 {
            let s = if reverse && a == 1 { -1. } else { 1. };
            e.add(out.reply[a] - out.source[a]);
            p.add(-s * (out.source[a] + out.reply[a]) / C);
        }
        out.de = out.de.max(e.get().abs());
        out.dp = out.dp.max(p.get().abs());
    }
    assert!(columns.iter().all(|c| c.cells.iter().all(|&x| x == 0.)));
    out.length = plus.iter().chain(&minus).filter(|&&x| x != 0.).count() as f64 * h;
    assert!(out.de < 1e-13 && out.dp < 1e-13);
    assert!(out.p * out.p <= out.length * out.k * (1. + 1e-12));
    Ok(out)
}

#[derive(Clone, Copy)]
struct Setting {
    n: usize,
    d: f64,
    delay: f64,
    dose: f64,
    bend: Profile,
}

fn measure(out: &mut csv::Table, z: Setting) -> Check {
    let g = Grid::new(z.n)?;
    let positive = z.dose.sqrt();
    let beam = |b| {
        prepare(
            g,
            z.delay + 0.5,
            &[
                Spot::new(-z.d / 2., 0., positive),
                Spot::new(z.d / 2., z.delay, b),
            ],
        )
    };
    let f = beam(positive)?;
    let main = trial(f.clone(), z.bend, Bridge::default(), z.delay + 1.)?;
    let reference = audit(g, &f, z.bend, false)?;
    let err = (reference.reply[0] - main.ports[0])
        .abs()
        .max((reference.reply[1] - main.ports[1]).abs())
        .max((reference.k - main.stores.front).abs())
        .max((reference.p - main.stores.momentum).abs());
    assert!(err < 1e-13);
    let reverse = audit(g, &f, z.bend, true)?;
    assert_eq!(reference.source, reverse.source);
    let mut rows = vec![("same", reference), ("opposed", reverse)];
    // A new section prepared with the scalar price condition deduced
    // from a separate trial. No feedback wire joins these two runs.
    if z.d == 8. && z.delay == 8. {
        rows.push((
            "matched",
            audit(g, &beam(main.ports[0].sqrt())?, z.bend, true)?,
        ));
    }
    let profile = if z.bend == Profile::Cosine {
        "cosine"
    } else {
        "linear"
    };
    for (label, r) in rows {
        let sign = if label == "same" { 1. } else { -1. };
        let [a, b] = r.source;
        let [l, h] = r.reply;
        let price = a + b + (a * a + b * b) / (2. * MASS * C * C);
        let recoil = -(a + sign * b) / C;
        let floor = r.p * r.p / (2. * g.length());
        let sharp = r.p * r.p / r.length;
        let ratio = r.k / z.dose.powi(4);
        assert!(r.k > 0.);
        if label == "opposed" && z.d == 8. && z.delay == 8. {
            assert!(r.length <= 2.5 && h > b);
            assert!((r.p - (r.k - 2. * (a - l)) / C).abs() < 1e-13);
        }
        row!(
            out,
            label,
            z.n,
            profile,
            z.d,
            z.delay,
            z.dose,
            a,
            b,
            price,
            recoil,
            l,
            h,
            a - l,
            h - b,
            r.k,
            r.p,
            r.length,
            floor,
            sharp,
            ratio,
            err,
            r.de,
            r.dp
        );
    }
    Ok(())
}
fn main() -> Check {
    let args: Vec<_> = env::args().collect();
    let [_, p, mode] = &args[..] else {
        return Err("expected DIRECTORY core|extend|all".into());
    };
    if !matches!(mode.as_str(), "core" | "extend" | "all") {
        return Err("unrecognised mode".into());
    }
    let dir = Path::new(p);
    fs::create_dir_all(dir)?;
    let header="case,n,bend,distance,gap,dose,a,b,price,recoil,left,right,loss,gain,k,p,support,floor,sharp,quartic,replay_error,de,dp";
    if mode != "extend" {
        let mut out = table(dir, "normal", header)?;
        for n in [32, 64] {
            for (d, delay) in [
                (2., 0.),
                (2., 0.75),
                (2., 1.5),
                (2., 2.),
                (2., 2.5),
                (2., 3.25),
                (2., 14.),
                (8., 7.875),
                (8., 8.),
                (8., 8.125),
            ] {
                measure(
                    &mut out,
                    Setting {
                        n,
                        d,
                        delay,
                        dose: 0.25,
                        bend: Profile::Cosine,
                    },
                )?;
            }
        }
    }
    if mode != "core" {
        let mut out = table(dir, "antipodes", header)?;
        for n in [16, 32, 64, 128, 256] {
            for bend in [Profile::Cosine, Profile::Linear] {
                for i in [1, 2, 3, 4, 6, 8, 10, 12, 14] {
                    let dose = 2_f64.powi(-i);
                    let base = Setting {
                        n,
                        bend,
                        d: 8.,
                        delay: 8.,
                        dose,
                    };
                    measure(&mut out, base)?;
                    if n <= 128 && [2, 6, 10].contains(&i) {
                        for delay in [8. - 1. / n as f64, 8. + 1. / n as f64, 8.125] {
                            measure(&mut out, Setting { delay, ..base })?;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
