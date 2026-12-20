#![forbid(unsafe_code)]
use aether_refrain::{Eye, Intervention, Light, Material, Medium, Relay, Tandem};

fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 5e-13 * (1. + a.abs() + b.abs()),
        "{a:e} != {b:e}"
    );
}

fn fields() -> impl Iterator<Item = Light> {
    (0..256).map(|i| Light {
        x: ((i * 43 + 7) % 71) as f64 / 32. - 1.,
        y: ((i * 13 + 21) % 73) as f64 / 37. - 1.,
    })
}

fn material() -> Material {
    Material {
        loss: 0.08,
        response: 12.,
        exchange: 0.75,
        ..Material::default()
    }
}

fn prepared(law: Material, second: f64, wait: usize) -> Medium {
    let mut m = Medium::new(law).unwrap();
    for k in 0..8 + wait {
        let x = if k == 0 { 1. } else { 0. };
        let y = match k {
            6 => 0.6,
            7 => second,
            _ => 0.,
        };
        m.step(Light { x, y }).unwrap();
    }
    m
}

#[test]
fn contacts_pay_for_both_exits_all_motion_and_the_old_heat_leak() {
    for law in [
        Material::default(),
        Material {
            modes: 1,
            exchange: 0.,
            ..material()
        },
        Material {
            modes: 17,
            loss: 0.,
            detune: 1.,
            ..material()
        },
        Material {
            modes: 11,
            cooling: 1.,
            loss: 1.,
            ..material()
        },
        Material {
            band: 0.,
            cooling: 0.,
            ..material()
        },
        material(),
    ] {
        let mut m = Medium::new(law).unwrap();
        for u in fields() {
            let before = m.stock();
            let o = m.step(u).unwrap();
            let after = m.stock();
            close(
                before.total() + u.energy(),
                o.light.energy() + o.cooled + after.total(),
            );
            close(o.cooled, law.cooling * before.heat);
            assert!(after.motion >= 0. && after.heat >= 0.);
        }
    }
}

#[test]
fn the_guide_and_the_split_flash_have_finite_accounts() {
    let old = prepared(material(), -0.8, 320);
    let mut cascade = Tandem::new(old.clone(), prepared(material(), 0.8, 320));
    for u in fields() {
        let before = cascade.energy();
        let o = cascade.step(u).unwrap();
        close(
            before + u.energy(),
            cascade.energy() + o.first_x.powi(2) + o.second.energy() + o.cooled,
        );
    }
    for f in [0., 0.125, 1.] {
        let mut relay = Relay::new(old.clone(), 32., f).unwrap();
        close(relay.energy(), old.stock().total() + 32.);
        let mut child = Medium::new(material()).unwrap();
        for k in 0..329 {
            let before = relay.energy() + child.stock().total();
            let flight = relay.in_flight();
            let d = relay.step();
            assert_eq!(d.arrival, flight);
            close(d.arrival.x, if k == 1 { (32. * f).sqrt() } else { 0. });
            let out = child.step(d.arrival).unwrap();
            close(
                before,
                relay.energy()
                    + child.stock().total()
                    + d.escaped_x.powi(2)
                    + out.light.energy()
                    + d.cooled
                    + out.cooled,
            );
        }
    }
}

#[test]
fn a_heat_pattern_can_select_a_response_but_cannot_power_a_flash() {
    use Intervention::*;
    let mut m = prepared(material(), -0.8, 320);
    assert!(m.stock().motion < 1e-10 && m.stock().heat > 1.);
    let before = m.stock();
    m.intervene(Stop);
    assert_eq!(m.stock().motion, 0.);
    assert_eq!(m.stock().heat, before.heat);
    let mut unlit = m.clone();
    for _ in 0..256 {
        assert_eq!(unlit.step(Light::DARK).unwrap().light, Light::DARK);
    }
    assert!(unlit.stock().heat < m.stock().heat);
    let reply = |mut m: Medium| -> Vec<f64> {
        (0..64)
            .map(|k| {
                m.step(Light {
                    x: if k == 0 { 0.125 } else { 0. },
                    y: 0.,
                })
                .unwrap()
                .light
                .y
            })
            .collect()
    };
    let y = reply(m.clone());
    assert!(y[6] > 0.009 && y[7] < -0.009);
    for op in [Equilibrate, Balance, Drain] {
        let mut copy = m.clone();
        copy.intervene(op);
        if !matches!(op, Drain) {
            close(before.heat, copy.stock().heat);
        }
        let energy = reply(copy).iter().map(|x| x * x).sum::<f64>();
        assert!(energy < 1e-14, "{op:?} gave {energy:e}");
    }
    for op in [Shuffle, Dephase] {
        let mut copy = prepared(material(), 0.8, 2);
        let stock = copy.stock();
        copy.intervene(op);
        close(copy.stock().heat, stock.heat);
        close(copy.stock().motion, stock.motion);
        assert_ne!(copy.snapshot(), prepared(material(), 0.8, 2).snapshot());
    }
}

#[test]
fn alternating_input_sign_and_frequency_reversal_leave_intensity_unchanged() {
    let mut a = Medium::new(material()).unwrap();
    let mut b = a.clone();
    for (k, u) in fields().enumerate() {
        let sign = if k % 2 == 0 { 1. } else { -1. };
        let v = a.step(u).unwrap();
        let w = b
            .step(Light {
                x: sign * u.x,
                y: sign * u.y,
            })
            .unwrap();
        close(v.light.x * sign, w.light.x);
        close(v.light.y * sign, w.light.y);
        close(v.cooled, w.cooled);
        close(a.stock().total(), b.stock().total());
    }
}

#[test]
fn shutterless_restart_has_no_label_time_or_input_record() {
    let law = Material {
        detune: 0.47,
        ..material()
    };
    let mut a = prepared(law, 0.8, 11);
    let checkpoint = a.snapshot();
    assert_eq!(
        checkpoint.split_ascii_whitespace().count(),
        8 + 6 * law.modes
    );
    let mut b = Medium::restore(&checkpoint).unwrap();
    assert_eq!(checkpoint, b.snapshot());
    for input in fields() {
        let l = a.step(input).unwrap();
        let r = b.step(input).unwrap();
        assert_eq!(l.light, r.light);
        assert_eq!(l.cooled, r.cooled);
    }
    assert_eq!(a.snapshot(), b.snapshot());
}

#[test]
fn reject_invalid_settings_receipts_fields_and_restarts() {
    for law in [
        Material {
            modes: 0,
            ..material()
        },
        Material {
            modes: 4097,
            ..material()
        },
        Material {
            loss: -1.,
            ..material()
        },
        Material {
            cooling: 1.01,
            ..material()
        },
        Material {
            detune: f64::NAN,
            ..material()
        },
        Material {
            response: f64::INFINITY,
            ..material()
        },
    ] {
        assert!(Medium::new(law).is_err());
    }
    let mut m = Medium::new(Material {
        modes: 1,
        ..material()
    })
    .unwrap();
    let snap = m.snapshot();
    let header = snap.lines().next().unwrap();
    for bad in [
        "0 0 0",
        "0 0 0 0 0 -1",
        "0 0 NaN 0 0 0",
        "0 inf 0 0 0 0",
        "1e50 0 0 0 0 0",
        "0 0 0 0 0 0 tag",
    ] {
        assert!(Medium::restore(&format!("{header}\n{bad}")).is_err());
    }
    assert!(Medium::restore(&snap.replace("refrain-1", "refrain-2")).is_err());
    let eye = Eye::new(1.).unwrap();
    assert!(eye.sees(1.).unwrap() && !eye.sees(0.).unwrap());
    assert!(Eye::new(0.).is_err() && Relay::new(m.clone(), 2., 2.).is_err());
    for value in [-1., f64::NAN, f64::INFINITY] {
        assert!(eye.sees(value).is_err());
        assert!(Eye::new(value).is_err());
        assert!(Relay::new(m.clone(), value, 0.5).is_err());
    }
    for x in [f64::NAN, f64::INFINITY, 1001.] {
        assert!(m.step(Light { x, y: 0. }).is_err());
        assert_eq!(m.snapshot(), snap);
    }
}
