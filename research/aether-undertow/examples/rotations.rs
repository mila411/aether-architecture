//! Mechanical cost, change of mesh and a return of motion to the carriers.
use aether_undertow::rotor::{Material, Medium, ETA};

fn materials() -> [(&'static str, Material); 5] {
    let d = Material::default();
    [
        ("free", Material { gain: 0., ..d }),
        ("motor", d),
        ("slow", Material { frequency: 1., ..d }),
        ("hold", Material { frequency: 0., ..d }),
        (
            "early",
            Material {
                anisotropy: -0.25,
                ..d
            },
        ),
    ]
}

pub fn rotors() {
    println!("law,sign,age,optical,internal,rotors,drift,maximum,mean,radius_zero,radius_one,peak");
    let rate = 64;
    for (label, material) in materials() {
        for sign in [1, -1] {
            let mut m = Medium::new(sign, 16, rate, material).unwrap();
            for j in 0..=2 * rate {
                if j > 0 {
                    m.advance().unwrap()
                }
                if j % 2 != 0 {
                    continue;
                }
                let b = m.budget();
                let mu = m.light().iter().sum::<f64>() / m.width() as f64;
                print!("{label},{sign},{}", j as f64 / rate as f64);
                for v in [
                    b.optical,
                    b.internal,
                    b.mechanical,
                    b.total() - 0.5 - ETA * ETA,
                    b.max_light,
                    mu,
                    m.rotors()[0].radius(),
                    m.rotors()[m.width() / 2].radius(),
                    b.peak_radius,
                ] {
                    print!(",{v:.12e}")
                }
                println!()
            }
        }
    }
}

pub fn convergence() {
    println!("directions,rate,sites,sign,dark_peak,dark_rotors,onset_sample,peak_energy,retained,returned,second_optical,second_light,max_drift,reversal");
    for (d, r) in [
        (4, 32),
        (5, 32),
        (8, 32),
        (12, 32),
        (16, 32),
        (24, 32),
        (32, 32),
        (16, 16),
        (16, 64),
        (16, 128),
        (8, 16),
        (32, 64),
        (32, 96),
    ] {
        for sign in [1, -1] {
            let mut m = Medium::new(sign, d, r, Material::default()).unwrap();
            let initial = m.clone();
            let mut dark = None;
            let (mut peak, mut drift) = (0_f64, 0_f64);
            let mut onset = None;
            for i in 1..=2 * r {
                m.advance().unwrap();
                let b = m.budget();
                if i == r {
                    dark = Some(b)
                }
                if b.peak_radius >= 0.001 {
                    onset.get_or_insert(i);
                }
                peak = peak.max(b.mechanical);
                drift = drift.max((b.total() - 0.5 - ETA * ETA).abs());
            }
            let first = dark.unwrap();
            let last = m.budget();
            m.reverse();
            for _ in 0..2 * r {
                m.advance().unwrap()
            }
            m.reverse();
            print!(
                "{d},{r},{},{sign},{:.10e},{:.10e},{}",
                m.width(),
                first.max_light,
                first.mechanical,
                onset
                    .map(|i| (i as f64 / r as f64).to_string())
                    .as_deref()
                    .unwrap_or("none")
            );
            for y in [
                peak,
                last.mechanical,
                peak - last.mechanical,
                last.optical,
                last.max_light,
                drift,
                m.separation(&initial).unwrap(),
            ] {
                print!(",{y:.12e}")
            }
            println!()
        }
    }
}

pub fn locations() {
    println!("sign,age,x,light,p,q,radius");
    let rate = 64;
    for sign in [1, -1] {
        let mut m = Medium::new(sign, 16, rate, Material::default()).unwrap();
        for j in 0..=rate * 2 {
            if j > 0 {
                m.advance().unwrap()
            }
            if ![0, 64, 76, 80, 92, 104, 128].contains(&j) {
                continue;
            }
            for k in 0..=64 {
                let i = (k % 64) * m.width() / 64;
                let r = m.rotors()[i];
                println!(
                    "{sign},{},{},{:.10e},{:.10e},{:.10e},{:.10e}",
                    j as f64 / rate as f64,
                    k as f64 / 32.,
                    m.light()[i],
                    r.p,
                    r.q,
                    r.radius()
                )
            }
        }
    }
}

fn gap(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0., f64::max)
}

pub fn aliases() {
    println!("directions,rate,sites,age,light_gap,density_gap,radius_gap,free_peak,free_difference,positive_peak,negative_peak");
    for (n, rate) in [
        (4, 32),
        (5, 32),
        (6, 32),
        (7, 32),
        (8, 32),
        (12, 32),
        (16, 32),
        (16, 64),
        (24, 32),
        (32, 64),
    ] {
        let mut a = Medium::new(1, n, rate, Material::default()).unwrap();
        let mut b = Medium::new(-1, n, rate, Material::default()).unwrap();
        let mut f = Medium::new(
            1,
            n,
            rate,
            Material {
                gain: 0.,
                ..Material::default()
            },
        )
        .unwrap();
        for j in 1..=2 * rate {
            a.advance().unwrap();
            b.advance().unwrap();
            f.advance().unwrap();
            if ![rate, rate * 5 / 4, rate * 2].contains(&j) {
                continue;
            }
            let h = (0..a.width())
                .map(|i| (a.density(i) - b.density(i)).abs())
                .fold(0., f64::max);
            let r = a
                .rotors()
                .iter()
                .zip(b.rotors())
                .map(|(x, y)| (x.radius() - y.radius()).abs())
                .fold(0., f64::max);
            print!("{n},{rate},{},{}", a.width(), j as f64 / rate as f64);
            for v in [
                gap(a.light(), b.light()),
                h,
                r,
                f.budget().max_light,
                gap(f.light(), a.light()),
                a.budget().max_light,
                b.budget().max_light,
            ] {
                print!(",{v:.12e}")
            }
            println!()
        }
    }
}
