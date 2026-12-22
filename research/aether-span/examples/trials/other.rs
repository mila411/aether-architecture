use super::*;

fn packet(v: Input) -> String {
    format!("{}~{}", mark(v.trace), mark(v.now))
}

pub fn alone() {
    println!("id,root,dt,at,clear,turn,start,work,pointwise,previous,was_d,was_w,step,site,partner,other_count,peak,other_first,other_site,book,trace,now,d,w,read_d,read_w,truth,decision,drift");
    for (id, base) in [(3, 500), (71, 957)] {
        for (root, sub) in [(8., 1), (8., 2), (8., 4), (16., 2)] {
            let s = holdout()[id].resample(root, 1. / (32 * sub) as f64);
            let mut x = s.paired(s, true, false, false);
            let at = base * sub;
            let mut book = vec![];
            let mut previous = 0;
            let mut before = None;
            for t in 1..=at {
                let e = x.advance();
                if let [a, b] = e[..] {
                    assert_eq!([a.end, b.end], [0, 1]);
                    book.push(packet(a.contact.input));
                    previous = t;
                    before = islands(x.ruler()).shape(a.site, s.root).map(|q| Shape {
                        distance: a.site.abs_diff(b.site) as f64 / s.root,
                        ..q
                    })
                } else {
                    assert!(e.is_empty())
                }
            }
            let start = x.energy();
            let clear = x.clear();
            for turn in [false, true] {
                let mut y = x.clone();
                if turn {
                    y.turn_other();
                }
                let work = y.energy() - start;
                let pointwise = (0..y.eyes()[1].sites.len())
                    .map(|j| (y.eyes()[1].energy_at(j) - x.eyes()[1].energy_at(j)).abs())
                    .fold(0., f64::max);
                assert_eq!(pointwise, 0.);
                let mut first = (-1, -1);
                let mut left = book.clone();
                let mut sample = None;
                let mut fields = None;
                for step in at + 1..=s.steps {
                    let e = y.advance();
                    let other = e.iter().find(|a| a.end == 1);
                    if let Some(b) = other {
                        if first.0 < 0 {
                            first = (step as i32, b.site as i32);
                        }
                    }
                    if let Some(h) = e.iter().find(|a| a.end == 0 && sample.is_none()) {
                        let a = islands(y.eyes()[0]);
                        let b = islands(y.eyes()[1]);
                        assert!(a.count == 1 && !a.tied && a.at == h.site);
                        let target = other.and_then(|tap| {
                            assert!(b.count == 1 && !b.tied && b.at == tap.site);
                            islands(y.ruler()).shape(h.site, s.root).map(|q| Shape {
                                distance: h.site.abs_diff(tap.site) as f64 / s.root,
                                ..q
                            })
                        });
                        let truth = flags(before.zip(target).map(|(p, q)| p.changes(q)));
                        let input = h.contact.input;
                        left.push(packet(input));
                        let fresh = input.now.and_then(Mark::diameter);
                        let drift = y.energy() + y.heat() - x.heat() - start - work;
                        sample = Some(format!(
                            "{step},{},{},{},{}",
                            h.site,
                            other.map_or(-1, |b| b.site as i32),
                            b.count,
                            b.peak
                        ));
                        fields = Some(format!(
                            "{},{},{},{},{},{truth},{},{drift}",
                            left.join("/"),
                            mark(input.trace),
                            mark(input.now),
                            lengths(target),
                            lengths(fresh),
                            input.reply()
                        ));
                    }
                    if sample.is_some() && first.0 >= 0 {
                        break;
                    }
                }
                println!("{id},{root},{},{at},{},{},{start},{work},{pointwise},{previous},{},{},{},{},{}",s.dt,yes(clear),yes(turn),lengths(before),sample.unwrap(),first.0,first.1,fields.unwrap())
            }
        }
    }
}
fn vector(r: &Record, j: usize) -> [f64; 8] {
    std::array::from_fn(|i| {
        let v = r.modes[i / 2].sites[j];
        if i % 2 == 0 {
            v.q
        } else {
            v.p
        }
    })
}
fn delta(a: [f64; 8], b: [f64; 8]) -> f64 {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0., f64::max)
}

struct Experiment {
    kept: &'static str,
    removed: f64,
    record: Record,
}
/// Keep the readers and their kinetic costs fixed. Fork only the passive
/// linear modes, then read each alternative before the next write.
pub fn parts() {
    println!("id,flip,event,previous,from_a,from_b,step,site,kept,removed,reference,scatter,trace,now,decision,peak_delta,q0,p0,q1,p1,q2,p2,q3,p3");
    for id in [3, 71] {
        for flip in [false, true] {
            let s = holdout()[id];
            let mut x = s.paired(s, true, flip, false);
            let mut free = x.bank().clone();
            let mut trials: Vec<Experiment> = vec![];
            let mut k = 0;
            let mut previous = (0, 0, 0);
            for t in 1..=s.steps {
                free.step(s.dt);
                for ex in &mut trials {
                    ex.record.step(s.dt);
                }
                let e = x.advance();
                if e.is_empty() {
                    continue;
                }
                let [a, b] = e[..] else {
                    panic!("lost simultaneous gates")
                };
                k += 1;
                let j = a.site;
                let full = vector(&free, j);
                assert_eq!(a.contact.echo.mark, free.read(j).mark);
                for ex in trials.drain(..) {
                    let r = ex.record.read(j);
                    let v = vector(&ex.record, j);
                    let input = Input {
                        trace: r.mark,
                        now: a.contact.input.now,
                    };
                    let (old, from_a, from_b) = previous;
                    let values = v.map(|x| x.to_string()).join(",");
                    println!("{id},{},{k},{old},{from_a},{from_b},{t},{j},{},{},{},{},{},{},{},{},{values}",yes(flip),ex.kept,ex.removed,r.reference,r.scatter,mark(r.mark),mark(input.now),input.reply(),delta(v,full));
                }
                if a.site != b.site {
                    for (kept, keep_a, keep_b) in [
                        ("both", true, true),
                        ("own", true, false),
                        ("other", false, true),
                        ("older", false, false),
                    ] {
                        let mut record = x.bank().clone();
                        for (site, keep) in [(a.site, keep_a), (b.site, keep_b)] {
                            if !keep {
                                for i in 0..4 {
                                    record.modes[i].sites[site].p = free.modes[i].sites[site].p;
                                }
                            }
                        }
                        let removed = x.bank().energy() - record.energy();
                        let expected = if keep_a { 0. } else { a.contact.paid }
                            + if keep_b { 0. } else { b.contact.paid };
                        assert!((removed - expected).abs() < 1e-12);
                        trials.push(Experiment {
                            kept,
                            removed,
                            record,
                        });
                    }
                }
                previous = (t, a.site, b.site);
                free = x.bank().clone();
            }
        }
    }
}

/// Continue through time 40 so that the laboratory can compare later
/// returns. The first observer never gets the step or a presence bit.
pub fn later() {
    println!("id,root,dt,at,turn,clear,margin_eye,margin_rule,order,step,end,site,a_count,b_count,a_peak,b_peak,now,trace,decision,drift");
    for (id, base) in [(3, 500), (3, 510), (71, 957), (71, 949)] {
        for (root, sub) in [(8., 1), (8., 2), (8., 4), (16., 2)] {
            let s = holdout()[id].resample(root, 1. / (32 * sub) as f64);
            let mut seed = s.paired(s, true, false, false);
            let at = base * sub;
            for _ in 0..at {
                seed.advance();
            }
            let before = seed.energy();
            for turn in [false, true] {
                let mut z = seed.clone();
                if turn {
                    z.turn_other()
                }
                assert_eq!(z.energy(), before);
                let clear = yes(z.clear());
                let b = std::f64::consts::PI - z.eyes()[1].peak();
                let r = std::f64::consts::PI - z.ruler().peak();
                let mut count = [0, 0];
                for t in at + 1..=1280 * sub {
                    for hit in z.advance() {
                        let j = hit.end;
                        count[j] += 1;
                        let [a, v] = z.eyes().map(islands);
                        let residual = z.energy() + z.heat() - before - seed.heat();
                        let input = hit.contact.input;
                        println!("{id},{root},{},{at},{},{clear},{b},{r},{},{t},{j},{},{},{},{},{},{},{},{},{residual}",s.dt,yes(turn),count[j],hit.site,a.count,v.count,a.peak,v.peak,mark(input.now),mark(input.trace),input.reply());
                    }
                }
            }
        }
    }
}

/// The horizontal cross sections in the observatory. Recompute the two
/// complete worlds. No body is drawn from a peak inside the original well.
pub fn scene() {
    let shape = |l: &Line| {
        let z = islands(l);
        let (lo, hi) = if z.count == 1 {
            (z.left, z.right)
        } else {
            (-1., -1.)
        };
        format!(
            "{},{lo:.7},{hi:.7},{:.7},{}",
            z.count,
            z.peak,
            if z.tied { -1 } else { z.at as i32 }
        )
    };
    println!("id,turn,step,clear,r_n,r_left,r_right,r_peak,r_at,a_n,a_left,a_right,a_peak,a_at,b_n,b_left,b_right,b_peak,b_at,gate_a,gate_b,input,decision");
    for (id, at) in [(71, 957), (3, 510)] {
        let s = holdout()[id];
        for turn in [false, true] {
            let mut x = s.paired(s, true, false, false);
            let mut hits: Vec<aether_span::shared::Impact> = vec![];
            for t in 0..=1280 {
                if t == at && turn {
                    x.turn_other();
                }
                let mut gates = [-1, -1];
                let (mut sample, mut reply) = ("_".to_owned(), "??".to_owned());
                for v in hits.drain(..) {
                    gates[v.end] = v.site as i32;
                    if v.end == 0 {
                        sample = packet(v.contact.input);
                        reply = v.contact.input.reply()
                    }
                }
                let [a, b] = x.eyes();
                println!(
                    "{id},{},{t},{},{},{},{},{},{},{sample},{reply}",
                    yes(turn),
                    yes(t < 1280 && x.clear()),
                    shape(x.ruler()),
                    shape(a),
                    shape(b),
                    gates[0],
                    gates[1]
                );
                if t < 1280 {
                    hits = x.advance();
                }
            }
        }
    }
}
