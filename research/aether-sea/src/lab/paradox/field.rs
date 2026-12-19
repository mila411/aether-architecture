use super::{law, Check, Model, World};
use aether_sea::{prepare, Sea};

pub(super) fn torque() -> Check {
    println!(
        "n,angle_deg,v_over_c,pulse,charge,absolute_charge,peak_b,electric_torque,\
        magnetic_torque,total_torque,orbital_rate,force_norm,energy"
    );
    for n in [32, 64, 128] {
        for angle in [0_f64, 45., 90., -45.] {
            let (s, c) = angle.to_radians().sin_cos();
            let h = 40. / n as f64;
            let original = prepare::pair([n; 2], h, law(), [16. * c, 16. * s], [0.; 2], 0., true)?;
            // Two disjoint supports, opposite spins, no assigned point
            // charge or force centre. The same orientation carries both.
            let sea = Sea::new([n; 2], h, law(), |i, j| {
                let mut m = *original.at(i, j).unwrap();
                let x = i as f64 - (n / 2) as f64;
                let y = j as f64 - (n / 2) as f64;
                if c * x + s * y > 0. {
                    m.p = m.p.map(|v| -v);
                }
                m
            })?;
            for fraction in [0., 0.1, 0.2, -0.2, 0.4] {
                let mut w = World::new(sea.clone(), Model::default(), |_| ([0.; 2], [0.; 2]))?;
                let v = fraction * w.speed();
                let dt = 0.02;
                let r = w.field_pulse([v, 0.], 0.3, dt)?;
                println!(
                    "{n},{angle},{fraction},{dt},{:.10e},{:.10e},{:.10e},{:.10e},\
                    {:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
                    r.charge,
                    r.absolute_charge,
                    r.peak_b,
                    r.electric_torque,
                    r.magnetic_torque,
                    r.electric_torque + r.magnetic_torque,
                    r.orbital_rate,
                    r.force[0].hypot(r.force[1]),
                    r.energy
                );
            }
        }
    }
    Ok(())
}
