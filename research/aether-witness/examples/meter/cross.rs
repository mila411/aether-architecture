//! Forensics at a quiet port. Across two copies exchange the absorbed
//! suffixes, never injecting light into a running road. The branch and
//! its storage are external. The ordinary wire has no such operation.
use super::{loss::Windows, *};
use aether_witness::Flyback;
use std::fmt::Write;

pub const CROSS: &str =
    "case,n,body,light,k,axial,heat,first_e,total_e,first_R,end_R,peak_R,restarted,error\n";
pub fn run(t: &Tape, rows: &mut String) {
    let k = Windows::of(t).next;
    if k == 0 {
        return;
    }
    for i in 1..=2 {
        let mut body = LampEnd::new(t.start, Flyback::new(1., false).unwrap());
        let mut plane = Reading::default();
        let mut audit = Audit::default();
        for (j, p) in t.planes[1..k].iter().enumerate() {
            audit.absorb(&mut body, p[i], t.n, j + 1, &mut plane);
            audit.move_for(&mut body, t.step());
            audit.check(t, &body);
        }
        assert!(body.load.at_rest());
        assert_eq!((body.wheels.reference, body.wheels.moving), (0., 0.));
        for lamp in [1, 2] {
            let mut m = body;
            let mut a = audit;
            let mut first = 0.;
            let mut max = 0_f64;
            let mut energy = Sum::default();
            let mut later = 0;
            for (j, p) in t.planes.iter().enumerate().skip(k) {
                energy.add(p[lamp]);
                a.absorb(&mut m, p[lamp], t.n, j, &mut plane);
                a.move_for(&mut m, t.step());
                a.check(t, &m);
                if j == k {
                    first = m.wheels.reference
                }
                max = max.max(m.wheels.reference);
                if !m.load.at_rest() && later == 0 {
                    later = j
                }
            }
            // For this suffix R never reaches Harp's switch. All motion
            // fits the closed form for light received by a quiet lamp.
            assert!(max < 0.32 && m.wheels.moving == 0. && later == 0);
            let p = body.wheels.axial;
            let e = energy.get();
            assert!(
                (e - e * (p + e / (2. * C)) / (C * aether_harp::SOURCE_MASS)
                    - m.wheels.reference.powi(2))
                .abs()
                    < 1e-13
            );
            writeln!(rows,"{},{},{},{k},{p:.16e},{:.16e},{:.16e},{e:.16e},{first:.16e},{:.16e},{max:.16e},{later},{:.16e}",
                t.key(),HISTORIES[i].name(),HISTORIES[lamp].name(),audit.heat.get(),t.planes[k][lamp],m.wheels.reference,a.error).unwrap()
        }
    }
}
