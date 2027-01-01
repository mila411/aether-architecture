//! An involution on the warm sphere.
//! At the midpoint reflect just the part of the momentum invisible to
//! all samples. Protect the launch component too in the written case.
use super::{
    add, component, dot, energy, frame, include, perpendicular, Cradle, Frame, Reading, Run, State,
};
use aether_cradle::lab::{boost, Source};
use std::fmt::Write;

type Four = [f64; 4];
fn project(rows: &[Vec<f64>; 4], z: &[f64]) -> Four {
    rows.each_ref().map(|r| dot(r, z))
}
fn opposite(x: f64, y: f64) -> bool {
    x.abs().min(y.abs()) > 1e-9 && x * y < 0.
}
fn reflect(odd: &[f64], basis: &[Vec<f64>]) -> Vec<f64> {
    let mut partner = odd.to_vec();
    add(&mut partner, &perpendicular(odd.to_vec(), basis), -2.);
    partner
}
// At both sample times, away from all the half-integer bin edges.
// Reflection of a coordinate around zero leaves its margin unchanged.
struct Margin(Vec<(Vec<f64>, Vec<f64>)>);
impl Margin {
    fn new(rows: &[State]) -> Self {
        let mut checks = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let scale = 1e6 / if i % 4 == 1 { aether_cradle::ROOT8 } else { 1. };
            let part = |j| component(row, j).into_iter().map(|x| x * scale).collect();
            checks.push((part(0), part(1)));
        }
        Self(checks)
    }
    fn clear(&self, e: &[f64], o: &[f64]) -> bool {
        self.0.iter().all(|(a, b)| {
            let u = dot(a, e);
            let v = dot(b, o);
            [u + v, u - v]
                .into_iter()
                .all(|t| (t - t.round()).abs() < 0.5 - 1e-4)
        })
    }
}
#[derive(Default)]
struct Checks {
    max: f64,
    done: usize,
}
impl Checks {
    fn replay(
        &mut self,
        w: &Cradle,
        mid: [State; 2],
        paid: [f64; 2],
        half: usize,
        stride: usize,
        dose: f64,
    ) {
        let [mut x, mut y] = mid;
        for _ in 0..half {
            w.back(&mut x);
            w.back(&mut y);
        }
        let initial = [w.received(&x), w.received(&y)];
        for t in 0..=2 * half {
            if t % stride == 0 {
                self.max = self.max.max(Reading::at(&x).gap(Reading::at(&y)));
            }
            if t != 2 * half {
                w.step(&mut x);
                w.step(&mut y);
            }
        }
        for ((z, p), old) in [&x, &y].into_iter().zip(paid).zip(initial) {
            self.max = self
                .max
                .max((w.received(z) - old - p).abs())
                .max((z.energy() - 20. - dose).abs());
        }
        assert!(self.max < 1e-9);
        self.done += 1;
    }
}
fn measure(w: &Cradle, half: usize, stride: usize, all: &[usize], dose: f64, n: usize) -> String {
    let Frame {
        mut span,
        pay,
        samples,
    } = frame(w, half, stride, all);
    let mut pulse = w.launch(Source::Like);
    w.run(&mut pulse, half);
    if dose > 0. {
        include(&mut span, &pulse);
    }
    let margin = Margin::new(&samples);
    let residual = |s: &State| perpendicular(component(s, 1), &span);
    let rows = samples.iter().chain((dose > 0.).then_some(&pulse));
    // Bound any unrounded change in the odd part on the warm sphere.
    let max_shift = rows
        .map(|r| 2. * (80. * energy(&residual(r))).sqrt())
        .fold(0., f64::max);
    assert!(max_shift < 1e-11);
    let even = pay.each_ref().map(|row| component(row, 0));
    let odd = pay.each_ref().map(|row| component(row, 1));
    let hidden = pay.each_ref().map(residual);
    let (a, b) = (component(&pulse, 0), component(&pulse, 1));
    let (mut plus, mut plus2, mut flip, mut clear, mut cause, mut effect_clear) =
        (0, 0, 0, 0, 0, 0);
    let (mut mean, mut other, mut square) = (0., 0., 0.);
    let mut check = Checks::default();
    for seed in 0..n {
        let z = w.warm(seed as u64, 20.);
        let mut e = component(&z, 0);
        let mut o = component(&z, 1);
        let hidden_part = project(&hidden, &o);
        let work = |s: &[f64], v: &[f64]| {
            let l = project(&even, s);
            let r = project(&odd, v);
            let net = 2. * dot(&l, &r);
            [net, net - 4. * dot(&l, &hidden_part)]
        };
        let [blank, blank2] = work(&e, &o);
        let c = boost(dot(&a, &e) + dot(&b, &o), dose, true);
        add(&mut e, &a, c);
        add(&mut o, &b, c);
        let [x, y] = work(&e, &o);
        plus += usize::from(x > 1e-9);
        plus2 += usize::from(y > 1e-9);
        mean += x;
        other += y;
        square += (x - y).powi(2);
        let switched = opposite(x, y);
        let changed = opposite(x - blank, y - blank2);
        if switched || changed {
            let ok = margin.clear(&e, &o);
            flip += usize::from(switched);
            clear += usize::from(switched && ok);
            cause += usize::from(changed);
            effect_clear += usize::from(changed && ok);
        }
        if seed < 4 || (check.done < 8 && switched) {
            let mid = |v: &[f64]| {
                w.state(e.iter().zip(v).flat_map(|(&u, &j)| [u, j]).collect())
                    .unwrap()
            };
            check.replay(
                w,
                [mid(&o), mid(&reflect(&o, &span))],
                [x, y],
                half,
                stride,
                dose,
            );
        }
    }
    let d = n as f64;
    format!("{stride},{dose},{n},{},{plus},{plus2},{flip},{clear},{cause},{effect_clear},{:.12},{:.12},{:.12},{max_shift:.6e},{},{:.6e}\n",
        span.len(),mean/d,other/d,(square/d).sqrt(),check.done,check.max)
}
pub(super) fn survey(run: &Run, w: &Cradle, half: usize, all: &[usize]) {
    let mut table=String::from("stride,dose,n,basis,positive,other_positive,flip,clear,effect_flip,effect_clear,mean,other_mean,rms_gap,max_shift,replays,error\n");
    for stride in [32, 64, 128, 256, 512] {
        for dose in [0., 20.] {
            write!(
                table,
                "{}",
                measure(
                    w,
                    half,
                    stride,
                    all,
                    dose,
                    if run.small { 64 } else { 65536 }
                )
            )
            .unwrap();
        }
    }
    run.write("partners", &table);
}
