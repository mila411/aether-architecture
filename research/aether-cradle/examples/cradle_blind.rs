#![forbid(unsafe_code)]
//! Seek an exchange of opposite sign between equal local readings.
//! Use the adjoint only for preparation. Replay both histories forward.
mod common;
#[path = "blind/partners.rs"]
mod partners;
use aether_cradle::{
    energy,
    lab::{add, dot, normalize},
    sight::Reading,
    Cradle, Flow, Setting, State, B, L, U,
};
use common::Run;
use std::fmt::Write;

const LOCAL: [usize; 4] = [2 * B, 2 * B + 1, 2 * L, 2 * L + 1];
fn component(x: &State, p: usize) -> Vec<f64> {
    x.values().iter().skip(p).step_by(2).copied().collect()
}
fn perpendicular(mut v: Vec<f64>, basis: &[Vec<f64>]) -> Vec<f64> {
    for _ in 0..2 {
        for b in basis {
            let a = dot(b, &v);
            add(&mut v, b, -a);
        }
    }
    v
}
struct Pair {
    x: State,
    y: State,
    dimension: usize,
}
struct Frame {
    span: Vec<Vec<f64>>,
    pay: [State; 4],
    samples: Vec<State>,
}
fn include(span: &mut Vec<Vec<f64>>, row: &State) {
    let mut v = perpendicular(component(row, 1), span);
    if energy(&v) > 5e-21 {
        normalize(&mut v, 0.5);
        span.push(v);
    }
}
fn frame(w: &Cradle, half: usize, stride: usize, channels: &[usize]) -> Frame {
    assert_eq!(2 * half % stride, 0);
    let mut local = LOCAL.map(|i| w.unit(i));
    let mut pay: [State; 4] = std::array::from_fn(|i| w.unit(2 * U + i));
    let mut span = Vec::new();
    let mut samples = Vec::new();
    for t in 0..=half {
        if (half - t) % stride == 0 {
            // Midpoint momenta contribute odd displacements and
            // even velocities. This also constrains the earlier sample.
            for &j in channels {
                include(&mut span, &local[j]);
                samples.push(local[j].clone());
            }
        }
        if t < half {
            for row in local.iter_mut().chain(&mut pay) {
                w.back(row);
            }
        }
    }
    Frame { span, pay, samples }
}
fn seek(w: &Cradle, half: usize, stride: usize, channels: &[usize]) -> Pair {
    let Frame { span, pay, .. } = frame(w, half, stride, channels);
    // A cross term between the even and odd parts produces the work.
    // Four trial vectors, one for each receiver component. The largest
    // cross term found supplies a witness, with no optimality claim.
    let mut best = None;
    let mut score = -1.;
    for row in &pay {
        let mut o = perpendicular(component(row, 1), &span);
        if energy(&o) < 1e-20 {
            continue;
        }
        normalize(&mut o, 10.);
        let mut e = vec![0.; o.len()];
        for a in &pay {
            let c = dot(&component(a, 1), &o);
            add(&mut e, &component(a, 0), c);
        }
        let s = energy(&e);
        if s > score {
            score = s;
            // Even a trace with no measurable transfer gets a full
            // forward replay, including the unobserved relative mode.
            if s < 1e-22 {
                e = component(&w.warm(0, 20.), 0);
            }
            normalize(&mut e, 10.);
            best = Some((e, o));
        }
    }
    let (e, o) = best.unwrap();
    let mut x = w
        .state(e.into_iter().zip(o).flat_map(|(q, p)| [q, p]).collect())
        .unwrap();
    let mut y = x.clone();
    y.reverse();
    for _ in 0..half {
        w.back(&mut x);
        w.back(&mut y);
    }
    Pair {
        x,
        y,
        dimension: span.len(),
    }
}
struct Files {
    survey: String,
    series: String,
    initial: String,
}
struct Test<'a> {
    label: &'a str,
    half: usize,
    stride: usize,
    channels: &'a [usize],
    save: bool,
}
fn replay(w: &Cradle, pair: &Pair, t: Test, out: &mut Files) {
    let Test {
        label,
        half,
        stride,
        channels,
        save,
    } = t;
    let (mut x, mut y) = (pair.x.clone(), pair.y.clone());
    let scale = w.scale();
    let mut fx = Flow::default();
    let mut fy = fx;
    let (mut a, mut b) = (Reading::at(&x), Reading::at(&y));
    let (mut ix, mut iy) = (0., 0.);
    let (mut seen, mut between, mut full) = (0_f64, 0_f64, 0_f64);
    let (mut opposite, mut gaps) = (0, 0);
    let (ex, ey) = (w.received(&x), w.received(&y));
    if save {
        for (j, (u, v)) in x.values().iter().zip(y.values()).enumerate() {
            writeln!(out.initial, "{j},{u:.17e},{v:.17e}").unwrap();
        }
    }
    for i in 0..=2 * half {
        if i > 0 {
            w.metered(&mut x, &mut fx);
            w.metered(&mut y, &mut fy);
            let (p, q) = (Reading::at(&x), Reading::at(&y));
            ix += scale.infer(a, p).net();
            iy += scale.infer(b, q).net();
            (a, b) = (p, q);
        }
        let gap = channels
            .iter()
            .map(|&j| (a.values()[j] - b.values()[j]).abs())
            .fold(0., f64::max);
        full = full.max(a.gap(b));
        let sampled = i % stride == 0;
        if sampled {
            seen = seen.max(gap);
            gaps += usize::from(
                channels
                    .iter()
                    .any(|&j| a.round(1e-6).values()[j] != b.round(1e-6).values()[j]),
            );
        } else {
            between = between.max(gap);
        }
        if fx.net() * fy.net() < -1e-12 {
            opposite += 1;
        }
        if save {
            write!(out.series, "{i},{sampled}").unwrap();
            for v in a
                .values()
                .into_iter()
                .chain(b.values())
                .chain([fx.net(), fy.net(), ix, iy])
            {
                write!(out.series, ",{v:.15}").unwrap();
            }
            writeln!(out.series, ",{gap:.6e}").unwrap();
        }
    }
    let mut target = pair.y.clone();
    target.reverse();
    let reversal = x
        .values()
        .iter()
        .zip(target.values())
        .map(|(i, j)| (i - j).abs())
        .fold(0., f64::max);
    let balance = |z: &State, start: f64, f: Flow, u: f64| {
        (z.energy() - 20.)
            .abs()
            .max((w.received(z) - start - f.net()).abs())
            .max((u - f.net()).abs())
    };
    let error = balance(&x, ex, fx, ix).max(balance(&y, ey, fy, iy));
    assert!(error < 1e-8);
    if !label.starts_with("held") {
        assert!(seen < 1e-8 && reversal < 1e-8 && (fx.net() + fy.net()).abs() < 1e-8);
    }
    let s = w.setting();
    writeln!(out.survey,"{label},{},{},{half},{stride},{},{},{},{seen:.6e},{between:.6e},{full:.6e},{gaps},{ex:.12},{ey:.12},{:.12},{:.12},{ix:.12},{iy:.12},{opposite},{reversal:.6e},{error:.6e}",
      s.rate,s.swapped,channels.len(),1+2*half/stride,pair.dimension,fx.net(),fy.net()).unwrap();
}

fn main() {
    let run = Run::start();
    let mut out=Files{
        survey:String::from("design,rate,swap,half,stride,channels,count,basis,observed,between,all,round_gaps,e1,e2,w1,w2,i1,i2,opposite,reversal,error\n"),
        series:String::from("tick,seen,b1,bv1,x1,xv1,b2,bv2,x2,xv2,w1,w2,i1,i2,gap\n"),
        initial:String::from("coordinate,one,two\n"),
    };
    let s = Setting::default();
    let w = Cradle::new(s).unwrap();
    let all = &[0, 1, 2, 3];
    let half = 8 * s.rate;
    for stride in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512] {
        let p = seek(&w, half, stride, all);
        replay(
            &w,
            &p,
            Test {
                label: "sample",
                half,
                stride,
                channels: all,
                save: stride == 128,
            },
            &mut out,
        );
    }
    for (label, channels) in [
        ("positions", &[0, 2][..]),
        ("probe", &[2, 3]),
        ("hand", &[0, 1]),
        ("extension", &[2]),
    ] {
        let p = seek(&w, half, 1, channels);
        replay(
            &w,
            &p,
            Test {
                label,
                half,
                stride: 1,
                channels,
                save: false,
            },
            &mut out,
        );
    }
    let fixture = seek(&w, half, 128, all);
    for rate in [16, 32, 64, 128, 256] {
        if run.small && rate != 64 {
            continue;
        }
        for swapped in [false, true] {
            let line = Cradle::new(Setting { rate, swapped, ..s }).unwrap();
            let half = 8 * rate;
            let stride = 4 * rate;
            for (label, p) in [
                ("held", &fixture),
                ("refitted", &seek(&line, half, stride, all)),
            ] {
                replay(
                    &line,
                    p,
                    Test {
                        label,
                        half,
                        stride,
                        channels: all,
                        save: false,
                    },
                    &mut out,
                );
            }
        }
    }
    partners::survey(&run, &w, half, all);
    run.write("cadence", &out.survey);
    run.write("blind", &out.series);
    run.write("initial", &out.initial);
}
