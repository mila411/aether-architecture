//! A first attempt at exploiting a difference instead of replaying a delay.
use super::{local::Pair, Sample, Stage};
use aether_undertone::Material;
use std::f64::consts::FRAC_1_SQRT_2 as B;

pub fn first() {
    println!("lamp,return,sign,initial,incident,escaped,cooled,remaining,flight,error,left,right,contrast");
    for lamp in [
        1. / 256.,
        1. / 128.,
        1. / 64.,
        1. / 32.,
        1. / 16.,
        1. / 8.,
        1. / 4.,
        1. / 2.,
    ] {
        for r in [0_f64, 0.5, -0.5, 0.8, -0.8, 0.95, -0.95, 0.995, -0.995] {
            let leak = (1. - r * r).sqrt();
            for sign in [1., -1., 0.] {
                let mut m = Stage::new(Pair::new(Material::default()), 1, [1., sign, 0.]).sample;
                let initial = m.stock().total();
                let (mut escaped, mut cooled, mut y) = (0., 0., 0.);
                let (mut left, mut right) = (0., 0.);
                for k in 0..8192 {
                    let o = m.step(lamp, y);
                    y = r * o.y;
                    let a = (B * (o.x + leak * o.y)).powi(2);
                    let b = (B * (o.x - leak * o.y)).powi(2);
                    cooled += o.cooled;
                    escaped += a + b;
                    if k >= 8192 - 512 {
                        left += a;
                        right += b;
                    }
                }
                let remaining = m.stock().total();
                let incident = 8192. * lamp * lamp;
                let flight = y * y;
                let error = (initial + incident - escaped - cooled - remaining - flight).abs();
                let contrast = (left - right) / (left + right);
                println!("{lamp},{r},{sign},{initial:.14e},{incident:.14e},{escaped:.14e},{cooled:.14e},{remaining:.14e},{flight:.14e},{error:.5e},{left:.14e},{right:.14e},{contrast:.14e}");
            }
        }
    }
}

pub fn longer() {
    println!("case,return,sign,end,lamp,left,right,contrast,stock,error");
    for (name, r) in [
        ("base", 0.8_f64),
        ("disconnected", 0.),
        ("off", 0.8),
        ("reverse", 0.8),
        ("cold_law", 0.8),
        ("child", 0.8),
        ("lower", 0.5),
        ("higher", 0.95),
        ("almost", 0.995),
    ] {
        let mut law = Material::default();
        if name == "reverse" {
            law.order = aether_undertone::Order::RightFirst;
        }
        if name == "cold_law" {
            law.softening = 0.;
        }
        let leak = (1. - r * r).sqrt();
        for sign in [1., -1., 0.] {
            let mut state = Stage::new(Pair::new(law), 1, [1., sign, 0.]);
            if name == "child" {
                state = state.handoff(Pair::new(law));
            }
            let mut m = state.sample;
            let mut y = 0.;
            for end in (512..=65536).step_by(512) {
                let start = m.stock().total() + y * y;
                let (mut left, mut right, mut bath) = (0., 0., 0.);
                let lamp = if name == "off" && end > 8192 {
                    0.
                } else {
                    1. / 16.
                };
                for _ in 0..512 {
                    let o = m.step(lamp, y);
                    y = r * o.y;
                    left += (B * (o.x + leak * o.y)).powi(2);
                    right += (B * (o.x - leak * o.y)).powi(2);
                    bath += o.cooled;
                }
                let stock = m.stock().total() + y * y;
                let error = (start + 512. * lamp * lamp - left - right - bath - stock).abs();
                let contrast = if left + right > 0. {
                    format!("{:.14e}", (left - right) / (left + right))
                } else {
                    String::new()
                };
                println!("{name},{r},{sign},{end},{lamp},{left:.14e},{right:.14e},{contrast},{stock:.14e},{error:.5e}");
            }
        }
    }
}
