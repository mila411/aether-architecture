//! An unexpected failed assertion with a single direct donor.
//! Keep the exact timing and sweep neighbouring release times.
use aether_ember::{
    device::{sleeper, Witness},
    Emitter, Source,
};

pub fn run() {
    println!("case,scale,transmission,duration,input,gain_before,load_before,late_work,late_glow,late_load,retained,error");
    for case in ["active", "passive", "unimpeded"] {
        for scale in [0.96, 1., 1.03, 1.056, 1.08, 1.12] {
            for t in [0.5, std::f64::consts::FRAC_1_SQRT_2, 1.] {
                if case != "active" && (t != 1. || scale != 1.) {
                    continue;
                }
                for n in 4096..4128 {
                    let mut s = sleeper();
                    if case == "passive" {
                        s.fuel = 0.;
                    }
                    if case == "unimpeded" {
                        s.barrier = 0.;
                    }
                    let mut source = Source::default();
                    source.material.link *= scale;
                    let mut d = Emitter::new(source).unwrap();
                    let mut w = Witness::new(s).unwrap();
                    let mut balance = d.stored() + w.stored();
                    let mut power = 0.;
                    let mut load = 0.;
                    for _ in 0..n {
                        let y = d.step(0.).unwrap();
                        let x = y.free * t;
                        let g = w.step(x).unwrap();
                        balance -= y.exchange.powi(2)
                            + (1. - t * t) * y.free.powi(2)
                            + y.cooled
                            + g.exported;
                        power += x * x;
                        load = g.load;
                    }
                    let stage = w.fuel();
                    let mut glow = 0.;
                    let mut late = 0.;
                    for k in 0..4096 {
                        let g = w.step(0.).unwrap();
                        balance -= g.exported;
                        if k >= 2048 {
                            glow += g.field.powi(2);
                        }
                        late = g.load;
                    }
                    let error = (balance - w.stored() - d.stored()).abs();
                    assert!(error < 1e-9);
                    println!("{case},{scale},{t},{n},{power:.12e},{:.12e},{load:.12e},{:.12e},{glow:.12e},{late:.12e},{},{error:.5e}",
                        s.fuel-stage,stage-w.fuel(),glow>0.05);
                }
            }
        }
    }
}
