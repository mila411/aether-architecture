//! Independent construction of the initial data used by the films.
use super::bench::Apparatus;
use std::f64::consts::TAU;
const T: f64 = 20. / 235.;

struct Draw(u64);
impl Draw {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        for (n, k) in [
            (30, 0xbf58_476d_1ce4_e5b9u64),
            (27, 0x94d0_49bb_1331_11ebu64),
        ] {
            z = (z ^ (z >> n)).wrapping_mul(k);
        }
        (((z ^ (z >> 31)) >> 12) as f64 + 0.5) / (1u64 << 52) as f64
    }
    fn pair(&mut self) -> [f64; 2] {
        let radius = (-2. * T * self.u().ln()).sqrt();
        let angle = TAU * self.u();
        [radius * angle.cos(), radius * angle.sin()]
    }
}

fn gas(seed: u64, old: bool) -> Vec<f64> {
    let mut gen = Draw(seed);
    let mut z = vec![0.0f64; 474];
    for pair in z[..470].chunks_exact_mut(2) {
        loop {
            let (a, b) = (2. * gen.u() - 1., 2. * gen.u() - 1.);
            let u = a * a + b * b;
            if u > 0. && u < 1. {
                let s = (-2. * u.ln() / u).sqrt();
                pair.copy_from_slice(&[a * s, b * s]);
                break;
            }
        }
    }
    let factor = if old {
        (40. / z.iter().map(|x| x * x).sum::<f64>()).sqrt()
    } else {
        T.sqrt()
    };
    for v in &mut z {
        *v *= factor;
    }
    for (j, p) in [(14, 1. / 3.), (164, 2. / 3.)] {
        z[2 * j] = z[2 * j].abs().copysign(p - gen.u());
    }
    z
}
fn add_like(z: &mut [f64]) {
    let u = (z[1] + z[17]) / 2.;
    let a = (20. + u * u).sqrt() - u;
    z[1] += a;
    z[17] += a;
}
fn warm(z: &mut [f64], seed: u64, b: f64, ready: bool) {
    let mut g = Draw(seed ^ 0x73e6_49b9_8542_1102);
    loop {
        let [mut x, v] = g.pair();
        if ready {
            if x * x + v * v >= b * b {
                continue;
            }
        } else {
            let side = (3. * g.u()).floor() - 1.;
            x += 2. * side * b;
            if (if x.abs() <= b { 0. } else { x.signum() }) != side {
                continue;
            }
        }
        z[470] = x;
        z[471] = v;
        return;
    }
}
pub fn scene(name: &str, load: &str) -> (Apparatus, Vec<f64>) {
    let (seed, phase, g, frequency, b) = match name {
        "edge" => (159, 1, 0.75, 0.75, 0.75),
        "other" => (402, 1, 0.75, 0.75, 0.75),
        "deep" => (159, 11, 0.375, 0.5, 0.5),
        "late" => (159, 5, 0.375, 0.5, 0.75),
        "born" => (159, 11, 0.5, 1., 0.5),
        "dust" => (1978, -1, 0.5, 1., 0.75),
        "past" => (1206, -1, 0.5, 1., 0.75),
        "ink" => (470, -1, 0.5, 1., 0.75),
        "cold" | "lit" => (0, -1, 0.5, 1., 0.75),
        _ => panic!("unknown scene"),
    };
    let mut z = gas(seed, phase >= 0);
    if phase >= 0 {
        let phi = TAU * phase as f64 / 16.;
        z[470] = (2. * T).sqrt() * phi.cos();
        z[471] = (2. * T).sqrt() * phi.sin();
    } else if matches!(name, "lit" | "cold") {
        z.fill(0.);
    } else {
        warm(&mut z, seed, b, name == "ink");
    }
    if matches!(name, "lit" | "ink") {
        add_like(&mut z);
    }
    (
        Apparatus {
            g: if load == "bare" { 0. } else { g },
            m: 1. / (frequency * frequency),
            b,
            plain: load == "plain",
            ratio: 0.,
            output_mass: 1.,
        },
        z,
    )
}
pub fn relay(seed: u64, src: &str, plain: bool) -> (Apparatus, Vec<f64>) {
    let mut z = gas(seed, false);
    warm(&mut z, seed, 1.125, true);
    z[472..].copy_from_slice(&Draw(seed ^ 0x0ac3_23a5_ae94_7c31).pair());
    if src == "like" {
        add_like(&mut z);
    }
    (
        Apparatus {
            g: 0.75,
            b: 1.125,
            m: 4.,
            ratio: 0.5,
            output_mass: 16.,
            plain,
        },
        z,
    )
}
