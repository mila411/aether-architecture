//! Point the instrument at a real turn, then reopen the by-products.
use super::{close, flag};
use aether_landfall::{
    collector::{collect, Feed},
    energy, Draw, Radiance, NORMAL,
};

pub fn collector() {
    println!("case,units,sign,price,source,first,report,captured,admitted,outside,moving,a,b,c,d,same_peak,opposed_peak,same_acts,opposed_acts,opposed_stroke,opposed_turns");
    for units in 0..=64 {
        let price = f64::from(units) / 64.;
        for case in Feed::CASES {
            for s in [1., -1.] {
                let r = collect(s, price, case);
                let available = energy(&r.admitted);
                let outside = energy(&r.outside);
                close(
                    r.input,
                    r.first + r.report + r.captured + available + outside,
                );
                let v = &r.admitted[..4];
                let law = NORMAL.with_report(price);
                let same = law.meet([s, v[0], v[1], v[2]]);
                let opposed = law.meet([-s, v[0], v[1], v[2]]);
                let peak = |e: aether_landfall::Encounter| {
                    e.0.iter().map(|m| m.speed.abs()).fold(0., f64::max)
                };
                println!("{},{units},{s},{price},{:.17},{:.17},{:.17},{:.17},{available:.17},{outside:.17},{},{:.17},{:.17},{:.17},{:.17},{:.17},{:.17},{},{},{},{}",
                    case.name(),r.input,r.first,r.report,r.captured,r.admitted.iter().filter(|&&v|v!=0.).count(),
                    v[0],v[1],v[2],v[3],peak(same),peak(opposed),same.acts(),opposed.acts(),opposed.0[0].stroke(),opposed.bodies());
            }
        }
    }
}

fn run(case: Feed, price: f64, pause: usize, q: f64) {
    let material = NORMAL.with_report(price);
    let supply = collect(1., price, case);
    let initial = Radiance::new(supply.admitted);
    let start = energy(initial.light());
    let (mut premature, mut quiet, mut single, mut negative, mut repeats, mut turns, mut jam) =
        (0, 0, 0, 0, 0, 0, 0);
    let mut work = 0.;
    let mut err = 0_f64;
    let trials = 128;
    for seed in 0..trials {
        let mut field = initial.clone();
        let mut random = Draw::new(seed);
        let mut cost = 0.;
        for _ in 0..pause {
            let Some((_, e)) = field.stir(material, &mut random).unwrap() else {
                break;
            };
            cost += e.work();
        }
        premature += flag(cost > 0.);
        field.admit(q);
        let (mut p, mut m) = (0, 0);
        for _ in 0..64 {
            let Some((_, e)) = field.stir(material, &mut random).unwrap() else {
                jam += 1;
                break;
            };
            cost += e.work();
            turns += e.bodies();
            for s in e.strokes() {
                p += flag(s == 1);
                m += flag(s == -1);
            }
        }
        work += cost;
        single += flag(p == 1 && m == 0);
        quiet += flag(p + m == 0);
        negative += flag(p == 0 && m == 1);
        repeats += flag(p + m > 1);
        close(start + q * q, cost + energy(field.light()));
        err = err.max((start + q * q - cost - energy(field.light())).abs());
    }
    println!("{},{price},{pause},{q},{trials},{},{start:.17},{premature},{quiet},{single},{negative},{repeats},{turns},{jam},{work:.17},{err:.17}",case.name(),initial.light().len());
}
pub fn transfer() {
    println!("case,price,pause,question,seeds,moving,admitted,early_runs,silent,one_positive,one_negative,repeats,turns,stalled,work,max_error");
    for case in Feed::CASES {
        for price in [0., 0.25, 0.5] {
            for pause in [0, 16] {
                for q in [1., -1.] {
                    run(case, price, pause, q);
                }
            }
        }
    }
}
