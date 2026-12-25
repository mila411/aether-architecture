use aether_undertow::{Bend, Launch};
use std::f64::consts::PI;
pub fn curves() {
    println!("launch,rate,turn,age,span,site,light,flux,energy_flux,optical,hidden");
    for l in Launch::ALL {
        let p = l.profile();
        let x = match l {
            Launch::A | Launch::B => 7.,
            Launch::P | Launch::Q => 1.,
            _ => 0.,
        };
        let b = Bend {
            rate: 2. / p.half(),
        };
        for i in 0..=64 {
            let turn = i as f64 / 64.;
            let t = 2. * PI * turn / b.rate;
            let r = b.read(&p, x, t);
            let k = p.optical(b.span(t));
            println!(
                "{l:?},{},{turn},{t:.12},{:.12},{x},{:.12e},{:.12e},{:.12e},{k:.12e},{:.12e}",
                b.rate,
                b.span(t),
                r.light,
                r.flux,
                r.energy_flux,
                p.energy() - k
            )
        }
    }
}

pub fn spread() {
    println!("width,turn,age,amplitude,power,quadrature_gap");
    let b = Bend { rate: 0.5 };
    for width in [0., 0.001, 0.01, 0.05, 0.125, 0.25, 0.5] {
        for j in 0..=128 {
            let turn = j as f64 / 64.;
            let t = 4. * PI * turn;
            let v = b.broadened(4., t, width, 512);
            let d = (b.broadened(4., t, width, 256) - v).abs();
            println!("{width},{turn},{t:.10},{v:.12e},{:.12e},{d:.6e}", v * v)
        }
    }
}

pub fn sphere() {
    println!("rate,age,rows,rays,light_error,flux_error,energy_error,power_error,inside");
    let p = Launch::P.profile();
    for rate in [0., 0.5, -0.5] {
        let b = Bend { rate };
        for t in [0., 1., 2. * PI, 8., 4. * PI] {
            let a = b.read(&p, 1.375, t);
            for n in [20, 40, 80, 160, 320] {
                let r = b.sphere(&p, 1.375, t, n);
                let gaps = [
                    a.light - r.light,
                    a.flux - r.flux,
                    a.energy - r.energy,
                    a.energy_flux - r.energy_flux,
                ];
                print!("{rate},{t:.12},{n},{}", 2 * n * n);
                for e in gaps {
                    print!(",{e:.12e}")
                }
                println!(",{}", u8::from(gaps.iter().all(|e| e.abs() < 6e-4)));
            }
        }
    }
}
