//! Blind inference from the first two completed work positions. The
//! interrupted records, timing and nulls stay visible to the laboratory.
use super::csv::{table, Check, Table};
use aether_drum::{
    apparatus::{belt, write, Exposure, Waiting, DOSE},
    drum::{Bridge, Drum, Profile},
    field::{prepare, Grid, Spot},
    lab::{follow, Audit},
    marks::{infer, Recorder},
};
use std::path::Path;

const HEADER:&str="case,n,length,half,gap,shift,bias,drag,yield,cut,price,left,right,last_light,first_work,count,open,first,second,gap_hat,shift_hat,w1,w2,total,front,back,de,dp";
fn shoot(out: &mut Table, label: &str, g: Grid, e: Exposure, b: Bridge, cut: f64) -> Check {
    let (r, rec) = write(g, e, b, cut)?;
    let mut estimate = None;
    let a = rec.marks.first();
    let z = rec.marks.get(1);
    if let (Some(x), Some(y)) = (a, z) {
        estimate = Some(infer(x.centre, y.centre)?)
    }
    row!(
        out,
        label,
        g.rate(),
        g.length(),
        e.half,
        e.gap,
        e.shift,
        e.bias,
        b.drag,
        b.yield_speed,
        cut,
        r.charge.price,
        r.ports[0],
        r.ports[1],
        r.last_light.map(|j| (j + 1) as f64 * g.h()),
        r.first_work.map(|j| j as f64 * g.h()),
        rec.marks.len(),
        rec.open(),
        a.map(|m| m.centre),
        z.map(|m| m.centre),
        estimate.map(|x| x.0),
        estimate.map(|x| x.1),
        a.map(|m| m.work),
        z.map(|m| m.work),
        r.work,
        r.stores.front,
        r.stores.back,
        r.de,
        r.dp
    );
    Ok(())
}

fn budget(dir: &Path, g: Grid) -> Check {
    let mut out=table(dir,"budget","case,n,drag,yield,cut,light,price,last_light,left,right,peak_free,first_work,count,open,work,front,back,de,dp")?;
    let a = Spot::new(-2., 0., DOSE.sqrt());
    let b = Spot::new(2., 1., DOSE.sqrt());
    let c = Spot::new(-2., 0., (2. * DOSE).sqrt());
    let d = Spot::new(2., 0., DOSE.sqrt());
    let far = Spot::new(2., 3., DOSE.sqrt());
    let near = Spot::new(1., 0., DOSE.sqrt());
    for (label, spots) in [
        ("empty", vec![]),
        ("left", vec![a]),
        ("right", vec![b]),
        ("double", vec![c]),
        ("pair", vec![a, b]),
        ("simultaneous", vec![a, d]),
        ("late", vec![a, far]),
        ("touch", vec![near]),
    ] {
        let field = prepare(g, 3.5, &spots)?;
        let cut = 6.;
        let mut peak = 0_f64;
        for (drag, y) in [(0., 0.), (4., 0.), (4., 0.08), (4., 0.125), (4., 0.2)] {
            let mut rec = Recorder::default();
            let law = Bridge {
                radius: 1.,
                drag,
                yield_speed: y,
            };
            let r = follow(
                Drum::new(g, Profile::Cosine, law)?,
                field.clone(),
                cut,
                Audit::EveryStep,
                |t, s| rec.observe(g, t, s.transfer),
            )?;
            if drag == 0. {
                peak = r
                    .peak_speed
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| g.x(*i).abs() < 1.)
                    .map(|(_, v)| *v)
                    .fold(0., f64::max);
            }
            row!(
                out,
                label,
                g.rate(),
                drag,
                y,
                cut,
                r.charge.light,
                r.charge.price,
                r.last_light.map(|j| (j + 1) as f64 * g.h()),
                r.ports[0],
                r.ports[1],
                peak,
                r.first_work.map(|j| j as f64 * g.h()),
                rec.marks.len(),
                rec.open(),
                r.work,
                r.stores.front,
                r.stores.back,
                r.de,
                r.dp
            );
        }
    }
    Ok(())
}

fn marks(dir: &Path, g: Grid) -> Check {
    let mut out = table(
        dir,
        "marks",
        "case,n,length,gap,shift,mark,begin,end,centre,width,work,cut",
    )?;
    for (label, gap, shift) in [
        ("delay", 1., 0.),
        ("reverse", -1., 0.),
        ("moved", 0., 0.5),
        ("together", 0., 0.),
        ("clipped", 1., 0.45),
        ("miss", 1., 1.),
        ("edge", 0., 1.09375),
        ("edge_next", 0., 1.1015625),
        ("near", 0.5, 0.25),
        ("wide", 1.5, -0.125),
    ] {
        let cut = 48.;
        let (_, r) = write(g, Exposure::balanced(gap, shift), belt(), cut)?;
        assert!(!r.open());
        for (i, m) in r.marks.iter().enumerate() {
            row!(
                out,
                label,
                g.rate(),
                g.length(),
                gap,
                shift,
                i + 1,
                m.begin as f64 * g.h(),
                m.end as f64 * g.h(),
                m.centre,
                m.width,
                m.work,
                cut
            );
        }
    }
    Ok(())
}

fn retry(dir: &Path, g: Grid) -> Check {
    let mut out = table(
        dir,
        "retry",
        "case,n,flight,extra,count,open,work,mark,begin,end,centre,width,cost,de,dp",
    )?;
    let init = Waiting::launch(g, Exposure::balanced(1., 0.), belt())?;
    for flight in [
        0., 0.25, 0.5, 1., 2., 3., 4., 6., 8., 9., 10., 10.5, 11., 11.5, 12., 12.5, 13., 14., 15.,
        16.,
    ] {
        let mode = if flight == 0. { "original" } else { "copy" };
        let (r, rec) = init.finish(mode, flight)?;
        assert!(!rec.marks.is_empty());
        for (i, m) in rec.marks.iter().enumerate() {
            row!(
                out,
                mode,
                g.rate(),
                flight,
                r.charge.price,
                rec.marks.len(),
                rec.open(),
                r.work,
                i + 1,
                2. + m.begin as f64 * g.h(),
                2. + m.end as f64 * g.h(),
                m.centre,
                m.width,
                m.work,
                r.de,
                r.dp
            );
        }
    }
    Ok(())
}
pub fn core(dir: &Path) -> Check {
    let g = Grid::new(64)?;
    budget(dir, g)?;
    marks(dir, g)?;
    retry(dir, g)?;
    let mut out = table(dir, "strip", HEADER)?;
    for (label, gap, shift) in [
        ("delay", 1., 0.),
        ("reverse", -1., 0.),
        ("moved", 0., 0.5),
        ("together", 0., 0.),
        ("near", 0.5, 0.25),
        ("wide", 1.5, -0.125),
        ("between", 1., 0.35),
        ("clipped", 1., 0.45),
        ("outside", 1., 0.75),
        ("miss", 1., 1.),
        ("edge", 0., 1.09375),
        ("edge_next", 0., 1.1015625),
    ] {
        shoot(
            &mut out,
            label,
            g,
            Exposure::balanced(gap, shift),
            belt(),
            18.,
        )?;
    }
    for (drag, y) in [
        (0., 0.),
        (4., 0.),
        (4., 0.08),
        (4., 0.1),
        (4., 0.15),
        (4., 0.2),
    ] {
        shoot(
            &mut out,
            "law",
            g,
            Exposure::balanced(1., 0.),
            Bridge {
                radius: 1.,
                drag,
                yield_speed: y,
            },
            18.,
        )?;
    }
    for bias in [-0.5, -0.25, -0.125, 0.125, 0.25, 0.5] {
        shoot(
            &mut out,
            "unbalanced",
            g,
            Exposure {
                bias,
                ..Exposure::balanced(1., 0.)
            },
            belt(),
            18.,
        )?;
    }
    for cut in [2., 2.875, 3., 14.75, 14.875, 15., 19., 32., 48., 64.] {
        shoot(&mut out, "cut", g, Exposure::balanced(1., 0.), belt(), cut)?;
    }
    Ok(())
}

pub fn extend(dir: &Path) -> Check {
    let mut survey = table(dir, "survey", HEADER)?;
    for n in [16, 32, 64] {
        let g = Grid::new(n)?;
        for i in -8_i32..=8 {
            for j in -4_i32..=4 {
                let gap = i as f64 / 4.;
                let shift = j as f64 / 4.;
                shoot(
                    &mut survey,
                    "scan",
                    g,
                    Exposure::balanced(gap, shift),
                    belt(),
                    18.,
                )?;
            }
        }
    }
    let mut limits = table(dir, "limits", HEADER)?;
    for n in [8, 16, 32, 64, 128, 256] {
        let g = Grid::new(n)?;
        for (gap, shift) in [(1., 0.), (0., 0.5), (1., 0.35), (1., 0.45), (1., 1.)] {
            shoot(
                &mut limits,
                "mesh",
                g,
                Exposure::balanced(gap, shift),
                belt(),
                18.,
            )?;
        }
        if n <= 128 {
            for length in [12, 16, 20] {
                for half in [1.5, 2., 2.5] {
                    let e = Exposure {
                        half,
                        ..Exposure::balanced(1., 0.)
                    };
                    shoot(
                        &mut limits,
                        "path",
                        Grid::ring(n, length)?,
                        e,
                        belt(),
                        length as f64,
                    )?;
                }
            }
        }
    }
    for n in [32, 64, 128] {
        let g = Grid::new(n)?;
        for bias in [-0.5, -0.25, -0.125, -0.0625, 0., 0.0625, 0.125, 0.25, 0.5] {
            let e = Exposure {
                bias,
                ..Exposure::balanced(1., 0.)
            };
            for y in [0.08, 0.1, 0.125, 0.15, 0.175] {
                shoot(
                    &mut limits,
                    "yield",
                    g,
                    e,
                    Bridge {
                        yield_speed: y,
                        ..belt()
                    },
                    18.,
                )?;
            }
        }
    }
    Ok(())
}
