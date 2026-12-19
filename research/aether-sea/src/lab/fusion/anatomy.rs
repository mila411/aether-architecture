//! External questions about lifetimes, intervention and material descent.
//! Every calculation here is downstream of the trajectory.
use super::*;

pub(super) const TIMES: [f64; 8] = [8.75, 9.5, FUSED, 11.5, 12., 14., 16., 18.];

fn turning(run: &Run) -> (usize, usize) {
    let field = run.field();
    let n = 2 * run.cfg.scan;
    let dx = TAU / n as f64;
    let mut count = 0;
    let mut below = 0;
    let mut up = field.gradient(run.axis() - dx) > 0.;
    for i in 0..n {
        let x = run.axis() + dx * i as f64;
        let next = field.gradient(x) > 0.;
        if up && !next {
            count += 1;
            if field.intensity(x) < 1e-8 {
                below += 1;
            }
        }
        up = next;
    }
    (count, below)
}

// A connected component with two peaks is explicitly unresolved. Also
// check the maxima of the density without applying an optical threshold.
pub(super) fn scan() -> Result {
    println!("case,code,order,dt,tau,damping,second,gate,birth,first_pair,bridge,one_peak,one_eye,second_peak,second_pair,first_gap,one_records,raw_extra,dim_extra");
    let base = Setup::default();
    let set = |tau, damping| Setup {
        response: Relaxation { time: tau, damping },
        ..base
    };
    let law = |response, second| Setup {
        law: Law {
            response,
            second,
            ..base.law
        },
        ..base
    };
    let mut trials = vec![];
    for code in ALL {
        trials.push(("base", code, base, GATE));
    }
    for code in ["00", "+-"] {
        for z in [0., 0.025, 0.075, 0.1, 0.2, 0.5, 1.] {
            trials.push(("damping", code, set(1., z), GATE));
        }
        for tau in [0.5, 0.75, 1.25, 1.5, 2.] {
            trials.push(("time", code, set(tau, 0.05), GATE));
        }
        for (case, setting) in [
            ("instant", law(Response::Instant, -16.)),
            ("delay", law(Response::Delayed(8.), -16.)),
            ("pull", law(Response::Constant, 0.)),
            ("fine", base.fine()),
        ] {
            trials.push((case, code, setting, GATE));
        }
    }
    for gate in [1.15, 1.5, 2., 2.75, 3., 3.5, 4.] {
        trials.push(("gate", "+-", base, gate));
    }
    for (case, code, cfg, gate) in trials {
        let mut run = cfg.start(code)?;
        let (mut birth, mut pair, mut bridge, mut single, mut one, mut double, mut again) =
            (None, None, None, None, None, None, None);
        let (mut dark, mut singles, mut extra, mut tails) = (0, 0, 0, 0);
        for i in 80..=400 {
            let t = i as f64 / 20.;
            run.to(t)?;
            let arcs = run.arcs(gate)?;
            let is_one = arcs.len() == 1 && arcs[0].crest().is_some();
            let is_pair = arcs.len() == 2 && arcs.iter().all(|x| x.crest().is_some());
            let (peaks, faint) = turning(&run);
            if peaks > 2 {
                extra += 1;
                if peaks - faint <= 2 {
                    tails += 1;
                }
            }
            if pair.is_none() {
                if is_one {
                    birth.get_or_insert(t);
                }
                if is_pair {
                    pair = Some(t);
                }
                continue;
            }
            // Ignore a possible early transient until the beams have
            // finished. A dark or bridged frame alone cannot count.
            if t <= LAST || again.is_some() {
                continue;
            }
            if arcs.is_empty() {
                dark += 1;
            }
            if arcs.len() == 1 && arcs[0].peaks().len() >= 2 && single.is_none() {
                bridge.get_or_insert(t);
            }
            if peaks == 1 {
                single.get_or_insert(t);
                if is_one {
                    one.get_or_insert(t);
                    singles += 1;
                }
            }
            if single.is_some() && peaks >= 2 {
                double.get_or_insert(t);
            }
            if one.is_some() && is_pair && peaks == 2 {
                again = Some(t);
            }
        }
        println!("{case},{code},{},{},{},{},{},{gate},{},{},{},{},{},{},{},{dark},{singles},{extra},{tails}",
            cfg.order,1./cfg.rate as f64,cfg.response.time,cfg.response.damping,cfg.law.second,
            opt(birth),opt(pair),opt(bridge),opt(single),opt(one),opt(double),opt(again));
    }
    Ok(())
}

pub(super) fn transport() -> Result {
    use crate::lab::rank::MassArc;
    println!(
        "code,t,place,total,from_a,from_b,outside,share_a,share_b,parent_a,parent_b,whole_error,marked,ordered_a,ordered_b"
    );
    for code in ALL {
        for marked in [7.25, TIMES[0]] {
            let mut run = Setup::default().start(code)?;
            run.to(marked)?;
            let [a, b]: [_; 2] = run
                .arcs(GATE)?
                .try_into()
                .map_err(|_| "two source regions required")?;
            let spin = run.cfg.law.spin;
            let sources = [&a, &b].map(|arc| MassArc::at(run.field(), arc, spin * marked));
            let mut shift = 0.;
            let mut tag = [
                run.field().restrict(&a)?,
                run.field().restrict(&b)?,
                run.field().whole(),
            ];
            for t in [
                9., 9.5, 10., 10.45, FUSED, 11., 11.25, 11.5, 12., 14., 16., 18., 20., 24., 32.,
                48., 64.,
            ] {
                shift += run.advance(t, &mut tag)?;
                let arcs = run.arcs(GATE)?;
                let mut sums = [0.; 6];
                let show = |place: &str, [p, x, y, z, ra, rb]: [f64; 6]| -> Result {
                    if !(p > 0.
                        && x >= -1e-9
                        && y >= -1e-9
                        && x + y <= p + 1e-9
                        && ra >= -1e-9
                        && rb >= -1e-9
                        && ra + rb <= p + 1e-9)
                    {
                        return Err("invalid mixture");
                    }
                    println!("{code},{t},{place},{p:.12},{x:.12},{y:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.4e},{marked},{:.12},{:.12}",
                    p-x-y,x/p,y/p,tag[0].total(),tag[1].total(),(z-p).abs(),ra/p,rb/p);
                    Ok(())
                };
                for (i, a) in arcs.iter().enumerate() {
                    let place = match (arcs.len(), a.crest(), i) {
                        (1, None, _) => "bridge",
                        (1, Some(_), _) => "fused",
                        (2, Some(_), 0) => "a",
                        (2, Some(_), 1) => "b",
                        _ => return Err("ambiguous transport"),
                    };
                    let target = MassArc::at(run.field(), a, spin * t + shift);
                    let amounts = [
                        run.field().inside(a),
                        tag[0].inside(a),
                        tag[1].inside(a),
                        tag[2].inside(a),
                        sources[0].overlap(target),
                        sources[1].overlap(target),
                    ];
                    for (sum, x) in sums.iter_mut().zip(amounts) {
                        *sum += x;
                    }
                    show(place, amounts)?;
                }
                show(
                    "dim",
                    [
                        1. - sums[0],
                        tag[0].total() - sums[1],
                        tag[1].total() - sums[2],
                        1. - sums[3],
                        tag[0].total() - sums[4],
                        tag[1].total() - sums[5],
                    ],
                )?;
            }
        }
    }
    Ok(())
}

pub(super) fn check() -> Result {
    println!("case,code,order,dt,spin,t,peaks,zones,low,tail,crest_a,contrast_a,crest_b,contrast_b,beam_a,leak_a,beam_b,leak_b");
    let base = Setup::default();
    for (name, cfg) in [
        ("standard", base),
        ("fine", base.fine()),
        ("half_step", Setup { rate: 400, ..base }),
        (
            "rotated",
            Setup {
                law: Law {
                    spin: -2.4,
                    ..base.law
                },
                phase: 0.78,
                ..base
            },
        ),
        (
            "stationary",
            Setup {
                law: Law {
                    spin: 0.,
                    ..base.law
                },
                ..base
            },
        ),
    ] {
        for code in ["00", "+-", "-+", "++", "--"] {
            let mut run = cfg.start(code)?;
            let mut low = 1_f64;
            let mut tail = 0_f64;
            for k in 0..=360 {
                let t = k as f64 / 20.;
                // Inspect beam selectivity one integration step before a kick.
                if t == FIRST || t == LAST {
                    run.to(t - 1. / cfg.rate as f64)?;
                } else {
                    run.to(t)?;
                }
                let f = run.field();
                low = low.min(f.minimum(1024)?);
                tail = tail.max(f.harmonic(cfg.order).unwrap());
                if !TIMES.contains(&t) && ![FIRST, LAST, 16.55].contains(&t) {
                    continue;
                }
                let arcs = run.arcs(GATE)?;
                let lights = run.eyes()?;
                let beam_sample = |i: usize| -> Result<String> {
                    let x = arcs[i].crest().ok_or("missing pre-pulse peak")? - run.axis();
                    let sign = if i == 0 { -1. } else { 1. };
                    Ok(format!(
                        "{:.11},{:.11}",
                        beam(x - sign * AIM),
                        beam(x + sign * AIM)
                    ))
                };
                let beam_data = if t == FIRST || t == LAST {
                    format!("{},{}", beam_sample(0)?, beam_sample(1)?)
                } else {
                    ",,,".into()
                };
                let read = |i: usize| -> Result<String> {
                    if let Some(l) = lights.get(i) {
                        Ok(format!("{:.12},{:.12}", l.crest, l.contrast()?))
                    } else {
                        Ok(",".into())
                    }
                };
                println!(
                    "{name},{code},{},{},{},{},{},{},{low:.6e},{tail:.6e},{},{},{beam_data}",
                    cfg.order,
                    1. / cfg.rate as f64,
                    cfg.law.spin,
                    run.time(),
                    run.shape().peaks,
                    arcs.len(),
                    read(0)?,
                    read(1)?
                );
            }
        }
    }
    Ok(())
}

fn intervene(lit: &Run, blank: &Run, how: &str) -> Result<Run> {
    let mut copy = lit.clone();
    let mut z = lit.field().moments();
    let mut qp = lit.system.state();
    match how {
        "intact" => {}
        "no_rate" => qp[1] = blank.system.state()[1],
        "quiet_spring" => qp = blank.system.state(),
        "quiet_spectrum" => z = blank.field().moments(),
        "quiet_both" => return Ok(blank.clone()),
        "mirror" | "even" => {
            let axis = lit.field().mean_phase();
            for (i, v) in z.iter_mut().enumerate().skip(1) {
                let (s, c) = (i as f64 * axis).sin_cos();
                let a = c * v[0] + s * v[1];
                let b = if how == "mirror" {
                    s * v[0] - c * v[1]
                } else {
                    0.
                };
                *v = [c * a - s * b, s * a + c * b];
            }
        }
        _ => return Err("unknown intervention"),
    }
    copy.replace(&z, qp)?;
    Ok(copy)
}

pub(super) fn cuts() -> Result {
    println!("code,cut,t,place,q,p,early,crest,late,contrast");
    let mut blank = Setup::default().start("00")?;
    blank.to(FUSED)?;
    for code in ALL {
        let mut lit = Setup::default().start(code)?;
        lit.to(FUSED)?;
        for how in [
            "intact",
            "quiet_spring",
            "no_rate",
            "quiet_spectrum",
            "quiet_both",
            "even",
            "mirror",
        ] {
            let mut run = intervene(&lit, &blank, how)?;
            for t in [FUSED, 11.5, 12., 14., 16., 18.] {
                run.to(t)?;
                let [q, p] = run.system.state();
                let lights = run.eyes()?;
                if lights.is_empty() {
                    return Err("cut lost optical signal");
                }
                for (i, l) in lights.iter().enumerate() {
                    let place = if lights.len() == 1 {
                        "fused"
                    } else if i == 0 {
                        "a"
                    } else {
                        "b"
                    };
                    println!(
                        "{code},{how},{t},{place},{q:.12},{p:.12},{:.12},{:.12},{:.12},{:.12}",
                        l.early,
                        l.crest,
                        l.late,
                        l.contrast()?
                    );
                }
            }
        }
    }
    Ok(())
}

// A camera can see the same three numbers when the stored motion differs.
// Compare naturally produced strains first. The stopped and reversed
// states below are interventions made by the laboratory, outside the law.
pub(super) fn futures() -> Result {
    println!(
        "code,setting,order,t,q0,p0,early0,crest0,late0,zones,visible_peaks,q,p,crest_a,crest_b"
    );
    let base = Setup::default();
    for cfg in [base, base.fine()] {
        let mut dark = cfg.start("00")?;
        dark.to(FUSED)?;
        for code in ["00", "+-", "++", "--"] {
            let mut lit = cfg.start(code)?;
            lit.to(FUSED)?;
            let [q, p] = lit.system.state();
            for (setting, [q0, p0]) in [
                ("intact", [q, p]),
                ("dark", dark.system.state()),
                ("stop", [q, 0.]),
                ("reverse", [q, -p]),
                ("relaxed", [lit.field().coherence().powi(2), 0.]),
            ] {
                let mut run = lit.clone();
                // The relaxed preparation can generate a steep initial
                // velocity. Halve every continuation step, even for the
                // unmodified control. The joint snapshots stay identical.
                run.tick *= 2;
                run.cfg.rate *= 2;
                run.replace(&lit.field().moments(), [q0, p0])?;
                let [l]: [Light; 1] = run.eyes()?.try_into().map_err(|_| "one eye required")?;
                for i in 213..=320 {
                    let t = i as f64 / 20.;
                    run.to(t)?;
                    let [now, speed] = run.system.state();
                    let zones = run.arcs(GATE)?;
                    let count = zones.iter().map(|a| a.peaks().len()).sum::<usize>();
                    let eyes = run.eyes()?;
                    println!("{code},{setting},{},{t},{q0:.15},{p0:.15},{:.15},{:.15},{:.15},{},{count},{now:.12},{speed:.12},{},{}",
                        cfg.order,l.early,l.crest,l.late,zones.len(),
                        opt(eyes.first().map(|x|x.crest)),opt(eyes.get(1).map(|x|x.crest)));
                }
            }
        }
    }
    Ok(())
}

// Count disjoint runs of resolved single eyes after the initial pair.
// Records are censored at t=64. Do not turn a long transient into a claim
// of sustained periodic behavior, or a dim numerical ripple into a person.
pub(super) fn episodes() -> Result {
    struct Episode {
        start: f64,
        stop: f64,
        count: usize,
        raw: usize,
        lo: f64,
        hi: f64,
        next: Option<f64>,
    }
    println!(
        "code,damping,order,episode,first,last,samples,raw_one,min_peak,max_peak,next_pair,end"
    );
    for code in ["00", "+-"] {
        let base = Setup::default();
        for zeta in [0.025, 0.05, 0.055, 0.06, 0.065, 0.07, 0.075, 0.1] {
            for cfg in [base, base.fine()] {
                let mut run = Setup {
                    response: Relaxation {
                        damping: zeta,
                        ..cfg.response
                    },
                    ..cfg
                }
                .start(code)?;
                let mut spans: Vec<Episode> = Vec::new();
                let mut single = false;
                run.to(TIMES[0])?;
                if run.eyes()?.len() != 2 {
                    return Err("expected an earlier pair");
                }
                for i in 176..=1280 {
                    let t = i as f64 / 20.;
                    run.to(t)?;
                    let arcs = run.arcs(GATE)?;
                    if arcs.len() == 2 && arcs.iter().all(|a| a.crest().is_some()) {
                        if let Some(row) = spans.last_mut() {
                            row.next.get_or_insert(t);
                        }
                    }
                    let peak = if arcs.len() == 1 {
                        arcs[0].crest()
                    } else {
                        None
                    };
                    if let Some(x) = peak {
                        let h = run.field().intensity(x);
                        if !single {
                            spans.push(Episode {
                                start: t,
                                stop: t,
                                count: 0,
                                raw: 0,
                                lo: h,
                                hi: h,
                                next: None,
                            });
                        }
                        let row = spans.last_mut().unwrap();
                        row.stop = t;
                        row.count += 1;
                        row.raw += usize::from(turning(&run).0 == 1);
                        row.lo = row.lo.min(h);
                        row.hi = row.hi.max(h);
                    }
                    single = peak.is_some();
                }
                if spans.is_empty() {
                    println!("{code},{zeta},{},0,,,0,0,,,,64", cfg.order);
                }
                for (
                    i,
                    Episode {
                        start,
                        stop,
                        count,
                        raw,
                        lo,
                        hi,
                        next,
                    },
                ) in spans.iter().enumerate()
                {
                    println!(
                        "{code},{zeta},{},{},{start},{stop},{count},{raw},{lo:.11},{hi:.11},{},64",
                        cfg.order,
                        i + 1,
                        opt(*next)
                    );
                }
            }
        }
    }
    Ok(())
}
