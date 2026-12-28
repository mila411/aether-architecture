//! Keel supplies two sections, one immediately after the third return and
//! one at the first seating collision with the die. Only the first section
//! still needs a ray. No code from the singular solver advances Bellows.
use aether_bellows::{anvil::Section, Body, Light, Result};
use aether_keel::{
    bench::{stroke, Circuit as Keel},
    mechanics::Stop,
};

fn body(b: aether_keel::mechanics::Body) -> Body {
    Body { x: b.x, v: b.v }
}

pub struct Fourth {
    pub start: Section,
    pub three: [Body; 3],
    pub seat_time: f64,
    pub contact_time: f64,
    pub mirror_time: f64,
    pub ray_energy: f64,
    pub gap: f64,
    pub c: f64,
}

pub fn fourth(n: u32) -> Result<Fourth> {
    let mut k = Keel::start(stroke(n as f64 / 64.))?.0;
    for _ in 0..3 {
        k = k.lap()?.next;
    }
    if !matches!(k.lap(), Err("three-body contact")) {
        return Err("expected Keel's unresolved lap");
    }
    let r = k.section();
    let h = r.rig.hammer();
    let start = Section {
        bodies: [
            body(r.rig.pedestal()),
            body(h),
            body(r.rig.die),
            body(r.end),
        ],
        light: [Light {
            x: h.x,
            p: -r.energy / r.c,
        }],
    };
    let strip = r.rig.advance(0.75, 0.)?;
    let v = strip.end;
    if !v.seated()
        || strip.impacts.len() != 1
        || strip.impacts[0].kind != Stop::Seat
        || v.drift <= v.die.v
        || v.gap() <= 0.
    {
        return Err("unexpected seating");
    }
    let dt = v.gap() / (v.drift - v.die.v);
    let x = v.center + dt * v.drift;
    let three = [
        Body { x, v: v.drift },
        Body { x, v: v.drift },
        Body { x, v: v.die.v },
    ];
    let contact_time = 0.75 + dt;
    // The old remote impulse is used solely to bound the quiet interval
    // of the extracted three-body control.
    let ray = r.ray(aether_keel::ray::Direction::Left);
    let mirror_time = ray.to_end(h.x, r.end)?;
    let mirror = r.end.after(mirror_time);
    let back = ray.reflect(mirror)?.outgoing.ok_or("missing reflection")?;
    let gap = x - (mirror.x + r.c * (contact_time - mirror_time));
    let ray_energy = if contact_time < mirror_time {
        r.energy
    } else {
        back.energy
    };
    Ok(Fourth {
        start,
        three,
        seat_time: strip.impacts[0].at,
        contact_time,
        mirror_time,
        ray_energy,
        gap,
        c: r.c,
    })
}
