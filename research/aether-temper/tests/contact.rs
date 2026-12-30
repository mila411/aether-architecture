#![forbid(unsafe_code)]
use aether_temper::{bench::*, Chamber, Head, Material, Result, Setup, A, B, C};

fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 5e-11 * (1. + a.abs() + b.abs()),
        "{a} != {b}"
    )
}
fn coupon() -> Material {
    Material {
        spring: 0.,
        drag: 0.,
        faster: 0.,
        weaker: 0.,
        conductance: 0.,
        ..Material::default()
    }
}

#[test]
fn relax_force_at_fixed_extension_and_creep_at_fixed_force() -> Result<()> {
    let m = coupon();
    let h = 1. / 128.;
    let mut gap = Head {
        y: 1.,
        e: 1.,
        ..Head::default()
    };
    let mut load = gap;
    let mut loss = 0.;
    for t in 1..=512 {
        let (x, c) = m.coupon(gap, h, 0.)?;
        assert_eq!(x.y, 1.);
        assert_eq!(c.work, 0.);
        assert_eq!(c.slide, 0.);
        close(x.e, (1. + m.rate * h).powi(-t));
        loss += c.loss;
        close(x.mechanical(m) + x.heat() + loss, 2.);
        gap = x;
        let (x, d) = m.coupon(load, h, h * m.rate)?;
        close(d.force, 4.);
        close(x.offset(), t as f64 * h * m.rate);
        close(d.work, d.flow_heat);
        assert_eq!(d.slide, 0.);
        load = x;
    }
    Ok(())
}

#[test]
fn the_limit_and_rate_are_separately_temperature_dependent() -> Result<()> {
    let m = Material {
        limit: 4.,
        weaker: 4.,
        faster: 3.,
        ..coupon()
    };
    let cold = Head {
        e: 0.75,
        ..Head::default()
    };
    let hot = Head {
        skin: m.capacity,
        ..cold
    };
    let (x, a) = m.coupon(cold, 1. / 64., 0.)?;
    let (y, b) = m.coupon(hot, 1. / 64., 0.)?;
    assert!(x.e > y.e && a.slide == 0. && b.slide > 0. && b.rate > a.rate && b.limit < a.limit);
    close(
        y.mechanical(m) + y.heat() + b.loss,
        hot.mechanical(m) + hot.heat(),
    );
    Ok(())
}

#[test]
fn no_force_means_no_flow_even_under_heat() -> Result<()> {
    let mut s = Setup::default();
    s.materials[A].spring = 0.;
    s.heads[A] = Head {
        y: 3.,
        skin: 40.,
        ..Head::default()
    };
    let (w, l) = run(s, 2, 1024)?;
    let a = w.heads()[A];
    assert_eq!(a.y, 3.);
    assert_eq!(a.e, 0.);
    close(a.heat(), 40.);
    assert!(a.body > 0.);
    assert_eq!(l.sites[A].flow, 0.);
    assert_eq!(w.total().mechanical, 0.);
    assert!(w.budget().is_none());
    Ok(())
}

#[test]
fn zero_flow_holds_a_loaded_offset() -> Result<()> {
    let mut s = poised(0., -8.);
    s.materials[A].rate = 0.;
    let (w, l) = run(s, 2, 512)?;
    assert_eq!(w.heads(), s.heads);
    assert_eq!(w.total().lines, 0.);
    assert_eq!(l.sites[A].flow, 0.);
    assert!(w.held_a().is_some());
    assert!(Chamber::new(poised(0., -8.), 2)?.held_a().is_none());
    let mut hot = s;
    hot.materials[A].limit = 9.;
    hot.heads[B].v = 2.;
    assert!(Chamber::new(hot, 2)?.held_a().is_none());
    Ok(())
}

#[test]
fn neither_arm_delivers_on_departure_and_each_impulse_is_paid() -> Result<()> {
    let mut s = poised(0., -8.);
    s.lengths = [8, 11];
    s.materials[B].limit = 0.15;
    let mut w = Chamber::new(s, 2)?;
    let h = w.h();
    let z = s.z;
    let mut log = Log::new(&w);
    for t in 1..=800 {
        let old = w.heads();
        let f = w.advance()?;
        log.observe(&w, &f);
        let x = w.heads();
        if t <= 16 {
            assert_eq!(x[B], Head::default())
        } else if t == 17 {
            assert!(x[B].v > 0.)
        }
        let [aa, ab, cb, cc] = f.incoming;
        let [u, v, r, p] = f.outgoing;
        let waves = [
            aa * aa - u * u,
            ab * ab + cb * cb - v * v - r * r,
            cc * cc - p * p,
        ];
        let push = [2. * z * aa, 2. * z * (ab - cb), 2. * z * cc];
        for i in [A, B, C] {
            let m = s.materials[i];
            let c = f.paid[i];
            close(2. * h * z * waves[i], c.work);
            let port = if i == B { z } else { 0.5 * z };
            close(
                m.mass * (x[i].v - old[i].v),
                h * (push[i]
                    - (port + m.drag) * x[i].v
                    - m.spring * (old[i].y + x[i].y) * 0.5
                    - c.force),
            );
            close(c.slide + c.creep, x[i].offset() - old[i].offset());
            close(
                c.work,
                x[i].mechanical(m) - old[i].mechanical(m) + c.loss + x[i].heat() - old[i].heat(),
            );
            assert!(c.dry_heat >= 0. && c.flow_heat >= 0. && c.drag_heat >= 0.);
        }
        log.check(&w)?;
    }
    assert!(log.sites[B].dry > 0.);
    Ok(())
}

#[test]
fn a_mark_requires_an_intervening_blank_and_its_original_sign() {
    let mut m = Mark::default();
    for (i, x) in [1., 2., 0.5, -1., -2., 0.].into_iter().enumerate() {
        m.see(i, x)
    }
    assert_eq!(m.first, Some(0));
    assert_eq!(m.lost, Some(2));
    assert_eq!(m.opposite, Some(3));
    assert_eq!(m.back, None);
    m.see(6, 1.);
    assert_eq!(m.back, Some(6));
    assert_eq!(m.dwell, 1)
}

#[test]
fn first_return_can_precede_the_earliest_self_echo() -> Result<()> {
    let mut s = poised(optical()?, -8.);
    s.lengths = [192; 2];
    let (mut w, mut l) = run(s, 4, 0)?;
    let mut f = w.arrest_a();
    let mut r = Log::new(&f);
    for step in 1..=1536 {
        let a = w.advance()?;
        let b = f.advance()?;
        l.observe(&w, &a);
        r.observe(&f, &b);
        if step <= 768 {
            assert_eq!(w.heads()[B], f.heads()[B])
        }
        assert_eq!((b.incoming[1], b.incoming[2]), (0., 0.));
    }
    let b = l.sites[B];
    let rf = r.sites[B];
    assert_eq!(b.hand.first, rf.hand.first);
    assert_eq!(b.hand.lost, rf.hand.lost);
    assert!(b.hand.lost.unwrap() < 768 && b.hand.back.unwrap() > 768);
    assert!(b.offset.back.is_some() && rf.hand.back.is_none() && rf.offset.back.is_none());
    assert!(l.sites[A].offset.lost.unwrap() < b.hand.back.unwrap());
    assert!(l.sites[A].peak_load < 1. && l.sites[A].flow > 0. && l.b.at_back.unwrap() > 0.);
    Ok(())
}

#[test]
fn exchanging_and_negating_ends_preserves_the_receiving_history() -> Result<()> {
    let mut s = poised(optical()?, -6.);
    s.lengths = [8, 9];
    s.heads[C].v = 1.;
    s.materials[C].rate = 0.1;
    let mut a = Chamber::new(s, 2)?;
    let mut b = Chamber::new(mirror(s), 2)?;
    for _ in 0..2048 {
        let x = a.advance()?;
        let y = b.advance()?;
        assert_eq!(a.heads()[B], b.heads()[B]);
        assert_eq!(x.paid[B].work, y.paid[B].work);
        assert_eq!(x.incoming[1], -y.incoming[2]);
    }
    Ok(())
}

#[test]
fn invalid_inputs_do_not_create_a_chamber() {
    let mut s = Setup::default();
    assert!(Chamber::new(s, 1).is_err());
    s.heads[A].skin = -1.;
    assert!(Chamber::new(s, 2).is_err());
    s.heads[A] = Head::default();
    s.materials[A].capacity = f64::NAN;
    assert!(Chamber::new(s, 2).is_err());
    s = poised(0., -17.);
    assert!(Chamber::new(s, 2).is_err())
}
