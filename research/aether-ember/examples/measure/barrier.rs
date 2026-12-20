use super::tune::law;
use aether_ember::{junction::Pair, transport::UNIT, Emitter, Source};

fn field(cut: bool) -> Vec<f64> {
    let mut p = Pair::new(law(1.056, 64.), [UNIT; 2]).unwrap();
    (1..=12288)
        .map(|k| {
            let b = p
                .expose(k * UNIT, |c| {
                    if cut && (4096 * UNIT..6144 * UNIT).contains(&c.end) {
                        [0., 1.]
                    } else {
                        [1.; 2]
                    }
                })
                .unwrap();
            b.dark
        })
        .collect()
}

fn test(material: Source, x: &[f64]) -> [f64; 4] {
    let mut m = Emitter::new(material).unwrap();
    let mut start = m.stored();
    for &v in x {
        let y = m.step(v).unwrap();
        start += v * v - y.free * y.free - y.exchange * y.exchange - y.cooled;
    }
    let before = m.fuel();
    let mut free = 0.;
    for _ in 0..4096 {
        let y = m.step(0.).unwrap();
        start -= y.free * y.free + y.exchange * y.exchange + y.cooled;
        free += y.free * y.free;
    }
    let error = (start - m.stored()).abs();
    assert!(error < 1e-9);
    [free, before - m.fuel(), material.fuel - m.fuel(), error]
}

pub fn run() {
    let intact = field(false);
    let cut = field(true);
    println!("link_scale,gain,barrier,intact_free,intact_work,intact_total,cut_free,cut_work,cut_total,passes,error");
    for scale in [0.88, 0.94, 1., 1.056, 1.12] {
        for gain in [0.10, 0.14, 0.18] {
            for barrier in [0., 0.00001, 0.00003, 0.0001, 0.0003, 0.001, 0.003, 0.01] {
                let mut s = Source {
                    fuel: 16.,
                    gain,
                    barrier,
                    kick: 0.,
                    ..Source::default()
                };
                s.material.link *= scale;
                let [a, b, c, e] = test(s, &intact);
                let [x, y, z, f] = test(s, &cut);
                let qualifies = a < 1e-5 && x > 0.1 && y >= 0.5 && c < 0.1;
                println!("{scale},{gain},{barrier},{a:.12e},{b:.12e},{c:.12e},{x:.12e},{y:.12e},{z:.12e},{qualifies},{:.5e}",e.max(f));
            }
        }
    }
}
