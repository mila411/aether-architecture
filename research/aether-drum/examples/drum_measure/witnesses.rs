//! Which histories agree, for which observers, through which cut?
use super::csv::{table, Check};
use aether_drum::{
    apparatus::{belt, Exposure, Waiting, BIN, CUT},
    drum::{Bridge, Drum, Profile},
    field::{prepare, Grid, Spot},
    lab::{follow, read, Audit, Run},
    marks::Recorder,
};
use std::path::Path;
type Movie = Vec<(usize, usize, u64)>;
struct Witness {
    run: Run,
    field: Movie,
    inside: Vec<Vec<u64>>,
    marks: Recorder,
}
fn record(g: Grid, e: Exposure, offset: f64, b: Bridge) -> Check<Witness> {
    let (mut field, mut inside, mut marks) = (Vec::new(), Vec::new(), Recorder::default());
    let r = follow(
        Drum::new(g, Profile::Cosine, b)?,
        e.light(g, offset)?,
        16.,
        Audit::EveryStep,
        |tick, s| {
            for v in s.emitted {
                field.push((tick, v.i, v.a.to_bits()))
            }
            let mut v = Vec::new();
            for i in 0..g.len_x() {
                if g.x(i).abs() >= 1. {
                    continue;
                }
                assert_eq!(s.push[i], 0.);
                assert!(s.bend[i].is_empty());
                for skin in s.skins {
                    v.extend([skin.left[i].to_bits(), skin.right[i].to_bits()]);
                }
                v.extend([s.surface[i].to_bits(), s.transfer[i].to_bits()]);
            }
            inside.push(v);
            marks.observe(g, tick, s.transfer);
        },
    )?;
    Ok(Witness {
        run: r,
        field,
        inside,
        marks,
    })
}
fn witnesses(dir: &Path) -> Check {
    let mut out=table(dir,"witness","case,n,offset,emitted,equal_movie,equal_ports,inside_steps,scalars_per_step,prefix,last_light,first_work,w1,w2,x1,x2,work,front,back,de,dp")?;
    for n in [16, 32, 64, 128] {
        let g = Grid::new(n)?;
        let pair = Exposure::balanced(1., 0.);
        let a = record(g, pair, 0., belt())?;
        for (label, e, t, b) in [
            ("base", pair, 0., belt()),
            ("free", pair, 0., Bridge::default()),
            (
                "stiff",
                pair,
                0.,
                Bridge {
                    yield_speed: 0.2,
                    ..belt()
                },
            ),
            (
                "linear",
                pair,
                0.,
                Bridge {
                    yield_speed: 0.,
                    ..belt()
                },
            ),
            ("shifted", Exposure::balanced(0., 0.5), 0.5, belt()),
            ("earlier", Exposure::balanced(0., 0.5), 0., belt()),
            ("reverse", Exposure::balanced(-1., 0.), 0., belt()),
        ] {
            let w = record(g, e, t, b)?;
            let prefix = a
                .inside
                .iter()
                .zip(&w.inside)
                .take_while(|(x, y)| x == y)
                .count();
            let r = &w.run;
            let m = &w.marks.marks;
            if label == "shifted" {
                assert!(prefix > a.marks.marks[0].end && prefix < a.marks.marks[1].begin);
                assert_eq!(a.marks.marks[0], m[0]);
            }
            if e.gap == 1. {
                assert_eq!(w.field, a.field);
            }
            row!(
                out,
                label,
                n,
                t,
                w.field.len(),
                w.field == a.field,
                r.ports == a.run.ports,
                w.inside.len(),
                w.inside[0].len(),
                prefix,
                r.last_light.map(|j| (j + 1) as f64 * g.h()),
                r.first_work.map(|j| j as f64 * g.h()),
                m.first().map(|z| z.work),
                m.get(1).map(|z| z.work),
                m.first().map(|z| z.centre),
                m.get(1).map(|z| z.centre),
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

// A spacetime section with finite bins for a small offline viewer.
// Average the post-step velocity over each eighth of the length at the
// right cut. Sum the impulses and delivered work during the whole bin.
fn bands(dir: &Path) -> Check {
    let mut out = table(dir, "bands", "case,t_end,x,front,back,pressure,work")?;
    let g = Grid::new(32)?;
    let stride = g.rate() / 8;
    for (label, e, t) in [
        ("delay", Exposure::balanced(1., 0.), 0.),
        ("shifted", Exposure::balanced(0., 0.5), 0.5),
    ] {
        let mut bins = vec![[0.; 2]; g.len_x() / stride];
        let mut data = Vec::new();
        follow(
            Drum::new(g, Profile::Cosine, belt())?,
            e.light(g, t)?,
            16.,
            Audit::EveryStep,
            |tick, s| {
                for (k, b) in bins.iter_mut().enumerate() {
                    let first = k * stride;
                    let span = first..first + stride;
                    for i in span.clone() {
                        b[0] += s.push[i] * g.h();
                        b[1] += s.transfer[i] * g.h();
                    }
                    if (tick + 1) % stride == 0 {
                        let [a, c] = s.skins.map(|skin| {
                            span.clone().map(|i| skin.velocity(i)).sum::<f64>() / stride as f64
                        });
                        if [a, c, b[0], b[1]].into_iter().any(|y| y != 0.) {
                            let x = (g.x(first) + g.x(first + stride - 1)) / 2.;
                            data.push(((tick + 1) as f64 * g.h(), x, a, c, b[0], b[1]));
                        }
                        *b = [0.; 2];
                    }
                }
            },
        )?;
        for (t, x, a, c, p, w) in data {
            row!(out, label, t, x, a, c, p, w);
        }
    }
    Ok(())
}
pub fn run(dir: &Path) -> Check {
    witnesses(dir)?;
    bands(dir)
}

// Send a separately charged inquiry after the first delivery. Both
// comparison worlds receive exactly the same probe on their live sections.
pub fn extend(dir: &Path) -> Check {
    let mut out=table(dir,"probe","n,position,start,dose,price,free,loaded,difference,equal_movie,same_bin,count,open,same_pair,second,work,de,dp")?;
    for n in [32, 64, 128] {
        let g = Grid::new(n)?;
        let source = Exposure::balanced(1., 0.);
        let free = Waiting::launch(g, source, Bridge::default())?;
        let live = Waiting::launch(g, source, belt())?;
        let run = |state: &Waiting, x: f64, t: f64, dose: f64| -> Check<(Run, Movie, Recorder)> {
            let f = prepare(g, t - CUT + 0.5, &[Spot::new(x, t - CUT, dose.sqrt())])?;
            let mut movie = Vec::new();
            let mut marks = Recorder::default();
            let r = follow(
                state.run.medium.clone(),
                f,
                16. - CUT,
                Audit::Final,
                |tick, s| {
                    for v in s.emitted {
                        movie.push((tick, v.i, v.a.to_bits()))
                    }
                    marks.observe(g, tick, s.transfer)
                },
            )?;
            Ok((r, movie, marks))
        };
        let (_, _, baseline) = run(&live, 0., 3., 0.)?;
        assert_eq!(baseline.marks.len(), 2);
        for x in [-0.5, 0.5, 1.5] {
            for t in [3., 3.25, 3.5, 3.75, 4., 5., 14., 14.5] {
                for dose in [1. / 1024., 1. / 64., 0.25] {
                    let (a, ma, ra) = run(&free, x, t, dose)?;
                    let (b, mb, rb) = run(&live, x, t, dose)?;
                    assert!(ra.marks.is_empty() && a.work == 0.);
                    assert_eq!(a.charge, b.charge);
                    let l = a.ports[0] + a.ports[1];
                    let r = b.ports[0] + b.ports[1];
                    row!(
                        out,
                        n,
                        x,
                        t,
                        dose,
                        b.charge.price,
                        l,
                        r,
                        r - l,
                        ma == mb,
                        read([l, r], BIN)? == "tie",
                        rb.marks.len(),
                        rb.open(),
                        rb.marks == baseline.marks,
                        rb.marks.get(1).map(|m| m.centre),
                        b.work,
                        a.de.max(b.de),
                        a.dp.max(b.dp)
                    );
                }
            }
        }
    }
    Ok(())
}
