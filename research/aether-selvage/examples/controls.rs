use super::*;

pub fn brake() {
    println!("brake,A,B,angle,twist,heat,reflection,max_A,first_B,outcome,reserve");
    let l = Source::LEVEL.prepare(N).unwrap();
    for brake in (0..=40).map(|k| k as f64 / 200.).chain([0.25, 0.5, 1.]) {
        let m = Material {
            brake,
            ..Material::FREE
        };
        let r = observe(&l, m, 384., 128, |_| {}).unwrap();
        let f = r.end;
        let e = f.ledger;
        println!(
            "{brake:.4},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{},{},{:.7e}",
            e.loads.0,
            e.loads.1,
            f.motion.angle.0,
            f.motion.angle.1,
            e.brake.sum(),
            e.reflected.sum(),
            e.extremes().0,
            num(r.marks.0[1]),
            r.outcome(MARGIN).unwrap(),
            r.remaining
        );
    }
}
pub fn eyes() {
    println!("pair,time,Ay_1,Ay_2,By_1,By_2,spin_1,spin_2,A_1,A_2,B_1,B_2,power_gap,signed_gap,return_gap");
    let m = Material::FREE;
    let wave = Source::LEVEL.prepare(N).unwrap();
    let mut times = vec![];
    for (id, other, rig) in [
        (
            "mirror",
            Source {
                past: Past::Negative,
                ..Source::LEVEL
            }
            .prepare(N)
            .unwrap(),
            m,
        ),
        (
            "compensated",
            wave.clone().turn_c(0.713).unwrap(),
            Material {
                start: Pair(0., -0.713),
                ..m
            },
        ),
        ("input", wave.clone().turn_c(0.713).unwrap(), m),
    ] {
        for j in 0..80 {
            let cut = if j < 60 {
                1.0625 + (j as f64) / 8.
            } else {
                9.7 + (j - 60) as f64 * 2.
            };
            if times.len() == j {
                times.push(observe(&wave, m, cut, N, |_| {}).unwrap().end);
            }
            let a = times[j];
            let b = observe(&other, rig, cut, N, |_| {}).unwrap().end;
            let c = a.motion.meet(m, wave.field(a.launch(m)).unwrap()).unwrap();
            let d = b
                .motion
                .meet(rig, other.field(b.launch(rig)).unwrap())
                .unwrap();
            let gap =
                |x: [Pair; 2], y: [Pair; 2]| ((x[0] - y[0]).norm2() + (x[1] - y[1]).norm2()).sqrt();
            println!("{id},{cut:.4},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.7e},{:.7e},{:.7e}",
                c.outgoing[0].1,d.outgoing[0].1,c.outgoing[1].1,d.outgoing[1].1,a.motion.rate.1,b.motion.rate.1,
                a.ledger.loads.0,b.ledger.loads.0,a.ledger.loads.1,b.ledger.loads.1,
                (c.flux.loads-d.flux.loads).norm2().sqrt(),gap(c.outgoing,d.outgoing),gap(c.return_wave,d.return_wave));
        }
    }
}

pub fn refine() {
    println!(
        "rig,stroke,n,cut,A,B,angle,twist,fast,slow,first_fast,first_slow,peak_error,reserve,steps"
    );
    for (id, stroke) in [
        ("moving", Stroke::Level),
        ("twin", Stroke::Level),
        ("damped", Stroke::Level),
        ("free", Stroke::Level),
        ("free", Stroke::Reversed),
        ("free", Stroke::Clipped),
        ("whorl", Stroke::Reversed),
    ] {
        for n in [128, 256, 512] {
            let m = rig(id).unwrap();
            let l = Source {
                stroke,
                ..Source::LEVEL
            }
            .prepare(n)
            .unwrap();
            let r = run(&l, m, Installation::JOINED, horizon(stroke), n, |_| {}).unwrap();
            let y = r.end;
            println!("{id},{},{n},{:.0},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{:.9e},{:.9e},{}",
                stroke.name(),y.time,y.ledger.loads.0,y.ledger.loads.1,y.motion.angle.0,y.motion.angle.1,
                y.payment.work.0,y.payment.work.1,num(r.marks.0[0]),num(r.marks.0[1]),r.peak_error,r.remaining,r.steps);
        }
    }
}
