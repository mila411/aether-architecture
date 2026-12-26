#![forbid(unsafe_code)]
use aether_whorl::{
    contact::Mount,
    light::Beam,
    trial::{Frame, Trial},
};

fn history(t: Trial, n: usize) -> Vec<Frame> {
    let mut rows = Vec::new();
    t.observe(n, |x| rows.push(x)).unwrap();
    rows
}

#[test]
fn the_copy_is_a_prepared_wave_and_fools_both_signed_radial_ports() {
    let positive = Trial::FORWARD;
    let negative = Trial {
        beam: Beam::Copy,
        ..Trial::REVERSE
    };
    let mut errors = Vec::new();
    for n in [128, 256, 512, 1024] {
        let mut peak = [0f64; 6];
        for (p, q) in history(positive, n).into_iter().zip(history(negative, n)) {
            let x = p.rotor.contact(p.incident);
            let y = q.rotor.contact(q.incident);
            let i = usize::from(p.part == 1);
            peak[i] = peak[i].max((x.radial - y.radial).norm2().sqrt());
            if p.part == 1 {
                peak[2] = peak[2].max((p.incident - q.incident).norm2().sqrt());
                peak[3] = peak[3].max((x.exit - y.exit).norm2().sqrt());
                peak[4] = peak[4].max(
                    (p.rotor.ledger().work - q.rotor.ledger().work)
                        .norm2()
                        .sqrt(),
                );
                if let Some(spin) = x.infer_spin(p.rotor.motion().q, 1e-5).unwrap() {
                    peak[5] = peak[5].max((spin - p.rotor.motion().spin).abs());
                }
            }
            assert!((p.incident.norm2() - q.incident.norm2()).abs() < 1e-14);
        }
        assert!(peak[0] > 0.1 && peak[2] > 1.9 && peak[3] > 1.);
        assert!(peak[4] < 1.5 * peak[1] && peak[5] < 1e-10);
        if n == 1024 {
            assert!(peak[4] < 1e-10 && peak[1] < 1e-10)
        }
        errors.push(peak[1]);
    }
    assert!(errors[2] < 1e-9 && errors[2] * 10. < errors[1] && errors[1] * 10. < errors[0]);
    // Neither source is rebuilt when the actual receiver changes.
    let mount = Mount::new(0.08, 0.).unwrap();
    let x = Trial { mount, ..positive }.run(512).unwrap();
    let y = Trial { mount, ..negative }.run(512).unwrap();
    assert!((x.end.ledger().work - y.end.ledger().work).norm2() > 0.001);
}

#[test]
fn from_birth_all_four_separate_powers_can_agree() {
    let positive = Trial {
        beam: Beam::FollowPositive,
        ..Trial::FORWARD
    };
    let negative = Trial {
        beam: Beam::FollowNegative,
        ..Trial::REVERSE
    };
    let mut contrast = 0f64;
    for (p, q) in history(positive, 512)
        .into_iter()
        .zip(history(negative, 512))
    {
        let a = p.rotor.contact(p.incident);
        let b = q.rotor.contact(q.incident);
        assert_eq!(p.incident.norm2(), q.incident.norm2());
        assert_eq!(a.radial.squared(), b.radial.squared());
        assert_eq!(a.exit.squared(), b.exit.squared());
        assert_eq!(a.exit.mix().squared().0, b.exit.mix().squared().1);
        if p.part == 1 {
            let t = p.age - 8.;
            assert!(a.radial.1.abs() < 1e-8);
            assert!((p.rotor.motion().spin - 5. * (-t * t * t / 0.21).exp()).abs() < 1e-8);
            contrast = contrast.max((a.exit - b.exit).norm2());
        }
    }
    assert!(contrast > 1.);
}

#[test]
fn the_angular_ledger_includes_the_overlap() {
    let r = Trial::FORWARD.run(512).unwrap();
    let e = r.end;
    let a = e.ledger();
    assert!(
        (a.incoming_moment - a.outgoing_moment - e.mount().inertia() * e.motion().spin).abs() > 0.1
    );
    assert!(r.peak_angular_error < 1e-8 && r.peak_energy_error < 1e-8);
}
