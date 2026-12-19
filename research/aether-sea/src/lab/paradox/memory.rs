//! Independent linear mode test for the storage frame of natural
//! strain. Only the reference solution uses these six coefficients.
use super::{law, Check, Model, World};
use aether_sea::{continuum::Memory, Sea, Turn};
use std::f64::consts::TAU;

type Mode = [f64; 6]; // cosine,sine pairs of displacement, momentum and memory
struct Linear {
    spring: f64,
    shift: f64,
    time: f64,
}
impl Linear {
    fn rate(&self, [x, y, p, q, r, s]: Mode, carry: bool) -> Mode {
        let u = self.shift;
        let m = if carry { u } else { 0. };
        [
            p - u * y,
            q + u * x,
            -self.spring * (x - r) - u * q,
            -self.spring * (y - s) + u * p,
            (x - r) / self.time - m * s,
            (y - s) / self.time + m * r,
        ]
    }
    fn rk4(&self, v: Mode, h: f64, carry: bool) -> Mode {
        let add = |k: Mode, f: f64| std::array::from_fn(|i| v[i] + f * h * k[i]);
        let k1 = self.rate(v, carry);
        let k2 = self.rate(add(k1, 0.5), carry);
        let k3 = self.rate(add(k2, 0.5), carry);
        let k4 = self.rate(add(k3, 1.), carry);
        std::array::from_fn(|i| v[i] + h * (k1[i] + k4[i] + 2. * (k2[i] + k3[i])) / 6.)
    }
}
fn test(n: usize, harmonic: usize, ticks: usize, wind: f64, memory: Memory) -> Check {
    let h = 16. / n as f64;
    let k = TAU * harmonic as f64 / 16.;
    let a = 1e-9;
    let s = law().shear.unwrap();
    let system = Linear {
        spring: (s.speed() * 2. * (k * h / 2.).sin() / h).powi(2),
        shift: wind * (k * h).sin() / h,
        time: s.tau,
    };
    let basis = (0..n)
        .map(|i| (k * h * i as f64).sin_cos())
        .collect::<Vec<_>>();
    let sea = Sea::new([n; 2], h, law(), |i, _| {
        let mut c = Turn::default();
        c.p[3] = a * basis[i].1;
        c
    })?;
    let mut w = World::new(
        sea,
        Model {
            memory,
            ..Model::default()
        },
        |_| ([0.; 2], [wind, 0.]),
    )?;
    let mut edge = [0., 0., 1., 0., 0., 0.];
    let mut carried = edge;
    let (mut e1, mut e2, mut peak, mut x, mut y) = (0_f64, 0_f64, 0_f64, 0., 0.);
    let sub = 1024 / ticks;
    for _ in 0..3 * ticks {
        for _ in 0..sub {
            edge = system.rk4(edge, 1. / 1024., false);
            carried = system.rk4(carried, 1. / 1024., true);
        }
        w.step(1. / ticks as f64)?;
        x = 0.;
        y = 0.;
        for (p, (s, c)) in w.sea().samples().iter().zip(&basis) {
            let value = 2. * p.n[3] / (n as f64 * a);
            x += c * value;
            y += s * value;
        }
        peak = peak.max(x.hypot(y));
        e1 = e1.max((x - edge[0]).hypot(y - edge[1]));
        e2 = e2.max((x - carried[0]).hypot(y - carried[1]));
    }
    println!("{memory:?},{n},{harmonic},{ticks},{wind},{k:.10e},{x:.10e},{y:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
    edge[0],edge[1],carried[0],carried[1],e1/peak,e2/peak);
    Ok(())
}

pub(super) fn memory() -> Check {
    println!("frame,n,harmonic,ticks,wind,k,cosine,sine,edge_cosine,edge_sine,carried_cosine,carried_sine,edge_error,carried_error");
    for (n, t) in [(16, 32), (16, 64), (32, 64)] {
        for m in [1, 3] {
            for wind in [0., 0.3, -0.3] {
                for memory in [Memory::Fixed, Memory::Advected] {
                    test(n, m, t, wind, memory)?;
                }
            }
        }
    }
    Ok(())
}
