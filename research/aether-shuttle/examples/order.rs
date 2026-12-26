use super::num;
use aether_shuttle::{
    bridge::Side,
    combined::GAIN,
    pairing::cards,
    resolution::Estimate,
    shuttle::{race, FEE, STROKE},
    thermal::{infer, observe, Sample},
};

pub fn thresholds() {
    println!("speed,fee,n,marks,lag,critical,linear_l,linear_r,estimate_l,estimate_r");
    for u in [0., 0.15625, 0.25] {
        for fee in [FEE, 3. / 128., 0.028, 0.029] {
            for n in [128, 512, 2048] {
                let trial = race(u, STROKE, fee, 3, n).unwrap();
                let r = trial.run.end;
                let lag = r.right.shaft.first.unwrap() - r.left.shaft.first.unwrap();
                for k in [8, 32, 128, 1024] {
                    let [l, h] = cards(&trial, n, k).unwrap();
                    let a = l.threshold(Side::Left, GAIN, 1.).unwrap();
                    let b = h.threshold(Side::Right, GAIN, 0.).unwrap();
                    println!(
                        "{u},{fee},{n},{k},{lag:.11},{:.11},{:.11},{:.11},{:.11},{:.11}",
                        u - lag,
                        a.linear,
                        b.linear,
                        a.integrated,
                        b.integrated
                    );
                }
            }
        }
    }
}

pub fn order() {
    println!("speed,gain,bend,linear_l,linear_r,critical_l,critical_r,nominal,dual,dark,corrected,agrees,lag_fraction,predicted");
    for u in [-0.25, 0., 0.125, 0.15625, 0.158203125, 0.25, 0.375] {
        let (w, v) = observe(u, 2048, 4096, true).unwrap();
        let keep = STROKE / (STROKE + FEE);
        let [l, h] = cards(&w, 2048, 1024).unwrap();
        let a = l.threshold(Side::Left, GAIN, 1.).unwrap();
        let b = h.threshold(Side::Right, GAIN, 0.).unwrap();
        let e = w.run.end;
        let truth = (e.right.shaft.first.unwrap() - e.left.shaft.first.unwrap()) / 2.;
        for (gain, bend) in [
            (1., 0.),
            (0.9, 0.),
            (0.7, 0.),
            (1., 0.005),
            (1., 0.1),
            (0., 0.),
        ] {
            let p = v
                .iter()
                .map(|s| Sample {
                    heat: s.heat * gain,
                    slide: s.slide * (1. + bend * s.slide),
                    ..*s
                })
                .collect::<Vec<_>>();
            let raw = infer(&p, keep).filter(|p| p.accepted()).map(|p| p.drift);
            let result = Estimate::read(&l, &p, keep).unwrap();
            let d = result.dark;
            let c = result.lit;
            let agrees = result.drift().is_some();
            let estimate = result.lag();
            println!(
                "{u},{gain},{bend},{:.11},{:.11},{:.11},{:.11},{},{},{},{},{agrees},{truth:.11},{}",
                a.linear,
                b.linear,
                a.integrated,
                b.integrated,
                num(raw),
                num(c.map(|q| q.captured)),
                num(d),
                num(c.map(|q| q.fit.drift)),
                num(estimate)
            );
        }
    }
}

/// An intentionally difficult neighbourhood of the measured reversal.
/// Each fee gets a fresh run. Only the density changes on a saved strip.
pub fn nulls() {
    use aether_shuttle::{
        resolution::{stable, thin, Estimate},
        thermal::observe_at,
    };
    println!("speed,fee,n,marks,critical,dual,dark,drift,thin_drift,wind,lag_fraction,predicted,thin_lag,order");
    for n in [1024, 2048, 4096] {
        for u in [0., 0.25] {
            for fee in [
                FEE, 0.02747, 0.02748, 0.027485, 0.027487, 0.027489, 0.02750, 0.02751,
            ] {
                if u == 0. && fee != FEE {
                    continue;
                }
                let (t, v) = observe_at(u, n, 8192, true, fee).unwrap();
                let e = t.run.end;
                let truth = (e.right.shaft.first.unwrap() - e.left.shaft.first.unwrap()) / 2.;
                let [l, _] = cards(&t, n, 1024).unwrap();
                let keep = STROKE / (STROKE + fee);
                for marks in [2048, 4096, 8192] {
                    let k = 8192 / marks;
                    let p = v.iter().skip(k - 1).step_by(k).copied().collect::<Vec<_>>();
                    let a = Estimate::read(&l, &p, keep).unwrap();
                    let b = thin(&l, &p, keep).unwrap();
                    println!(
                        "{u},{fee},{n},{marks},{:.11},{},{},{},{},{},{truth:.11},{},{},{}",
                        a.threshold.integrated,
                        num(a.lit.map(|c| c.captured)),
                        num(a.dark),
                        num(a.drift()),
                        num(b.drift()),
                        stable(a.drift(), b.drift()),
                        num(a.lag()),
                        num(b.lag()),
                        stable(a.lag(), b.lag())
                    );
                }
            }
        }
    }
}
