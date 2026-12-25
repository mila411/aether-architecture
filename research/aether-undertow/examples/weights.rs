use aether_undertow::{central_wave, compound_wave};
use std::f64::consts::PI;
pub fn powers() {
    println!("order,age,ratio,amplitude,energy_fraction,first_derivative_order");
    for m in [1, 2, 3, 4, 6, 8, 12, 16, 24, 32] {
        for j in 0..=48 {
            let r = j as f64 / 16.;
            let t = m as f64 * r;
            let h = compound_wave(t, 1, m);
            println!("{m},{t},{r},{h:.14e},{:.14e},{m}", h * h)
        }
    }
}

pub fn weight() {
    println!("age,uniform,central,tilt,uniform_energy,central_energy,tilt_energy");
    for i in 0..=128 {
        let t = i as f64 / 32.;
        let u = compound_wave(t, 1, 1);
        let z = PI * t;
        let b = central_wave(z);
        // Density (1+c/2)/2 retains a quadrature component.
        let v = if z == 0. {
            0.
        } else {
            (z.cos() - u) / (2. * z)
        };
        let a = u.hypot(v);
        println!(
            "{t},{u:.14},{b:.14},{a:.14},{:.14},{:.14},{:.14}",
            u * u,
            b * b,
            a * a
        );
    }
}
