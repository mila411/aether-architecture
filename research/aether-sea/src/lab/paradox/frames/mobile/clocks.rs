//! Keep identical distributions of endpoint rates. Only change which
//! end gets the faster clock. No common duration is used to drive, stop
//! or read the trial. Even with a common initial section, the next pair
//! may cease to exist.
use super::{marks, num, Check, Dials, Order, Probe, Run, Trial, COLUMNS};
use aether_sea::strand::Strand;

struct History {
    observer: Probe,
    events: usize,
    right: usize,
    stalled: bool,
    age_gap: f64,
    max_age: f64,
    momentum_error: f64,
}

fn observe(
    t: Trial,
    sign: f64,
    rates: &[[f64; 2]],
    mut capture: impl FnMut(&Strand, usize, f64, bool),
) -> Check<History> {
    let lengths = t.lengths();
    let mut ring = t.prepare(sign, &lengths)?;
    ring.set_clock_rates(rates)?;
    let initial = ring.momentum();
    let mut observer = t.probe(&ring, lengths[0])?;
    let mut run = Run::new(ring, t.order);
    let mut age = vec![0.; t.n];
    let mut age_gap = 0_f64;
    let mut events = 0;
    while observer.turns < t.stop && !run.blocked() {
        capture(run.ring(), events, observer.turns, false);
        if events >= 1_500_000 {
            return Err("insufficient exposure before contact limit".into());
        }
        let e = run.advance()?;
        events += 1;
        let (i, j) = (e.edge, (e.edge + 1) % t.n);
        age[i] += e.elapsed[0];
        age[j] += e.elapsed[1];
        age_gap = age_gap.max((age[i] - age[j]).abs());
        // Fixed aperture. No reconstruction of the time at that location.
        observer.see(e, 0.)?;
    }
    capture(run.ring(), events, observer.turns, true);
    let right = (0..t.n)
        .filter(|&i| run.ring().next_edge(i) == Some(i))
        .count();
    let stalled = run.blocked();
    if stalled && ((right != 0 && right != t.n) || (0..t.n).any(|i| run.ring().ready(i))) {
        return Err("worklist and local choices disagree".into());
    }
    Ok(History {
        observer,
        events,
        right,
        stalled,
        age_gap,
        max_age: age.into_iter().fold(0., f64::max),
        momentum_error: run.ring().momentum() - initial,
    })
}

fn units(t: Trial, pattern: &str, bias: f64) -> Vec<[f64; 2]> {
    (0..t.n)
        .map(|i| {
            let d = if (pattern == "alternating" && i % 2 == 1)
                || (pattern == "halves" && i >= t.n / 2)
            {
                -bias
            } else {
                bias
            };
            [1. - d, 1. + d]
        })
        .collect()
}

fn trial(t: Trial, pattern: &str, bias: f64) -> Check {
    let rates = units(t, pattern, bias);
    let closure = rates.iter().map(|[x, y]| y.ln() - x.ln()).sum::<f64>();
    // At any cut both endpoint ages divided by their respective
    // rates lie between the same two consecutive bond dates. Around
    // a uniformly biased ring this bounds EVERY local age.
    let ceiling = (pattern == "aligned" && bias != 0.)
        .then(|| (1. - bias * bias) / (2. * bias.abs() * t.ticks as f64));
    let a = observe(t, 1., &rates, |_, _, _, _| {})?;
    let b = observe(t, -1., &rates, |_, _, _, _| {})?;
    if let Some(bound) = ceiling {
        if a.max_age.max(b.max_age) > bound * (1. + 1e-9) {
            return Err("clock bound violated".into());
        }
    }
    let d = Dials {
        a: a.observer.log.trace,
        b: b.observer.log.trace,
    };
    let schedule = t
        .schedule
        .map_or_else(|| "even".to_owned(), |s| s.to_string());
    let order = match t.order {
        Order::Front => "front",
        Order::Back => "back",
        Order::Any(_) => "shuffled",
    };
    println!("{pattern},{bias},{},{},{},{},{schedule},{order},{closure:.10e},{},{},{},{},{},{:.10e},{:.10e},{:.10e},{:.10e},{},{:.10e},{}",
        t.n, t.ticks, t.wind, t.stop, a.stalled, b.stalled, a.events, b.events, a.right, a.observer.turns,
        b.observer.turns, a.age_gap, a.max_age, num(ceiling), a.momentum_error, marks(&d));
    Ok(())
}

pub(in crate::lab::paradox::frames) fn experiment() -> Check {
    println!("pattern,bias,n,ticks,wind,window,schedule,order,log_ratio,stalled_plus,stalled_minus,events_plus,events_minus,waiting_right,turns_plus,turns_minus,max_age_gap,max_age,age_bound,momentum_error,{COLUMNS}");
    let base = Trial {
        ticks: 64,
        ..Trial::default()
    };
    for bias in [0., 0.002, 0.0002, 0.00002] {
        trial(base, "alternating", bias)?;
        for order in [Order::Front, Order::Back, Order::Any(37)] {
            trial(Trial { order, ..base }, "aligned", bias)?;
        }
        trial(Trial { wind: 0., ..base }, "aligned", bias)?;
        trial(Trial { wind: -0.4, ..base }, "aligned", bias)?;
        trial(
            Trial {
                schedule: None,
                ..base
            },
            "aligned",
            bias,
        )?;
        if bias != 0. {
            trial(base, "aligned", -bias)?;
            trial(base, "halves", bias)?;
            trial(Trial { wind: 0., ..base }, "aligned", -bias)?;
            trial(Trial { n: 16, ..base }, "aligned", bias)?;

            trial(
                Trial {
                    schedule: Some(37),
                    ..base
                },
                "aligned",
                bias,
            )?;
            trial(Trial { ticks: 128, ..base }, "aligned", bias)?;
        }
    }
    // Stay after the normal two-turn window to check for delayed stalls.
    trial(Trial { stop: 64., ..base }, "aligned", 0.00002)
}

// A cut is taken after a fixed number of *commits*, including the
// possibly shorter final piece. No clock is read to schedule a cut.
pub(in crate::lab::paradox::frames) fn waits() -> Check {
    println!("pattern,bias,schedule,events,turn,right,ready,final,choices");
    let base = Trial {
        ticks: 64,
        ..Trial::default()
    };
    for (pattern, bias, schedule) in [
        ("aligned", 0.0002, Some(211)),
        ("alternating", 0.0002, Some(211)),
        ("halves", 0.0002, Some(211)),
        ("aligned", -0.0002, Some(211)),
        ("aligned", 0.002, Some(211)),
        ("aligned", 0.00002, Some(211)),
        ("aligned", 0.0002, None),
    ] {
        let (step, stop) = if bias == 0.002 {
            (64, 2.)
        } else if bias == 0.00002 {
            (4096, 64.)
        } else {
            (512, 2.)
        };
        let t = Trial {
            schedule,
            stop,
            ..base
        };
        let seed = if schedule.is_some() { "211" } else { "even" };
        observe(
            t,
            1.,
            &units(t, pattern, bias),
            |ring, events, turn, last| {
                if !last && events % step != 0 {
                    return;
                }
                let choices = (0..t.n)
                    .map(|i| {
                        if ring.next_edge(i) == Some(i) {
                            'R'
                        } else {
                            'L'
                        }
                    })
                    .collect::<String>();
                let right = choices.matches('R').count();
                let ready = (0..t.n).filter(|&i| ring.ready(i)).count();
                println!(
                    "{pattern},{bias},{seed},{events},{turn:.10e},{right},{ready},{last},{choices}"
                );
            },
        )?;
    }
    Ok(())
}
