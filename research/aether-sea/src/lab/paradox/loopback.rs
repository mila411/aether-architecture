//! One stationary probe, two independent directional preparations of
//! a winding normal mode on a periodic mesh. The local observer sees
//! only an oscillating hand and the optical displacement at that site.
use super::{frames, harbour, law, material, num, Check, Model, World};
use aether_sea::{
    instruments::{crossings, optical_period, Dials},
    measure::Reading,
    prepare, Law, Sea,
};
use std::f64::consts::TAU;
const WIDTH: f64 = 8.;
const MIN: f64 = 1e-10;

#[derive(Clone, Copy)]
struct Ring<'a> {
    n: usize,
    ticks: usize,
    span: usize,
    wind: f64,
    material: &'a str,
    amplitude: f64,
}
impl Ring<'_> {
    fn launch(self, sign: f64) -> Check<Vec<Reading>> {
        if !(1..=32).contains(&self.span) {
            return Err("expected 1..32 time units".into());
        }
        if !(-0.5..=0.5).contains(&self.wind) {
            return Err("expected |wind| <= 0.5".into());
        }
        let (n, h) = (self.n, WIDTH / self.n as f64);
        let c = law().shear.unwrap().speed();
        let elastic = frames::elastic();
        let (k, model) = match self.material {
            "elastic" => (elastic, Model::default()),
            "relaxing" => (
                Law {
                    opacity: 0.,
                    coupling: 0.,
                    ..law()
                },
                Model::default(),
            ),
            "joint" => (law(), material()),
            "carried" => (
                law(),
                Model {
                    memory: aether_sea::continuum::Memory::Advected,
                    ..material()
                },
            ),
            _ => return Err("expected elastic, relaxing, joint or carried".into()),
        };
        // A homogeneous rotating solution before optical excitation.
        // The rate is never supplied to the reader.
        let mut s = Sea::new([n; 2], h, k, |_, _| frames::hand(k))?;
        let grid_k = 2. * (TAU / (2. * n as f64)).sin() / h;
        prepare::excite(&mut s, |i, _| {
            let (sn, cs) = (TAU * i as f64 / n as f64).sin_cos();
            (self.amplitude * cs, sign * c * grid_k * self.amplitude * sn)
        })?;
        let mut w = World::new(s, model, |_| ([0.; 2], [self.wind, 0.]))?;
        let mut trace = Vec::new();
        for j in 0..=self.span * self.ticks {
            if j > 0 {
                w.step(1. / self.ticks as f64)?;
            }
            let a = w.sea().samples()[0];
            trace.push(Reading {
                clock: [a.n[0], a.n[1]],
                tilt: a.n[2],
                light: a.n[3],
            });
        }
        Ok(trace)
    }
    fn record(self) -> Check<Dials> {
        Ok(Dials {
            a: self.launch(1.)?,
            b: self.launch(-1.)?,
        })
    }
}
fn direction(a: f64, b: f64) -> f64 {
    (b - a) / (a + b)
}
pub(super) fn periods() -> Check {
    let d = harbour::parse(std::io::stdin().lock())?;
    let a = optical_period(&d.a, MIN)?;
    let b = optical_period(&d.b, MIN)?;
    println!("first_positive_interval,first_negative_interval,apparent_asymmetry");
    println!("{a:.10e},{b:.10e},{:.10e}", direction(a, b));
    Ok(())
}

pub(super) fn record(args: &[&str]) -> Check {
    if args.len() > 3 {
        return Err("expected ring [WIND [LAW [SPAN]]]".into());
    }
    let r = Ring {
        n: 32,
        ticks: 32,
        wind: args.first().map_or(Ok(0.4), |s| s.parse())?,
        material: args.get(1).copied().unwrap_or("elastic"),
        span: args.get(2).map_or(Ok(8), |s| s.parse())?,
        amplitude: 1e-6,
    };
    harbour::print_dials(&r.record()?)
}

pub(super) fn cycle() -> Check {
    println!("law,n,ticks,span,amplitude,wind,positive_turns,negative_turns,asymmetry,elastic_grid,elastic_limit,grid_error");
    let c = law().shear.unwrap().speed();
    for (material, n, ticks, amplitude) in [
        ("elastic", 8, 16, 1e-6),
        ("elastic", 16, 16, 1e-6),
        ("elastic", 16, 32, 1e-6),
        ("elastic", 32, 32, 1e-6),
        ("relaxing", 16, 32, 1e-6),
        ("joint", 16, 32, 1e-6),
        ("joint", 32, 32, 1e-6),
        ("carried", 16, 32, 1e-6),
        ("carried", 32, 32, 1e-6),
        ("joint", 16, 32, 0.002),
        ("joint", 16, 32, 0.),
    ] {
        for wind in [0., 0.4, -0.4] {
            let extend =
                (material == "carried" || (material == "joint" && amplitude > 1e-5)) && n == 16;
            let r = Ring {
                span: if extend { 24 } else { 8 },
                material,
                n,
                ticks,
                amplitude,
                wind,
            };
            let d = r.record()?;
            let windows: &[usize] = if extend { &[8, 24] } else { &[8] };
            for &span in windows {
                let len = 1 + ticks * span;
                let a = optical_period(&d.a[..len], MIN).ok();
                let b = optical_period(&d.b[..len], MIN).ok();
                let bias = a.zip(b).map(|(x, y)| direction(x, y));
                let predicted = wind / c * (TAU / (2. * n as f64)).cos();
                println!(
                "{material},{n},{ticks},{span},{amplitude},{wind},{},{},{},{predicted:.10e},{:.10e},{}",
                num(a),
                num(b),
                num(bias),
                wind / c,
                num(bias.map(|v| v - predicted))
            );
            }
        }
    }
    Ok(())
}

pub(super) fn intervals() -> Check {
    println!("law,n,ticks,span,wind,launch,crossing,local_turn,interval");
    for (material, ticks) in ["elastic", "joint", "carried"]
        .into_iter()
        .flat_map(|k| [(k, 32), (k, 64)])
    {
        let r = Ring {
            n: 32,
            ticks,
            span: 24,
            wind: 0.4,
            material,
            amplitude: 1e-6,
        };
        let d = r.record()?;
        for (label, x) in [("positive", d.a), ("negative", d.b)] {
            let events = crossings(&x, MIN, x.len())?;
            let mut last = None;
            for (i, t) in events.into_iter().enumerate() {
                println!(
                    "{material},{},{},{},{},{label},{},{t:.10e},{}",
                    r.n,
                    r.ticks,
                    r.span,
                    r.wind,
                    i + 1,
                    num(last.map(|prev| t - prev))
                );
                last = Some(t);
            }
        }
    }
    Ok(())
}
