//! Laboratory for intrinsic loss. A free unit square with lumped masses
//! has eigenvalues 0, 3, 6 and 9 for its transverse stiffness/mass pair.
//! cargo run -p aether-optics --example attenuation
use aether_optics::{Dissipation, ElasticSheet, Material};
use std::io::{self, Write};

const EPS: f64 = 1e-5;
const MODES: [(f64, [f64; 4]); 3] = [
    (3., [0., 1., -1., 0.]),
    (6., [1., 0., 0., -1.]),
    (9., [1., -0.5, -0.5, 1.]),
];

// Unit displacement, zero initial velocity. The linearized mode obeys
// u'' + (γ + η λ)u' + λu = 0 at density and shear modulus one.
fn reference(lambda: f64, rate: f64, t: f64) -> [f64; 2] {
    let h = rate / 2.;
    let d = lambda - h * h;
    let (c, s) = if d.abs() < 1e-12 {
        let e = (-h * t).exp();
        (e, t * e)
    } else if d > 0. {
        let w = d.sqrt();
        let e = (-h * t).exp();
        (e * (w * t).cos(), e * (w * t).sin() / w)
    } else {
        let w = (-d).sqrt();
        let slow = ((w - h) * t).exp();
        let fast = ((-h - w) * t).exp();
        ((slow + fast) / 2., (slow - fast) / (2. * w))
    };
    [c + h * s, -lambda * s]
}

fn measure(
    out: &mut impl Write,
    lambda: f64,
    mode: [f64; 4],
    gamma: f64,
    eta: f64,
    steps: usize,
) -> io::Result<f64> {
    let dt = 6. / steps as f64;
    let mut s = ElasticSheet::<1>::uniform(2, 2, Material::REFERENCE, dt)
        .and_then(|s| {
            s.with_dissipation(Dissipation {
                absorption_rate: gamma,
                optical_viscosity: eta,
                ..Default::default()
            })
        })
        .map_err(io::Error::other)?;
    s.pluck_profile(|[x, y]| [EPS * mode[x as usize + 2 * y as usize]])
        .map_err(io::Error::other)?;
    let i = if mode[0] == 0. { 1 } else { 0 };
    let rate = gamma + eta * lambda;
    let e0 = s.balance().energy();
    let mut worst = 0_f64;
    for tick in 0..=steps {
        if tick != 0 {
            s.advance().map_err(io::Error::other)?;
        }
        let t = tick as f64 * dt;
        let p = s.at(s.node_position(i, 0).unwrap()).unwrap();
        let [u, v] = [p.light[0] / EPS, p.light_rate[0] / EPS];
        let exact = reference(lambda, rate, t);
        worst = worst
            .max((u - exact[0]).abs())
            .max((v - exact[1]).abs() / lambda.sqrt());
        if tick * 12 % steps == 0 {
            let b = s.balance();
            writeln!(
                out,
                "{lambda},{gamma},{eta},{t:.4},{u:.9},{:.9},{v:.9},{:.9},{:.9},{:.9},{:.9}",
                exact[0],
                exact[1],
                b.optical / e0,
                b.thermal / e0,
                b.energy() / e0 - 1.
            )?;
        }
    }
    Ok(worst)
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out,"lambda,absorption,viscosity,time,displacement,exact_u,velocity,exact_v,optical_fraction,heat_fraction,energy_error")?;
    for (gamma, eta) in [(0., 0.), (0.2, 0.), (0., 0.1), (0.2, 0.1)] {
        for (lambda, mode) in MODES {
            measure(&mut out, lambda, mode, gamma, eta, 1200)?;
        }
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_decay_converges_in_oscillatory_critical_and_overdamped_regimes() {
        for (lambda, mode) in MODES {
            for (gamma, eta) in [(0.2, 0.1), (2. * lambda.sqrt(), 0.), (7., 0.)] {
                let [a, b, c] = [300, 600, 1200]
                    .map(|n| measure(&mut io::sink(), lambda, mode, gamma, eta, n).unwrap());
                println!("λ={lambda} γ={gamma} η={eta} max error {a:e} {b:e} {c:e}");
                assert!((3.7..4.3).contains(&(a / b)) && (3.7..4.3).contains(&(b / c)));
                assert!(c < 1e-4);
            }
        }
    }
}
