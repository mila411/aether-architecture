#![forbid(unsafe_code)]
use aether_crease::{
    alias::{combine, History, Reader},
    echo::{Echo, CAPACITY},
    guide::{Ray, Slide},
    inertia,
    instruments::powers,
};
use std::f64::consts::PI;
use History::*;

fn close(x: f64, y: f64, tol: f64) {
    assert!((x - y).abs() < tol, "{x} vs {y}")
}

#[test]
fn moving_contact_work_and_dilation_are_the_same_exchange() {
    for g in [0.1, 0.2, 1., 2., 10.] {
        for k in [0., 0.1, 1.] {
            let law = Slide::new(g, k).unwrap();
            for i in [0., 0.01, 0.2, 1., 10., 50.] {
                for x in [0., 0.05 * g] {
                    let r = law.response(i, x).unwrap();
                    let v = r.speed;
                    let outgoing = r.reflect(i.sqrt()).powi(2);
                    close(r.k * (1. + r.growth), 1., 5e-13);
                    close(g * v + k * x, 2. * r.k * i, 1e-12);
                    close((1. - v) * i - (1. + v) * outgoing, r.work_rate(i), 2e-13);
                    close(g * v * v + k * x * v, r.work_rate(i), 1e-12);
                    close(r.witness_power(g) * (1. + v), g * v * v, 1e-14);
                }
            }
        }
    }
}
#[test]
fn folded_response_is_pointwise_and_has_an_identifiable_side_channel() {
    let s = Slide::new(2., 0.).unwrap();
    for i in 1..=5000 {
        let u = i as f64 / 500.;
        let a = s.response(u * u, 0.).unwrap();
        let b = s.response(1. / (u * u), 0.).unwrap();
        close(a.speed, b.k, 2e-14);
        close(a.reflect(u), b.reflect(1. / u), 2e-14);
        for f in [0.25, 0.5, 1.] {
            let instrument = Reader::new(f, 0.1).unwrap();
            let restored = instrument
                .infer(a.reflect(u).powi(2), a.witness_power(2. * f))
                .unwrap();
            close(u, restored, 3e-13)
        }
    }
    assert!(Reader::new(0., 0.).unwrap().infer(0.1, 0.).is_err());
    assert!(Reader::new(1., 0.).unwrap().infer(0., 0.1).is_err());
}
#[test]
fn launch_maps_are_independent_and_strictly_monotone() {
    for world in History::ALL {
        let mut prev = f64::NEG_INFINITY;
        for j in -2048..=2048 {
            let x = j as f64 / 256.;
            let l = world.launch(x).unwrap();
            assert!(l.s > prev && l.ds >= 1. && l.amp > 0.);
            close(world.at(l.s).unwrap(), l.amp, 5e-14);
            prev = l.s;
        }
    }
}
#[test]
fn two_real_emitters_have_the_same_budget_as_the_single_emitter() {
    let mut totals = [0.; 4];
    let mut last = [0.; 2];
    let mut maxima = [0; 2];
    // Composite Simpson, including the seams of the two sources.
    for j in 0..=65536 {
        let x = (j as f64 - 32768.) / 512.;
        let l = Two.launch(x).unwrap();
        let p = combine(x).unwrap();
        let [a, b] = p.emitters;
        close(p.launch, l.amp, 1e-14);
        close(a * a + b * b, p.launch * p.launch + p.side * p.side, 1e-14);
        for i in 0..2 {
            if p.emitters[i] > last[i] {
                maxima[i] = j
            }
        }
        last = p.emitters;
        let w = if j == 0 || j == 65536 {
            1.
        } else if j % 2 == 0 {
            2.
        } else {
            4.
        };
        for (sum, x) in totals.iter_mut().zip([a, b, p.launch, p.side]) {
            *sum += x * x * w * l.ds / 1536.;
        }
    }
    assert_eq!(maxima, [32768 - 512, 32768 + 512]);
    close(totals[0] + totals[1], One.energy(), 3e-5);
    close(totals[2], PI, 2e-5);
    close(totals[3], PI, 2e-5)
}
#[test]
fn equal_receipts_do_not_require_equal_ages_or_equal_heat() {
    let reader = Reader::new(0.5, 0.1).unwrap();
    for world in [One, OneTwo] {
        let a = reader.observe(world, 12, 256, 8).unwrap();
        let b = reader.observe(world.partner(), 12, 256, 8).unwrap();
        for (p, q) in a.iter().zip(&b) {
            close(p.field, q.field, 2e-15);
            close(p.arrival, q.arrival, 3e-10);
            close(p.energy.error(), 0., 3e-12);
            close(p.drive.total(), p.energy.witness + p.energy.returned, 3e-12);
            assert!(p.field < 0.);
            close(p.ray.k * q.launch.ds, q.ray.k * p.launch.ds, 1e-14);
        }
        let (p, q) = (a.last().unwrap(), b.last().unwrap());
        let delta = if world == One { PI } else { 0. };
        close(p.energy.input - q.energy.input, delta, 3e-10);
        close(p.energy.heat - q.energy.heat, delta / 2., 3e-10);
        close(p.energy.extension - q.energy.extension, delta / 2., 3e-10);
        close(p.energy.returned, q.energy.returned, 1e-12);
    }
}
#[test]
fn a_drag_port_reads_order_but_the_unobserved_store_cannot() {
    for leak in [0., 0.05, 0.1, 0.4] {
        let read = |w, f| {
            *Reader::new(f, leak)
                .unwrap()
                .observe(w, 16, 128, 100_000)
                .unwrap()
                .last()
                .unwrap()
        };
        let x = read(OneTwo, 0.5);
        let y = read(TwoOne, 0.5);
        let blind = read(OneTwo, 0.);
        assert!(x.drive.net() < -0.002);
        close(x.drive.net(), -y.drive.net(), 1e-11);
        close(blind.drive.net(), 0., 1e-14);
        close(blind.energy.heat, x.energy.witness + x.energy.heat, 1e-12);
        close(blind.energy.extension, x.energy.extension, 1e-12);
        close(read(One, 0.5).drive.net(), 0., 2e-12);
    }
    let primary = |w| powers(w, 0.).unwrap()[0];
    close(primary(One), primary(Two), 1e-15);
    // The process sends exactly twelve decimal places.
    assert_eq!(
        format!("{:.12}", primary(One)),
        format!("{:.12}", primary(Two))
    );
    let [a, b] = powers(One, 0.5).unwrap();
    let [c, d] = powers(Two, 0.5).unwrap();
    assert!(a < b && c > d)
}
#[test]
fn positive_inertia_resolves_the_prepared_pair_at_finite_cost() {
    let mut prev = 1.;
    for m in [1., 0.5, 0.25, 0.125, 0.0625] {
        let a = inertia::compare(One, m, 1024).unwrap();
        let b = inertia::compare(One, m, 2048).unwrap();
        assert!(a.peak < prev && a.peak > 0.1 * m && a.peak < 0.13 * m);
        assert!(a.rms > 0.02 * m && a.balance < 2e-9);
        close(a.peak, b.peak, 5e-6);
        close(a.rms, b.rms, 5e-6);
        prev = a.peak;
    }
}
#[test]
fn one_more_trip_extracts_only_a_difference_that_still_exists() {
    for h in [One, OneTwo] {
        let a = Echo::new(h, 0.5, 256).unwrap();
        let b = Echo::new(h.partner(), 0.5, 256).unwrap();
        let silent = Echo::new(h, 0., 256).unwrap();
        assert_eq!(silent.first_echo(), None);
        assert_eq!(silent.last().motor, 0.);
        for p in a.records() {
            assert!(p.residual().abs() < 3e-11);
            assert!(p.charge >= 0. && p.charge <= CAPACITY);
            assert!(p.motor <= p.echo_out + 1e-14);
            assert!(p.sent_back <= p.first_out * 0.5 + 1e-10);
        }
        let mut peak: f64 = 0.;
        for k in 0..=4096 {
            let t = k as f64 / 64.;
            let [p, q] = a.receive(t).unwrap();
            let [u, v] = b.receive(t).unwrap();
            if t < 29. || h == OneTwo {
                close(p, u, 8e-11);
                close(q, v, 8e-11)
            }
            peak = peak.max((q - v).abs());
        }
        if h == One {
            assert!(a.first_echo().unwrap() - b.first_echo().unwrap() > 3.);
            assert!(peak > 0.05 && b.last().motor - a.last().motor > 0.002);
        } else {
            close(a.first_echo().unwrap(), b.first_echo().unwrap(), 2e-9);
            close(a.last().motor, b.last().motor, 1e-11);
        }
    }
}
#[test]
fn invalid_states_do_not_manufacture_readings() {
    for u in [f64::NAN, f64::INFINITY, -1., 1.] {
        assert!(Ray::moving(u).is_err());
    }
    assert!(Slide::new(1e-6, 0.).unwrap().response(1e12, 0.).is_err());
    assert!(Slide::new(1., 1.).unwrap().response(0., 1.).is_err());
    assert!(inertia::compare(One, 0., 128).is_err());
    assert!(inertia::compare(One, 0.02, 64).is_err());
    assert!(Reader::new(0.5, 0.1)
        .unwrap()
        .observe(One, 4, 64, 0)
        .is_err());
    assert!(Two.at(f64::NAN).is_err());
    assert!(Echo::new(One, 1.1, 64).is_err())
}
