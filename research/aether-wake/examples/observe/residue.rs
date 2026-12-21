use aether_wake::{guide::reference, history::order::*, *};

fn after(mut w: Ring<8>, law: Law) -> (f64, f64, f64, f64) {
    let e = w.energy();
    let (mut b, mut l, mut error) = (0., 0., 0f64);
    for _ in 0..128 {
        let f = w.step(law);
        b += power(&f.bonds);
        l += power(&f.leak);
        error = error.max((w.energy() + l + b - e).abs());
    }
    (b, l, w.energy(), error)
}

pub fn residue() {
    println!("word,order,leak,before,motion,common,contrast,bonds,direct,left,fixed_bonds,fixed_direct,fixed_left,margin,crossed,error");
    let mut count = 0;
    let y = Pair(0., 1.);
    for x in 0..=u16::MAX {
        let symbols: [usize; 8] = std::array::from_fn(|i| usize::from((x >> (2 * i)) & 3));
        if !(0..4).all(|n| symbols.iter().filter(|s| **s == n).count() == 2) {
            continue;
        }
        let word: String = symbols
            .iter()
            .rev()
            .map(|n| ['A', 'B', 'C', 'D'][*n])
            .collect();
        let start = Ring(symbols.map(|n| [X, X * (-1.), y, y * (-1.)][n]));
        assert_eq!((start.energy(), start.common()), (8., 0.));
        count += 1;
        for reverse in [false, true] {
            for leak in [0., 1. / 1024., 1. / 128., 1. / 16.] {
                let law = Law {
                    leak,
                    reverse,
                    ..Law::default()
                };
                let mut w = start;
                let mut before = 0.;
                for _ in 0..16 {
                    before += w.step(law).energy();
                }
                let e = w.energy();
                let (b, l, r, p) = after(w, law);
                let (fb, fl, fr, q) = after(w, Law { twist: 0., ..law });
                let error = p.max(q).max((before + e - 8.).abs());
                assert!(error < 1e-9 && fb < w.contrast() + 1e-9);
                assert!(r <= e * (1. - leak).powi(128) + 1e-10);
                let margin = b - w.contrast();
                println!("{word},{},{leak},{before:.10e},{e:.10e},{:.10e},{:.10e},{b:.10e},{l:.10e},{r:.10e},{fb:.10e},{fl:.10e},{fr:.10e},{margin:.10e},{},{error:.5e}",usize::from(reverse),w.common(),w.contrast(),margin>8e-8);
            }
        }
    }
    assert_eq!(count, 2520);
}

pub fn joint() {
    let (_, gate) = reference();
    println!("case,gap,order,delay,prior_first,motion,first,by16,peak16,grants,through128,bonds,attempts,left,error");
    for gap in 1..=48 {
        let inputs = [Order::Early, Order::Late, Order::Even, Order::Uneven]
            .map(|o| (o, transmit(o, gap, Setup::default())));
        let target = inputs[..2]
            .iter()
            .map(|(_, (w, _))| w.energy())
            .fold(f64::MAX, f64::min);
        let amplitude = (target / N as f64).sqrt();
        for (o, (w, h)) in inputs {
            for (name, line) in [
                ("raw", w),
                (
                    "angles",
                    Ring(w.0.map(|z| z * (amplitude / z.power().sqrt()))),
                ),
            ] {
                if name == "angles" && matches!(o, Order::Even | Order::Uneven) {
                    continue;
                }
                for delay in 0..=16 {
                    let r = aether_wake::history::order::joint(line, delay, gate);
                    if delay == 0 {
                        assert_eq!(r.grants, service(line, Law::default()));
                    }
                    println!("{name},{gap},{},{delay},{},{:.12e},{},{},{:.12e},{},{},{:.12e},{:.12e},{:.12e},{:.4e}",o.name(),h.first,line.energy(),r.first,(1..=16).contains(&r.first),r.peak16,r.grants,r.through128,r.bonds,r.attempts,r.left,r.error);
                }
            }
        }
    }
}

pub fn norms() {
    let (_, gate) = reference();
    let setup = Setup::default();
    println!("case,gap,order,prior_first,original,removed,motion,common,first,by16,light16,light128,left,grants,error");
    for gap in 1..=48 {
        let inputs = [Order::Early, Order::Late].map(|o| (o, transmit(o, gap, setup)));
        let target = inputs
            .iter()
            .map(|(_, (w, _))| w.energy())
            .fold(f64::MAX, f64::min);
        let amplitude = (target / N as f64).sqrt();
        for (order, (start, past)) in inputs {
            let e = start.energy();
            let equal = Ring(start.0.map(|z| z * (target / e).sqrt()));
            let directions = Ring(start.0.map(|z| z * (amplitude / z.power().sqrt())));
            let sizes = Ring(equal.0.map(|z| X * z.power().sqrt()));
            for (name, w) in [
                ("raw", start),
                ("matched", equal),
                ("angles", directions),
                ("sizes", sizes),
                ("uniform", Ring([X * amplitude; N])),
            ] {
                let mut line = w;
                let initial = w.energy();
                let dump = if name == "raw" { 0. } else { e - target };
                let mut error = (initial + dump - e).abs();
                let (mut first, mut out, mut early) = (0, 0., 0.);
                for i in 1..=128 {
                    let f = line.step(setup.law).energy();
                    if first == 0 && f >= gate {
                        first = i;
                    }
                    out += f;
                    if i == 16 {
                        early = out;
                    }
                    error = error.max((line.energy() + out - initial).abs());
                }
                assert!(error < 1e-9);
                println!("{name},{gap},{},{},{e:.12e},{dump:.12e},{initial:.12e},{:.12e},{first},{},{early:.12e},{out:.12e},{:.12e},{},{error:.4e}",order.name(),past.first,w.common(),(1..=16).contains(&first),line.energy(),service(w,setup.law));
            }
        }
    }
}
