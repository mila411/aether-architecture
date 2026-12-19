use super::medium::{distance2, Field, Mesh, A, B, FAR};
use super::table::Table;
use super::trials::{reference, sample, OLD, PROBES};
use super::world::{seeds, Past, LAMPS};
use super::Result;

fn prefix(m: Mesh, dark: &Field, t: &Table) -> Result<Past> {
    prepare(m, dark, t.distance, t.old, t.imbalance)
}
pub(super) fn prepare(
    m: Mesh,
    dark: &Field,
    distance: f64,
    old: f64,
    imbalance: f64,
) -> Result<Past> {
    let mut p = Past::start(m, dark, distance, old, imbalance)?;
    p.wait(12 * m.ticks)?;
    Ok(p)
}

fn basic(t: &Table, p: &Past, full: bool) -> Result {
    t.run(p, "pair", 0, LAMPS)?;
    let mut lamps = LAMPS;
    lamps[1].angle = 0.;
    t.run(p, "a_only", 0, lamps)?;
    lamps = LAMPS;
    lamps[0].angle = 0.;
    t.run(p, "b_only", 0, lamps)?;
    if full {
        lamps[1].angle = 0.;
        t.run(p, "silent", 0, lamps)?;
        let mut lamps = LAMPS;
        for l in &mut lamps {
            l.skew = 0.;
        }
        t.run(p, "centred", 0, lamps)?;
        for (k, l) in lamps.iter_mut().enumerate() {
            l.skew = -LAMPS[k].skew;
        }
        t.run(p, "reversed", 0, lamps)?;
    }
    Ok(())
}

// A book always starts with both complete calibration blocks. In the
// single-emitter controls both shutters still have independent clocks.
fn book(t: &mut Table, worlds: [&Past; 2], trial: &str) -> Result {
    let setup = |mut l: [super::world::Lamp; 2]| {
        match trial {
            "left" => l[1].angle = 0.,
            "right" => l[0].angle = 0.,
            _ => (),
        }
        l
    };
    for (old, p) in [0., OLD].into_iter().zip(worlds) {
        t.old = old;
        for k in 0..=2 * PROBES {
            t.run(p, "cal", k, setup(reference(k)))?;
        }
    }
    let groups: &[&str] = if trial == "series" {
        &["dim", "gain", "strong", "width", "time", "loose"]
    } else {
        &["gain", "loose"]
    };
    let range = match trial {
        "series" => 0..16,
        "repeat" => 0..8,
        "book-check" => 0..1,
        _ => 16..32,
    };
    for (old, p) in [0., OLD].into_iter().zip(worlds) {
        t.old = old;
        for g in groups {
            for i in range.clone() {
                t.run(p, g, i, setup(sample(g, i)))?;
            }
        }
    }
    Ok(())
}

fn ordinary(m: Mesh, mode: &str, trial: &str, distance: f64) -> Result {
    let mut t = Table::new(mode)?;
    t.distance = distance;
    let dark = m.grow(&seeds(distance))?;
    if matches!(trial, "series" | "repeat" | "left" | "right" | "book-check") {
        let empty = prefix(m, &dark, &t)?;
        t.old = OLD;
        let prior = prefix(m, &dark, &t)?;
        return book(&mut t, [&empty, &prior], trial);
    }
    for old in [0., OLD] {
        t.old = old;
        let p = prefix(m, &dark, &t)?;
        match trial {
            "check" => basic(&t, &p, false)?,
            "audit" => basic(&t, &p, true)?,
            _ => return Err("unknown design"),
        }
    }
    if trial == "audit" {
        t.old = -OLD;
        basic(&t, &prefix(m, &dark, &t)?, true)?;
        t.old = OLD;
        for (i, delta) in [1e-5, 0.0001, 0.001, 0.01].into_iter().enumerate() {
            t.imbalance = delta;
            t.run(&prefix(m, &dark, &t)?, "leak", i, LAMPS)?;
        }
    }
    Ok(())
}

// Intervene at age 12, before either local release. Separate residual
// light and axial motion from the disturbed in-plane motion. A matched
// mechanical control spends the same initial spin with g=0 until age 12.
fn cuts(m: Mesh, mode: &str, d: f64, blind: bool) -> Result {
    let mut t = Table::new(mode)?;
    t.distance = d;
    let dark = m.grow(&seeds(d))?;
    let none = prefix(m, &dark, &t)?;
    if !blind {
        t.run(&none, "empty", 0, LAMPS)?;
    }
    t.old = OLD;
    for (i, coupled) in [true, false].into_iter().enumerate() {
        let states = separate(m, &dark, &none, d, coupled)?;
        if blind {
            return book(&mut t, [&none, &states[3]], "faded");
        }
        for (name, state) in ["live", "plane", "strip", "outside"]
            .into_iter()
            .zip(&states)
        {
            t.run(state, name, i, LAMPS)?;
        }
    }
    Ok(())
}

pub(super) fn separate(
    m: Mesh,
    dark: &Field,
    none: &Past,
    distance: f64,
    coupled: bool,
) -> Result<[Past; 4]> {
    let mut initial = m;
    if !coupled {
        initial.law.coupling = 0.;
    }
    let mut p = prepare(
        initial,
        &dark.copy_with(initial, |_, s| s)?,
        distance,
        OLD,
        0.,
    )?;
    let live = p.clone();
    let planar = p.field.copy_with(m, |_, mut s| {
        s.q[2] = 0.;
        s.p[2] = 0.;
        s.w = 0.;
        s.rate = 0.;
        s
    })?;
    p.replace(planar, m);
    let plane = p.clone();
    // Same labels, remove the state of distant emitters. Taper to
    // the copy with no past; no force acts on this boundary later.
    let mut empty = none.field.sites().iter();
    let patch = p.field.copy_with(m, |r, mut s| {
        let other = empty.next().unwrap();
        let f = (4.5 - r[0].abs()).clamp(0., 1.);
        let f = f * f * (3. - 2. * f);
        for k in 0..2 {
            s.p[k] = other.p[k] + f * (s.p[k] - other.p[k]);
            s.q[k] = other.q[k] + f * (s.q[k] - other.q[k]);
        }
        s
    })?;
    p.replace(patch, m);

    // Keep *both* bodies and clocks from the empty world. Only the
    // surrounding medium is different at the start of this test.
    let mut original = none.field.sites().iter();
    let outside = p.field.copy_with(m, |r, mut s| {
        let other = original.next().unwrap();
        let f = (distance2(r, A).min(distance2(r, B)).sqrt() - 2.).clamp(0., 1.);
        let f = f * f * (3. - 2. * f);
        for k in 0..2 {
            s.p[k] = other.p[k] + f * (s.p[k] - other.p[k]);
            s.q[k] = other.q[k] + f * (s.q[k] - other.q[k]);
        }
        s
    })?;
    let mut reset = none.clone();
    reset.replace(outside, m);
    Ok([live, plane, p, reset])
}

pub fn run(mode: &str, trial: &str) -> Result {
    let mesh = Mesh::sheet(193, 12);
    let mut near = mesh;
    near.width = 32.;
    near.n = 129;
    let mut small = Mesh::sheet(81, 8);
    small.width = 40.;
    let mut cube = Mesh::sheet(97, 10);
    cube.cube = true;
    cube.width = 36.;
    match trial {
        "book-check" => ordinary(
            Mesh {
                width: 30.,
                ..Mesh::sheet(41, 5)
            },
            mode,
            trial,
            FAR,
        ),
        "left" | "right" => ordinary(mesh, mode, trial, FAR),
        "check" => ordinary(small, mode, "check", FAR),
        "series" => ordinary(mesh, mode, "series", FAR),
        "repeat" => ordinary(Mesh::sheet(241, 16), mode, "repeat", FAR),
        "audit" => ordinary(mesh, mode, "audit", FAR),
        "cuts" => cuts(mesh, mode, FAR, false),
        "faded" => cuts(mesh, mode, FAR, true),
        "near" => cuts(near, mode, 2.75, false),
        "fine-cuts" => cuts(Mesh::sheet(241, 16), mode, FAR, false),
        "coarse" => ordinary(Mesh::sheet(145, 10), mode, "check", FAR),
        "fine" => ordinary(Mesh::sheet(241, 16), mode, "check", FAR),
        "finer" => ordinary(Mesh::sheet(289, 20), mode, "check", FAR),
        "time" => ordinary(Mesh::sheet(193, 24), mode, "check", FAR),
        "wide" => ordinary(
            Mesh {
                width: mesh.h() * 257.,
                n: 257,
                ..mesh
            },
            mode,
            "check",
            FAR,
        ),
        "free" => {
            let mut free = mesh;
            free.law.coupling = 0.;
            ordinary(free, mode, "check", FAR)
        }
        "cube" => ordinary(cube, mode, "check", FAR),
        "cube-fine" => ordinary(
            Mesh {
                n: 145,
                ticks: 14,
                ..cube
            },
            mode,
            "check",
            FAR,
        ),
        _ => Err("unknown trial"),
    }
}

pub fn growth() -> Result {
    println!("trial,n,ticks,t,mean,left,right,a,b,light");
    for (kind, amp, binding) in [("rotating", 1., 0.5), ("flat", 0., 0.5), ("linear", 1., 0.)] {
        let mut m = Mesh::sheet(193, 12);
        m.law.binding = binding;
        let seed = seeds(FAR).map(|(r, a)| (r, a * amp));
        let mut f = m.start(&seed)?;
        for step in 0..=super::medium::BIRTH * m.ticks {
            if step > 0 {
                f.step(m.dt())?;
            }
            if step % (4 * m.ticks) == 0 {
                let b = f.balance();
                let [left, right, a, c] = seed.map(|(r, _)| f.read(r).map(|s| s.spin));
                println!(
                    "{kind},{},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                    m.n,
                    m.ticks,
                    step / m.ticks,
                    b.spin / m.width.powi(2),
                    left?,
                    right?,
                    a?,
                    c?,
                    b.light
                );
            }
        }
    }
    Ok(())
}

/// Hold all actuator settings fixed. Perturb the *formation* of the
/// two devices instead, separately from the two old concentrations.
pub fn drift(mode: &str) -> Result {
    let m = Mesh::sheet(193, 12);
    let mut t = Table::new(mode)?;
    for (name, scale) in [
        ("seed_tiny", 0.0001),
        ("seed_small", 0.001),
        ("seed_large", 0.01),
    ] {
        for index in 40..48 {
            let z = super::trials::offsets(index);
            let mut seed = seeds(FAR);
            for k in 0..2 {
                seed[k + 2].1 *= 1. + scale * z[k];
            }
            let dark = m.grow(&seed)?;
            for old in [0., OLD] {
                t.old = old;
                t.run(&prefix(m, &dark, &t)?, name, index, LAMPS)?;
            }
        }
    }
    // Same observers; now vary the size and sign of the hidden event.
    let dark = m.grow(&seeds(FAR))?;
    for (k, old) in [-1.2, -0.9, -0.45, -0.1, 0., 0.1, 0.45, 0.675, 0.9, 1.2]
        .into_iter()
        .enumerate()
    {
        t.old = old;
        t.run(&prefix(m, &dark, &t)?, "strength", k, LAMPS)?;
    }
    Ok(())
}
