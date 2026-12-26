use super::*;
use aether_selvage::{
    experiment::CARRIAGE,
    eye::{infer, Pose},
    solver::{compose, film, watch, Frame},
};

pub fn velocity() {
    println!("rig,target,actual,rotation,strength,taper,n,digits,samples,arm,x1,y1,x2,y2,estimate");
    let row = |id: &str, u: f64, turn: f64, power: f64, taper: f64, n: usize, decimals: u32| {
        let target = Material {
            drift: u,
            ..CARRIAGE
        };
        let m = if id == "moving" {
            target
        } else {
            target.stationary_twin().unwrap()
        };
        let l = Source::calibration(512, power, taper, turn).unwrap();
        let poses = film(&l, m, n, decimals).unwrap();
        let answer = if let Some(hit) = infer(&poses) {
            let [a, b] = hit.points;
            format!(
                "{},{},{:.13},{:.13},{:.13},{:.13},{:.10}",
                hit.samples,
                if hit.arm == 0 { "B" } else { "C" },
                a.0,
                a.1,
                b.0,
                b.1,
                hit.drift
            )
        } else {
            "NA,NA,NA,NA,NA,NA,NA".to_owned()
        };
        println!(
            "{id},{u},{},{turn},{power},{taper},{n},{decimals},{answer}",
            m.drift
        );
    };
    for world in ["moving", "twin"] {
        for j in -4..=4 {
            for turn in [0., 0.713] {
                row(world, j as f64 / 8., turn, 1., 0., 1024, 16)
            }
        }
        for n in [64, 128, 256, 512, 1024] {
            for d in [8, 10, 12, 14, 15, 16] {
                if n != 1024 || d != 16 {
                    row(world, 0.25, 0.713, 1., 0., n, d)
                }
            }
        }
        for strength in [0.5, 0.75, 1.25, 1.5, 2.] {
            row(world, 0.25, 0.713, strength, 0., 1024, 16)
        }
        for taper in [
            -0.00000001,
            0.000000001,
            0.00000001,
            0.00000002,
            0.0000001,
            0.000001,
            0.001,
        ] {
            row(world, 0.25, 0.713, 1., taper, 1024, 16)
        }
    }
}
fn difference(a: Pose, b: Pose) -> f64 {
    a.values()
        .into_iter()
        .zip(b.values())
        .map(|(x, y)| (x - y).abs())
        .fold(0., f64::max)
}

pub fn replay(series: bool) {
    if series {
        println!("frame,time,x1,y1,x2,y2,alpha,beta,copy_x1,copy_y1,copy_x2,copy_y2,copy_alpha,copy_beta,path1,path2,copy_path1,copy_path2,gap");
    } else {
        println!("target,n,samples,duration_b,duration_c,cost_b,cost_c,estimate,copy_estimate,gap,output_gap,x_b,x_c,copy_b,copy_c,error");
    }
    let l = Source::calibration(512, 1., 0., 0.713).unwrap();
    for u in [-0.375, -0.25, -0.125, 0.125, 0.25, 0.375] {
        let m = Material {
            drift: u,
            ..CARRIAGE
        };
        for n in [128, 256, 512, 1024] {
            if series && (u != 0.25 || n != 1024) {
                continue;
            }
            let mut before = vec![];
            let mut actual = Frame::default();
            let original = watch(&l, m, n, 16, |f| {
                before.push(f.motion.stretch);
                actual = f;
            })
            .unwrap();
            let (other, score) = compose(m, 0.713, n).unwrap();
            let mut positions = vec![];
            let mut end = Frame::default();
            let copy = score
                .play(other, n, 16, |p| {
                    positions.push(p.motion.stretch);
                    end = p;
                })
                .unwrap();

            let scale = score.lengths();
            let cost = score.supply();
            let gap = original
                .iter()
                .zip(&copy)
                .map(|(&a, &b)| difference(a, b))
                .fold(0., f64::max);
            if series {
                for i in (0..original.len()).step_by(32) {
                    let t = i as f64 / n as f64;

                    let [a, b, c, d, e, g] = original[i].values();
                    let [h, j, k, r, s, v] = copy[i].values();
                    let x = before[i];
                    let y = positions[i];
                    println!("{i},{t},{a:.13},{b:.13},{c:.13},{d:.13},{e:.13},{g:.13},{h:.13},{j:.13},{k:.13},{r:.13},{s:.13},{v:.13},{:.9},{:.9},{:.9},{:.9},{:.4e}",x.0,x.1,y.0,y.1,difference(original[i],copy[i]));
                }
            } else {
                println!("{u},{n},{},{:.10},{:.10},{:.10},{:.10},{},{},{gap:.7e},{:.7e},{:.9},{:.9},{:.9},{:.9},{:.5e}",
                    original.len(),scale.0,scale.1,cost.0,cost.1,
                    num(infer(&original).map(|h|h.drift)),num(infer(&copy).map(|h|h.drift)),
                    (actual.ledger.loads-end.ledger.loads).norm2().sqrt(),
                    actual.motion.stretch.0,actual.motion.stretch.1,end.motion.stretch.0,end.motion.stretch.1,end.balance(other).abs());
            }
        }
    }
}
pub fn later() {
    println!("rig,amplitude,beta0,cut,n,slow,first_slow,outcome,reserve,peak_error");
    for n in [128, 256, 512] {
        for (id, amplitude, beta, cut) in [
            ("damped", 0.125, -5. * PI / 16., 2048.),
            ("free", 0.03125, 0., 6144.),
        ] {
            let m = Material {
                start: Pair(0., beta),
                ..rig(id).unwrap()
            };
            let l = Source {
                amplitude,
                ..Source::REVERSED
            }
            .prepare(n)
            .unwrap();
            let r = run(&l, m, PAID, cut, n, |_| {}).unwrap();
            println!(
                "{id},{amplitude},{beta:.10},{cut},{n},{:.10},{},{},{:.9e},{:.9e}",
                r.end.payment.work.1,
                num(r.marks.0[1]),
                r.outcome(MARGIN).unwrap(),
                r.remaining,
                r.peak_error
            );
        }
    }
}
