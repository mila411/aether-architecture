//! Three different equivalences at one surface. Represent empty optical
//! sites by +0 and compare all stations, signs and depths on every cut.
use super::csv::{table, Check};
use aether_drum::{
    apparatus::{belt, DOSE},
    drum::{Bridge, Drum, Profile},
    field::{Field, Grid, Sample, Spot},
    lab::{follow, pair, trial, Audit},
};
use std::path::Path;

#[derive(Default)]
struct Trace {
    input: Vec<u64>,
    motion: Vec<u64>,
    bend: Vec<u64>,
    light: Vec<u64>,
    pressure: Vec<u64>,
    work: Vec<u64>,
}
fn plane(dst: &mut Vec<u64>, n: usize, s: &[Sample]) {
    let p = dst.len();
    dst.resize(p + n, 0);
    for v in s {
        dst[p + v.i] = v.a.to_bits()
    }
}
fn snap(g: Grid, f: Field) -> Check<Trace> {
    let mut t = Trace::default();
    let state = Drum::new(g, Profile::Cosine, belt())?;
    for v in f.planes() {
        plane(&mut t.input, g.len_x(), v)
    }
    let m = state.turn_steps();
    follow(state, f, 1.25, Audit::EveryStep, |_, s| {
        for skin in s.skins {
            t.motion
                .extend(skin.right.iter().chain(&skin.left).map(|x| x.to_bits()));
        }
        for v in s.bend {
            if v.is_empty() {
                t.bend.resize(t.bend.len() + m, 0)
            } else {
                assert_eq!(v.len(), m);
                t.bend.extend(v.iter().map(|x| x.to_bits()));
            }
        }
        plane(&mut t.light, g.len_x(), s.emitted);
        t.pressure.extend(s.push.iter().map(|x| x.to_bits()));
        t.work.extend(s.transfer.iter().map(|x| x.to_bits()));
    })?;
    Ok(t)
}
fn diff(a: &[u64], b: &[u64]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}

fn identity(dir: &Path) -> Check {
    let mut out=table(dir,"identity","case,n,price_a,price_b,in_fields,in_diff,bend_fields,bend_diff,skin_fields,skin_diff,local_fields,push_diff,work_diff,reply_diff")?;
    let g = Grid::new(32)?;
    let field = |a: f64, b: f64| {
        let l = Spot::new(-0.25, 0., 0.5);
        let r = Spot::new(0., 0.125, -0.5);
        Field::sample(g, 0.75, |x, z| {
            let u = l.value(g, x, z) + r.value(g, x, z);
            a * u + b * u
        })
    };
    let direct = field(1., 0.)?;
    let mut compare = |label: &str, l: &Field, r: &Field| -> Check {
        let a = snap(g, l.clone())?;
        let b = snap(g, r.clone())?;
        row!(
            out,
            label,
            g.rate(),
            l.charge().price,
            r.charge().price,
            a.input.len(),
            diff(&a.input, &b.input),
            a.bend.len(),
            diff(&a.bend, &b.bend),
            a.motion.len(),
            diff(&a.motion, &b.motion),
            a.work.len(),
            diff(&a.pressure, &b.pressure),
            diff(&a.work, &b.work),
            diff(&a.light, &b.light)
        );
        Ok(())
    };
    compare("halves", &direct, &field(0.5, 0.5)?)?;
    compare("opposed", &direct, &field(2., -1.)?)?;
    compare("negative", &direct, &field(-1., 0.)?)?;
    let spots = |half, sign| pair(g, half, 0., DOSE, sign);
    let apart = spots(0.5, 1.)?;
    compare("disjoint", &apart, &spots(0.5, -1.)?)?;
    compare("merged", &apart, &spots(0., 1.)?.priced(2. * DOSE)?)?;
    compare(
        "overlap",
        &spots(0.125, 1.)?.priced(2. * DOSE)?,
        &spots(0.125, -1.)?.priced(2. * DOSE)?,
    )?;
    compare(
        "cancel",
        &spots(0., -1.)?,
        &Field::sample(g, 0.5, |_, _| 0.)?,
    )
}

// Piecewise constant preparations make the equal-price comparison exact.
// A strip of unit width at amplitude 1 and a quarter at amplitude 2
// send the same energy on every plane, including the source recoil.
fn matched(dir: &Path) -> Check {
    let mut out = table(
        dir,
        "matched",
        "case,n,cells,light,price,recoil,left,right,front,momentum,peak,de,dp",
    )?;
    for n in [16, 32, 64, 128] {
        let g = Grid::new(n)?;
        let mut charge = None;
        for name in ["wide", "narrow", "apart", "spaced"] {
            let f = Field::sample(g, 0.5, |x, _| {
                let d = x.abs();
                match name {
                    "wide" if d < 0.5 => 1.,
                    "narrow" if d < 0.125 => 2.,
                    "apart" if (d - 1.).abs() < 0.25 => 1.,
                    "spaced" if d < 0.5 && ((d + 0.5) * n as f64) as usize % 4 == 0 => 2.,
                    _ => 0.,
                }
            })?;
            let cells = f.planes()[0].len();
            let r = trial(f, Profile::Cosine, Bridge::default(), 1.)?;
            let c = r.charge;
            assert_eq!(*charge.get_or_insert(c), c);
            row!(
                out,
                name,
                n,
                cells,
                c.light,
                c.price,
                c.recoil,
                r.ports[0],
                r.ports[1],
                r.stores.front,
                r.stores.momentum,
                r.peak_speed.into_iter().fold(0., f64::max),
                r.de,
                r.dp
            );
        }
    }
    Ok(())
}

pub fn run(dir: &Path) -> Check {
    identity(dir)?;
    matched(dir)?;
    let mut out=table(dir,"overlap","n,distance,gap,sign,control,light,price,recoil,left,right,front,max_speed,peak_impulse,de,dp")?;
    let g = Grid::new(64)?;
    for d in (0..=10).map(|x| x as f64 / 16.).chain([1., 2.]) {
        for gap in [0., 0.125, 0.25, 0.5] {
            for sign in [-1., 1.] {
                let f = pair(g, d * 0.5, gap, DOSE, sign)?;
                for control in ["amplitude", "price"] {
                    let input = if control == "amplitude" {
                        f.clone()
                    } else if f.charge().light == 0. {
                        continue;
                    } else {
                        f.clone().priced(2. * DOSE)?
                    };
                    let r = trial(input, Profile::Cosine, Bridge::default(), gap + 1.)?;
                    let c = r.charge;
                    let max = |a: &[f64]| a.iter().copied().fold(0_f64, f64::max);
                    row!(
                        out,
                        g.rate(),
                        d,
                        gap,
                        sign,
                        control,
                        c.light,
                        c.price,
                        c.recoil,
                        r.ports[0],
                        r.ports[1],
                        r.stores.front,
                        max(&r.peak_speed),
                        max(&r.impulse_map) / g.h(),
                        r.de,
                        r.dp
                    );
                }
            }
        }
    }
    Ok(())
}
