use aether_undertow::exchange::{Material, Past};

pub fn measure() {
    println!("case,coupling,ratio,age,light,flux,variance,odd,local,local_rate,signed_local,curvature,total,standing,stream_gap,local_gap,density_gap,quad_error");
    let critical = Material::critical();
    for (name, m, p) in [
        ("free", Material::new(0.).unwrap(), Past::Cold),
        ("weak", Material::new(0.25).unwrap(), Past::Cold),
        ("touch", critical, Past::Cold),
        ("strong", Material::new(0.5).unwrap(), Past::Cold),
        ("prepared", critical, Past::Prepared),
    ] {
        for j in 0..=128 {
            let ratio = j as f64 / 32.;
            let t = m.trough() * ratio;
            let v = m.cut(p, t, 64);
            let check = m.cut(p, t, 32);
            let err = (v.light - check.light)
                .abs()
                .max((v.flux - check.flux).abs())
                .max((v.local - check.local).abs())
                .max((v.local_rate - check.local_rate).abs())
                .max((v.signed_local - check.signed_local).abs())
                .max((v.curvature - check.curvature).abs())
                .max((v.odd - check.odd).abs())
                .max((v.variance - check.variance).abs());
            if p == Past::Cold {
                assert!((v.light - m.cold_light(t)).abs() < 2e-14);
            }
            assert!(err < 2e-10 && (v.total - 1.).abs() < 5e-15);
            println!("{name},{:.15},{ratio},{t:.15},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{err:.6e}",
                m.coupling(),v.light,v.flux,v.variance,v.odd,v.local,v.local_rate,v.signed_local,v.curvature,v.total,v.standing,v.stream_gap,v.local_gap,v.density_gap);
        }
    }
}
