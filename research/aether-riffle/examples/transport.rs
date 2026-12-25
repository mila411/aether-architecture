use std::f64::consts::PI;

use aether_riffle::continuous::{turns, Streams};
use aether_undertow::{Launch, Sheet};

/// Direction-independent local redistribution of the *distribution* of
/// f at the dark cut. Multiplying all amplitudes by r would lose energy.
pub fn bridge() {
    println!("launch,x,cut,flight,keep,incoming_flux,cold_energy,ordered_light,light,optical,internal,energy,flux");
    for name in Launch::ALL {
        let p = name.profile();
        let sheet = Sheet::capture(&p);
        assert_eq!(p.mean(), 0.);
        let x = match name {
            Launch::A | Launch::B => 7.,
            Launch::P | Launch::Q => 2.,
            _ => 3.,
        };
        let h = p.half();
        let q = p.energy() / p.length();
        let initial = sheet.fly(x, 0.);
        assert!(initial.light.abs() < 2e-14 && (initial.energy - q).abs() < 2e-14);
        for flight in [0., 0.5, 1., 2., 4., 8.] {
            let a = sheet.fly(x, flight);
            assert!((a.light - p.light(x, h + flight)).abs() < 2e-14);
            for r in [0., 0.01, 0.1, 0.5, 1.] {
                let u = r * a.light + (1. - r) * p.mean();
                let energy = r * a.energy + (1. - r) * q;
                let k = u * u / 2.;
                println!("{name:?},{x},{h},{flight},{r},{:.15},{q:.15},{:.15},{u:.15},{k:.15},{:.15},{energy:.15},{:.15}",
                    initial.flux,a.light,energy-k,r*a.flux);
            }
        }
    }
}

/// Independent direct-angle approximation. An angular ray carries the
/// coefficients of cos x and sin x. Rotate only after redistributing.
/// Return the mean, without removing the small quadrature residual.
fn grid(aged: bool, r: f64, h: f64, steps: usize, bins: usize) -> f64 {
    let start = if aged { PI } else { 0. };
    let mut nodes: Vec<_> = (0..bins)
        .map(|i| {
            let c = (2 * i + 1) as f64 / bins as f64 - 1.;
            (
                (c * start).cos(),
                (c * start).sin(),
                (c * h).cos(),
                (c * h).sin(),
            )
        })
        .collect();
    let mean = |v: &[(f64, f64, f64, f64)]| {
        (
            v.iter().map(|a| a.0).sum::<f64>() / bins as f64,
            v.iter().map(|a| a.1).sum::<f64>() / bins as f64,
        )
    };
    for _ in 0..steps {
        let (c, s) = mean(&nodes);
        for (x, y, u, v) in &mut nodes {
            let a = r * *x + (1. - r) * c;
            let b = r * *y + (1. - r) * s;
            *x = a * *u - b * *v;
            *y = a * *v + b * *u;
        }
    }
    mean(&nodes).0
}

pub fn encounters() {
    println!("start,keep,steps,spacing,amplitude,share,bins,measured,error");
    for r in [0., 0.1, 0.5, 0.99, 1.] {
        for n in [1, 2, 4, 8, 16, 32, 64, 128] {
            for aged in [false, true] {
                let h = PI / n as f64;
                let exact = turns(aged, r, h, n).unwrap()[n];
                for k in [8, 32, 128, 512] {
                    let sample = grid(aged, r, h, n, k);
                    let error = (exact - sample).abs();
                    let label = if aged { "dark" } else { "cold" };
                    println!("{label},{r},{n},{h:.15},{exact:.15e},{:.15e},{k},{sample:.15e},{error:.12e}",exact*exact);
                }
            }
        }
    }
}

pub fn continuous() {
    println!("rate,preparation,age,light,flux,energy_mode,energy_flux,share,internal_share");
    for rate in [
        0., 0.25, 0.5, 1., 1.5, 1.9, 1.99, 2., 2.01, 3., 4., 8., 16., 64.,
    ] {
        let law = Streams::new(rate).unwrap();
        for prep in ["cold", "half", "erased"] {
            for i in 0..=32 {
                let t = PI * i as f64 / 16.;
                let s = match prep {
                    "cold" => law.cold(t),
                    "half" => law.dark(t, 0.5),
                    _ => law.dark(t, 0.),
                }
                .unwrap();
                let k = s.light * s.light;
                println!(
                    "{rate},{prep},{t:.12},{:.12e},{:.12e},{:.12e},{:.12e},{k:.12e},{:.12e}",
                    s.light,
                    s.flux,
                    s.ripple,
                    s.transport,
                    1. - k
                );
            }
        }
    }
}

pub fn trough() {
    println!("rate,first_zero,current,first_reverse,negative_light,reverse_share,light_at_pi");
    for rate in [
        0., 0.25, 0.5, 1., 1.5, 1.9, 1.99, 1.999, 2., 2.01, 3., 4., 8., 16., 64.,
    ] {
        let law = Streams::new(rate).unwrap();
        let at = law.cold(PI).unwrap().light;
        if let Some((t, u)) = law.crossing() {
            let a = law.cold(t).unwrap();
            let b = law.cold(u).unwrap();
            println!(
                "{rate},{t:.12},{:.12e},{u:.12},{:.12e},{:.12e},{at:.12e}",
                a.flux,
                b.light,
                b.light * b.light
            );
        } else {
            println!("{rate},none,none,none,none,none,{at:.12e}");
        }
    }
}
