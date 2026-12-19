//! Reconstruct activity, then ask where the activity of one arc went.
use super::*;

pub(super) fn life() -> Result {
    println!("t,phase,z1,z2,strain,second,min,axis,arcs,peaks,eyes,bright,offset_a,offset_b,crest_a,crest_b");
    let mut run = Setup::default().start()?;
    for i in 0..=256 {
        let t = i as f64 / 8.;
        run.to(t)?;
        let f = &run.field;
        let axis = f.mean_phase();
        let arcs = run.arcs()?;
        let peaks = arcs.iter().flat_map(Island::peaks).count();
        let eyes: Vec<_> = arcs.iter().filter_map(Island::crest).collect();
        let bright = arcs.iter().map(|a| f.inside(a)).sum::<f64>();
        let position = |i: usize| value(eyes.get(i).map(|x| run.offset(*x)));
        let height = |i: usize| value(eyes.get(i).map(|x| f.intensity(*x)));
        let q = f.strain().ok_or("expected a delayed response")?;
        println!("{t},{axis:.10},{:.10},{:.10},{q:.10},{:.10},{:.6e},{:.10},{},{peaks},{},{bright:.10},{},{},{},{}",
            f.coherence(),f.harmonic(2).unwrap(),run.setup.law.second*q*q,
            f.minimum(512)?,f.intensity(axis),arcs.len(),eyes.len(),position(0),position(1),height(0),height(1));
    }
    Ok(())
}

pub(super) fn profiles() -> Result {
    use std::fmt::Write;
    let mut header = String::from("case,t,floor,arcs,peaks");
    for i in 0..=128 {
        write!(header, ",p{i}").unwrap();
    }
    println!("{header}");
    for (name, mut run) in [
        ("fork", super::bare::setup(Quiet).start()?),
        ("pair", super::bare::born_two()?),
        ("quiet", Setup::default().start()?),
        (
            "forward",
            Setup {
                history: Forward,
                ..Setup::default()
            }
            .start()?,
        ),
    ] {
        let mut audit = Vec::new();
        let bare = run.setup.law.response == Response::Instant;
        for k in 0..=320 {
            if k % 5 != 0 && !(bare && (80..=120).contains(&k)) {
                continue;
            }
            let t = k as f64 / 20.;
            run.advance(t, &mut audit)?;
            if t == PARENT && !bare {
                audit.push(run.field.restrict(&parent(&run)?)?);
            }
            let arcs = run.arcs()?;
            let peaks = arcs.iter().flat_map(Island::peaks).count();
            for old in [false, true] {
                if old && (bare || t < PARENT + 0.5) {
                    continue;
                }
                let prefix = if old { "old_" } else { "" };
                let mut line = format!(
                    "{prefix}{name},{t},{},{},{peaks}",
                    run.setup.floor,
                    arcs.len()
                );
                for j in -64..=64 {
                    let x = run.field.mean_phase() + j as f64 * PI / 64.;
                    let y = if old {
                        audit[0].intensity(x)
                    } else {
                        run.field.intensity(x)
                    };
                    write!(line, ",{y:.7}").unwrap();
                }
                println!("{line}");
            }
        }
    }
    Ok(())
}

fn parent(run: &Run) -> Result<Island> {
    let [a]: [Island; 1] = run.arcs()?.try_into().map_err(|_| "expected one parent")?;
    a.crest().ok_or("ambiguous parent")?;
    Ok(a)
}

fn pair(run: &Run) -> Result<[Island; 2]> {
    let arcs: [Island; 2] = run
        .arcs()?
        .try_into()
        .map_err(|_| "expected two bright arcs")?;
    if arcs.iter().any(|a| a.crest().is_none()) {
        return Err("unresolved pair");
    }
    Ok(arcs)
}

// Second accounting convention. Keep the order of infinitesimal
// amounts of activity on the phase circle. No tags or trajectory array.
// After the last drive the spatial mean current is exactly the spin.
// A primitive of the continuity equation therefore translates uniformly.
#[derive(Clone, Copy)]
struct MassArc {
    start: f64,
    length: f64,
}

impl MassArc {
    fn from(run: &Run, a: &Island) -> Self {
        debug_assert!(run.time() >= PARENT && run.setup.late_twist == 0.);
        Self {
            start: run.field.cumulative(a.midpoint() - 0.5 * a.width())
                - run.setup.law.spin * run.time() / TAU,
            length: run.field.inside(a),
        }
    }
    fn overlap(self, other: Self) -> f64 {
        let x = (other.start - self.start).rem_euclid(1.);
        let end = x + other.length;
        (self.length.min(end) - x).max(0.) + self.length.min((end - 1.).max(0.))
    }
}

pub(super) fn flow() -> Result {
    println!("history,t,parent,mass_a,mass_b,old_a,old_b,old_dim,fate_a,fate_b,fate_dim,origin_a,origin_b,whole_error,ordered_a,ordered_b,ordered_dim");
    for history in History::ALL {
        let mut run = Setup {
            history,
            ..Setup::default()
        }
        .start()?;
        run.to(PARENT)?;
        let source = parent(&run)?;
        let ranks = MassArc::from(&run, &source);
        let mut audit = [run.field.restrict(&source)?, run.field.whole()];
        let old = audit[0].total();
        for t in [
            FIRST_PAIR, 11.5, 12., 13., 14., 16., 20., 24., END, 48., 64., 96.,
        ] {
            run.advance(t, &mut audit)?;
            let [a, b] = pair(&run)?;
            let (x, y) = (run.field.inside(&a), run.field.inside(&b));
            let (u, v) = (audit[0].inside(&a), audit[0].inside(&b));
            let dim = old - u - v;
            let ra = ranks.overlap(MassArc::from(&run, &a));
            let rb = ranks.overlap(MassArc::from(&run, &b));
            let error = (x - audit[1].inside(&a))
                .abs()
                .max((y - audit[1].inside(&b)).abs());
            println!("{},{t},{old:.12},{x:.12},{y:.12},{u:.12},{v:.12},{dim:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{error:.3e},{ra:.12},{rb:.12},{:.12}",
                history.name(),u/old,v/old,dim/old,u/x,v/y,old-ra-rb);
        }
    }
    Ok(())
}

/// Start a new accounting window after resolution. The profiles may
/// persist even while the activity in them is thoroughly exchanged.
pub(super) fn exchange() -> Result {
    println!("history,t,source,source_mass,mass_a,mass_b,to_a,to_b,to_dim,fraction_a,fraction_b,origin_a,origin_b,ordered_a,ordered_b,ordered_dim");
    for history in [Quiet, Forward] {
        let mut run = Setup {
            history,
            ..Setup::default()
        }
        .start()?;
        run.to(12.)?;
        let [a, b] = pair(&run)?;
        let ra = MassArc::from(&run, &a);
        let rb = MassArc::from(&run, &b);
        let mut audit = [run.field.restrict(&a)?, run.field.restrict(&b)?];
        for t in [
            12.5, 13., 14., 16., 20., 24., 32., 40., 48., 64., 80., 96., 128., 160.,
        ] {
            run.advance(t, &mut audit)?;
            let [a, b] = pair(&run)?;
            let (x, y) = (run.field.inside(&a), run.field.inside(&b));
            let parts = |p: &Portion| (p.total(), p.inside(&a), p.inside(&b));
            let left = parts(&audit[0]);
            let right = parts(&audit[1]);
            let rest = (
                1. - left.0 - right.0,
                x - left.1 - right.1,
                y - left.2 - right.2,
            );
            let ta = MassArc::from(&run, &a);
            let tb = MassArc::from(&run, &b);
            let (aa, ab, ba, bb) = (
                ra.overlap(ta),
                ra.overlap(tb),
                rb.overlap(ta),
                rb.overlap(tb),
            );
            for (src, (mass, u, v), ua, ub) in [
                ("a", left, aa, ab),
                ("b", right, ba, bb),
                ("dim", rest, x - aa - ba, y - ab - bb),
            ] {
                println!("{},{t},{src},{mass:.12},{x:.12},{y:.12},{u:.12},{v:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{ua:.12},{ub:.12},{:.12}",
                    history.name(),mass-u-v,u/mass,v/mass,u/x,v/y,mass-ua-ub);
            }
        }
    }
    Ok(())
}

const CADENCE: f64 = 0.05;

pub(super) fn conditions() -> Result {
    println!("case,seed,diffusion,first,second,response,relaxation,spin,floor,birth,double,split,one_samples,two_samples,unresolved_samples,end_arcs,end_eyes,last_gap,end_z1,end_q,min");
    let base = Setup::default();
    let law = base.law;
    let mut cases = vec![
        ("free", base),
        (
            "instant",
            Setup {
                law: Law {
                    response: Response::Instant,
                    ..law
                },
                ..base
            },
        ),
        ("flat", Setup { seed: 0., ..base }),
        ("tiny", Setup { seed: 1e-5, ..base }),
        (
            "no_pull",
            Setup {
                law: Law { first: 0., ..law },
                ..base
            },
        ),
        (
            "weak",
            Setup {
                law: Law { first: 0.19, ..law },
                ..base
            },
        ),
        (
            "no_second",
            Setup {
                law: Law { second: 0., ..law },
                ..base
            },
        ),
        (
            "constant",
            Setup {
                law: Law {
                    response: Response::Constant,
                    second: -6.,
                    ..law
                },
                ..base
            },
        ),
        (
            "slow",
            Setup {
                law: Law {
                    response: Response::Delayed(48.),
                    ..law
                },
                ..base
            },
        ),
        (
            "diffuse",
            Setup {
                law: Law {
                    diffusion: 0.2,
                    ..law
                },
                rate: 400,
                ..base
            },
        ),
        (
            "stationary",
            Setup {
                law: Law { spin: 0., ..law },
                ..base
            },
        ),
    ];
    for second in [-2., -4., -6., -8., -10., -12., -14., -18., -20., -24.] {
        cases.push((
            "response",
            Setup {
                law: Law { second, ..law },
                ..base
            },
        ));
    }
    for floor in [1.2, 1.5, 1.8, 2., 2.25, 2.5, 2.75, 3., 3.25, 3.5, 3.75, 4.] {
        cases.push(("aperture", Setup { floor, ..base }));
    }
    for (name, cfg) in cases {
        let mut run = cfg.start()?;
        let (mut birth, mut double, mut split) = (None, None, None);
        let (mut one, mut two, mut mixed) = (0, 0, 0);
        let mut low = 1_f64;
        for k in 0..=(END / CADENCE) as usize {
            let t = k as f64 * CADENCE;
            run.to(t)?;
            let arcs = run.arcs()?;
            if arcs.iter().flat_map(Island::peaks).count() >= 2 {
                double.get_or_insert(t);
            }
            if arcs.iter().any(|a| a.crest().is_none()) {
                mixed += 1;
            } else if arcs.len() == 1 {
                birth.get_or_insert(t);
                one += 1;
            } else if arcs.len() == 2 {
                split.get_or_insert(t);
                two += 1;
            }
            if k % 10 == 0 {
                low = low.min(run.field.minimum(512)?);
            }
        }
        let arcs = run.arcs()?;
        let eyes = arcs.iter().filter_map(Island::crest).count();
        let l = cfg.law;
        let f = &run.field;
        let (response, lag) = match l.response {
            Response::Constant => ("constant", None),
            Response::Instant => ("instant", None),
            Response::Delayed(tau) => ("delayed", Some(tau)),
        };
        println!("{name},{},{},{},{},{response},{},{},{},{},{},{},{one},{two},{mixed},{},{eyes},{:.10},{:.10},{},{low:.6e}",
            cfg.seed,l.diffusion,l.first,l.second,value(lag),l.spin,cfg.floor,
            value(birth),value(double),value(split),arcs.len(),f.intensity(f.mean_phase()),f.coherence(),value(f.strain()));
    }
    Ok(())
}

pub(super) fn limits() -> Result {
    println!("case,order,dt,samples,spin,phase,split,min,tail,old,old_a,old_b,angle_a,angle_b,crest_a,crest_b,contrast_a,contrast_b,joint");
    let base = Setup {
        history: Forward,
        ..Setup::default()
    };
    let mut cases = vec![("reference", base)];
    for order in [16, 24, 32, 40] {
        cases.push(("modes", Setup { order, ..base }));
    }
    for rate in [400, 800] {
        cases.push(("time", Setup { rate, ..base }));
    }
    for samples in [128, 512, 1024] {
        cases.push(("scan", Setup { samples, ..base }));
    }
    for (spin, phase) in [(0., 0.), (-2., 0.37), (1., 1.234), (5., -1.03)] {
        cases.push((
            "frame",
            Setup {
                phase,
                law: Law { spin, ..base.law },
                ..base
            },
        ));
    }
    cases.push((
        "fine",
        Setup {
            order: 64,
            rate: 400,
            samples: 1024,
            ..base
        },
    ));
    for (case, cfg) in cases {
        let mut run = cfg.start()?;
        let mut low = 1_f64;
        let mut tail = 0_f64;
        let mut pieces = Vec::new();
        let mut split = None;
        for k in 0..=240 {
            let t = k as f64 / 20.;
            run.advance(t, &mut pieces)?;
            if t == PARENT {
                pieces.push(run.field.restrict(&parent(&run)?)?);
            }
            if t > PARENT && split.is_none() {
                let arcs = run.arcs()?;
                if arcs.len() == 2 && arcs.iter().all(|a| a.crest().is_some()) {
                    split = Some(t);
                }
            }
            low = low.min(run.field.minimum(512)?);
            for m in (cfg.order - 2)..=cfg.order {
                tail = tail.max(run.field.harmonic(m).unwrap());
            }
        }
        let [a, b] = pair(&run)?;
        let (x, y) = (
            run.field.light(&a, APERTURE)?,
            run.field.light(&b, APERTURE)?,
        );
        let (sa, sb) = (x.contrast()?, y.contrast()?);
        let p = &pieces[0];
        println!("{case},{},{},{},{},{},{},{low:.8e},{tail:.8e},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{sa:.12},{sb:.12},{:.12e}",
            cfg.order,1./cfg.rate as f64,cfg.samples,cfg.law.spin,cfg.phase,value(split),p.total(),p.inside(&a),p.inside(&b),
            run.offset(a.crest().unwrap()),run.offset(b.crest().unwrap()),x.crest,y.crest,-(sa+sb)/2.);
    }
    Ok(())
}
