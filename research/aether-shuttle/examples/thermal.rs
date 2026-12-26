use super::num;
use aether_shuttle::{
    shuttle::{FEE, STROKE},
    thermal::{calibrate, infer, sample, Sample},
};
fn value(x: f64, digits: u32) -> f64 {
    if digits == 0 {
        return x;
    }
    let m = 10f64.powi(digits as i32);
    (x * m).round() / m
}
pub fn fitting() {
    let kept = STROKE / (STROKE + FEE);
    println!("speed,n,marks,lamps,scale,gain,bend,digits,samples,lit,dark,forward,backward,nominal,spread,pass,captured,corrected,scatter,consistent");
    for u in [-0.25, 0., 0.125, 0.25] {
        for n in [512, 2048, 4096] {
            for extra in [false, true] {
                let lamps = if extra { 2 } else { 1 };
                let raw = sample(u, n, 8192, extra).unwrap();
                for marks in [128, 512, 1024, 2048, 4096, 8192] {
                    let k = 8192 / marks;
                    for (scale, gain, bend, digits) in [
                        (1., 1., 0., 0),
                        (3.7, 1., 0., 0),
                        (1., 0.9, 0., 0),
                        (1., 0.7, 0., 0),
                        (1., 1., 0.005, 0),
                        (1., 1., 0.1, 0),
                        (1., 0., 0., 0),
                        (1., 1., 0., 8),
                        (1., 1., 0., 10),
                        (1., 1., 0., 12),
                    ] {
                        if (n != 2048 || marks != 4096)
                            && (scale != 1. || gain != 1. || bend != 0. || digits != 0)
                        {
                            continue;
                        }
                        let data = raw
                            .iter()
                            .skip(k - 1)
                            .step_by(k)
                            .map(|&s| {
                                let z = Sample {
                                    heat: s.heat * gain,
                                    slide: scale * s.slide * (1. + bend * s.slide),
                                    ..s
                                };
                                Sample::new(z.values().map(|x| value(x, digits)))
                            })
                            .collect::<Vec<_>>();
                        let a = infer(&data, kept);
                        let b = calibrate(&data, kept);
                        print!(
                            "{u},{n},{marks},{lamps},{scale},{gain},{bend},{digits},{},{},{},",
                            data.len(),
                            a.map_or(0, |p| p.lit),
                            a.map_or(0, |p| p.dark)
                        );
                        println!(
                            "{},{},{},{},{},{},{},{},{}",
                            num(a.map(|p| p.forward)),
                            num(a.map(|p| p.backward)),
                            num(a.map(|p| p.drift)),
                            num(a.map(|p| p.spread)),
                            a.is_some_and(|p| p.accepted()),
                            num(b.map(|p| p.captured)),
                            num(b.map(|p| p.fit.drift)),
                            num(b.map(|p| p.fit.spread)),
                            b.is_some_and(|p| p.fit.accepted())
                        );
                    }
                }
            }
        }
    }
}

/// One full undated input. The calibrated meter sees nine tenths of
/// the locally dissipated heat in this particular preparation.
pub fn positions() {
    println!("x,y,z,w,angle,slide,heat,work");
    for p in sample(0., 2048, 4096, true).unwrap() {
        let [x, y, z, w, a, s, h, v] = p.values();
        println!("{x},{y},{z},{w},{a},{s},{},{v}", 0.9 * h)
    }
}
