use super::{
    number,
    probes::{PHASES, SELECTED},
    save, Path, Result, GRIDS,
};
use aether_toll::{
    contact::{Material, Motion},
    instrument::{cavity, prepare, Probe, WORDS, WRITE},
    lab::run,
    loopback::{End, Mount},
    observer::{Arrest, Light},
    orbit::{Lap, Orbit},
};
use std::fmt::Write;

fn histories(dir: &Path) -> Result<()> {
    let mut table=String::from("n,side,gain,history,source,written,hit,seat,at_four,speed,road,slack,seen_again,late_peak,front,difference,final,residual\n");
    let mut shapes = String::from("case,t,drive,incident,back,x,v\n");
    for n in [256, 2048] {
        for g in [0.375, 0.5, 0.625, 0.75, 1.] {
            let spec = Mount {
                law: Material {
                    side: g,
                    ..Material::default()
                },
                ..cavity()
            };
            for gain in [0., 0.375, WRITE, 0.46875, 0.484375, 0.5, 0.625] {
                for word in ["++", "-+", "--", "+-"] {
                    let mut peak = 0_f64;
                    let mut near = 0_f64;
                    let mut diff = 0_f64;
                    let mut guard = f64::INFINITY;
                    let mut tape = Vec::with_capacity(n * 4);
                    let r = run(spec, n, 16., &prepare(word, gain)?, |t, s| {
                        if t < 4. {
                            tape.push(-s.step.out[1]);
                        } else {
                            let previous = tape[(t * n as f64) as usize % (n * 4)];
                            peak = peak.max(s.step.after.x);
                            diff = diff.max((s.incident[1] - previous).abs());
                            guard = guard.min(spec.law.preload - 2. * g * previous);
                            near = near.max(s.step.out[0].abs());
                        }
                        if n == 2048
                            && g == 0.5
                            && gain == WRITE
                            && t < 1.25
                            && (t * n as f64 + 1.) % 8. == 0.
                        {
                            writeln!(
                                shapes,
                                "{word},{:.10},{:.8},{:.9},{:.9},{:.9},{:.9}",
                                t + 1. / n as f64,
                                s.incident[0],
                                -s.step.out[1],
                                s.step.out[0],
                                s.step.after.x,
                                s.step.after.v
                            )
                            .unwrap();
                        }
                    })?;
                    let (x, stored) = r.before_return.unwrap();
                    let early = r.strikes.iter().filter(|e| e.time < 4.).count();
                    writeln!(table,"{n},{g},{gain},{word},{:.12},{early},{},{},{:.12},{:.12},{stored:.12},{guard:.12},{},{peak:.12},{near:.12},{diff:.12},{:.12},{:.6e}",
                        r.book.input,number(r.strikes.first().filter(|e|e.time<4.).map(|e|e.time)),number(r.seats.first().map(|e|e.time)),x.x,x.v,r.strikes.len()-early,r.live(),r.residual())?;
                }
            }
        }
    }
    save(dir, "histories", table)?;
    save(dir, "orbit", shapes)
}

fn answers(dir: &Path) -> Result<()> {
    let mut table=String::from("n,history,probe,phase,span,amplitude,written,old,query,peak,count,hit,energy,out,loss,next,difference,slack,stable,again,again_slack,edges,again_edges,error\n");
    let mut traces = String::from("history,phase,t,drive,side,return,x,v,die\n");
    for n in GRIDS {
        for word in WORDS {
            let (orbit, first) = Orbit::prepare(cavity(), n, word, WRITE)?;
            assert_eq!(first, usize::from(word == "++"));
            assert!(orbit.slack() > 0.);
            let selected = SELECTED
                .into_iter()
                .enumerate()
                .map(|(i, q)| (format!("map{i}"), q));
            let fixed = PHASES
                .into_iter()
                .enumerate()
                .map(|(i, p)| (format!("delay{i}"), Probe::fixed(p)));
            for (name, q) in selected.chain(fixed) {
                let (a, changed) = orbit.query(q)?;
                let (b, _) = changed.ok_or("moved across the section")?.query(q)?;
                let [l, r] = prepare(word, WRITE)?;
                let mut eye = Arrest::default();
                let mut reads = [0; 2];
                let mut pulse = 0.;
                let t = run(
                    cavity(),
                    n,
                    16.,
                    &[l, r, q.light(2), q.light(3)],
                    |time, s| {
                        if time >= 8. {
                            let signal = Light {
                                sent: s.incident[0],
                                back: s.step.out[0],
                            };
                            if eye.read(signal).unwrap() {
                                reads[usize::from(time >= 12.)] += 1;
                            }
                            if n == 2048 && name.starts_with("delay") && time < 9.75 {
                                pulse += s.step.die.map_or(0., |e| e.energy);
                                if (time * n as f64 + 1.) % 16. == 0. {
                                    writeln!(
                                        traces,
                                        "{word},{},{:.8},{:.8},{:.9},{:.9},{:.9},{:.9},{pulse:.10}",
                                        q.phase,
                                        time + 1. / n as f64 - 8.,
                                        s.incident[0],
                                        s.incident[1],
                                        s.step.out[0],
                                        s.step.after.x,
                                        s.step.after.v
                                    )
                                    .unwrap();
                                    pulse = 0.;
                                }
                            }
                        }
                    },
                )?;
                assert_eq!(t.strikes.len(), first + a.strikes.len() + b.strikes.len());
                let actual: Vec<_> = t.strikes.iter().skip(first).map(|s| s.time).collect();
                let expected: Vec<_> = a
                    .strikes
                    .iter()
                    .map(|s| s.time + 8.)
                    .chain(b.strikes.iter().map(|s| s.time + 12.))
                    .collect();
                let err = actual
                    .iter()
                    .zip(expected)
                    .map(|(x, y)| (x - y).abs())
                    .fold(0., f64::max);
                writeln!(table,"{n},{word},{name},{},{},{},{first},{:.12},{:.12},{:.12},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{:.12},{},{},{err:.4e}",
                    q.phase,q.span,q.amplitude,orbit.energy(),a.incident,a.peak,a.strikes.len(),number(a.strikes.first().map(|s|s.time)),a.strikes.iter().map(|x|x.energy).sum::<f64>(),a.escaping,a.loss,a.next,a.difference,
                    a.slack,a.locked(),b.strikes.len(),b.slack,reads[0],reads[1])?;
            }
        }
    }
    save(dir, "answers", table)?;
    save(dir, "readout", traces)
}

fn leakage(dir: &Path) -> Result<()> {
    let mut table = String::from(
        "n,history,end,lap,phase,original,road,expected,blows,hit,slack,rest,residual\n",
    );
    for n in [256, 2048] {
        for (w, phase) in [("++", 0.25), ("-+", 21. / 32.)] {
            let [a, b] = prepare(w, WRITE)?;
            let (orb, _) = Orbit::prepare(cavity(), n, w, WRITE)?;
            for d in [0, 1, 3, 15, 31, 63, 127] {
                let end = if d == 0 {
                    End::Clamp
                } else {
                    End::Load(d as f64)
                };
                let coef = if d == 0 {
                    1.
                } else {
                    (d as f64 - 1.) / (d as f64 + 1.)
                };
                let spec = Mount { end, ..cavity() };
                for lap in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] {
                    let t0 = 4. * lap as f64;
                    let p = Probe::fixed(phase);
                    let mut energy = 0.;
                    let mut min = f64::INFINITY;
                    let mut last = Motion::default();
                    let r = run(spec, n, t0 + 4., &[a, b, p.light(lap)], |t, s| {
                        if t < t0 {
                            last = s.step.after;
                        } else {
                            energy += s.incident[1] * s.incident[1] / n as f64;
                            min = min.min(spec.law.preload - 2. * spec.law.side * s.incident[1]);
                        }
                    })?;
                    let expected = orb.energy() * coef.powi(2 * lap as i32);
                    assert!((energy - expected).abs() < 1e-10);
                    let blows: Vec<_> = r.strikes.iter().filter(|e| e.time >= t0).collect();
                    let label = if d == 0 {
                        "clamp".into()
                    } else {
                        d.to_string()
                    };
                    writeln!(table,"{n},{w},{label},{lap},{phase},{:.12},{energy:.12},{expected:.12},{},{},{min:.10},{},{:.5e}",orb.energy(),blows.len(),number(blows.first().map(|t|t.time-t0)),last==Motion::default(),r.residual())?;
                }
            }
        }
    }
    save(dir, "leak", table)
}
pub fn gather(dir: &Path) -> Result<()> {
    histories(dir)?;
    answers(dir)?;
    leakage(dir)?;
    questions(dir)?;
    challenge(dir)
}

fn score(l: &Lap, m: Material) -> f64 {
    if let Some(x) = l.strikes.first() {
        x.energy
    } else {
        m.energy(Motion { x: l.peak, v: 0. }) - m.lift()
    }
}

pub fn search(dir: &Path) -> Result<()> {
    let mut table = String::from("phase,span,amplitude,rule,stable,hit,miss,cold,slack,margin\n");
    let mut choices = [None; 8];
    let spec = cavity();
    let o = WORDS.map(|s| Orbit::prepare(spec, 256, s, WRITE).unwrap().0);
    for span in [0.125, 0.25, 0.375, 0.5] {
        for j in 0..=32 {
            let phase = j as f64 / 32.;
            for k in 8..=80 {
                let amplitude = k as f64 / 128.;
                let q = Probe::new(phase, span, amplitude);
                let mut margin = f64::INFINITY;
                let mut slack = f64::INFINITY;
                let mut scores = [0.; 3];
                let mut rule = 0;
                let mut stable = true;
                for (i, s) in o.iter().enumerate() {
                    let (l, _) = s.query(q)?;
                    scores[i] = score(&l, spec.law);
                    margin = margin.min(scores[i].abs());
                    slack = slack.min(l.slack);
                    if !l.strikes.is_empty() {
                        rule |= 1 << i;
                    }
                    stable &= l.locked() && l.strikes.len() <= 1;
                }
                if stable && choices[rule].is_none_or(|(score, _)| margin > score) {
                    choices[rule] = Some((margin, q));
                }
                writeln!(table,"{phase},{span},{amplitude},{rule},{stable},{:.10},{:.10},{:.10},{slack:.10},{margin:.10}",scores[0],scores[1],scores[2])?;
            }
        }
    }
    for (best, q) in choices.into_iter().zip(SELECTED) {
        assert_eq!(best.map(|x| x.1), Some(q));
    }
    save(dir, "selection", table)
}
fn questions(dir: &Path) -> Result<()> {
    let mut table=String::from("n,history,end,phase_a,phase_b,alone_a,alone_b,first,second,second_time,second_energy,rest,road,quiet,edges,after,slack,live,residual\n");
    for n in [256, 2048] {
        for (tag, end) in [("fixed", End::Clamp), ("drain", End::DUMP)] {
            let spec = Mount { end, ..cavity() };
            for word in ["++", "-+", "--", "empty"] {
                let [x, y] = if word == "empty" {
                    prepare("--", 0.)?
                } else {
                    prepare(word, WRITE)?
                };
                for aa in PHASES {
                    let a = Probe::fixed(aa).light(2);
                    for bb in PHASES {
                        let b = Probe::fixed(bb).light(3);
                        let count = |query| -> Result<usize> {
                            let r = run(spec, n, 16., &[x, y, query], |_, _| {})?;
                            Ok(r.strikes.iter().filter(|e| e.time >= 8.).count())
                        };
                        let mut prior = Motion::default();
                        let mut side = 0.;
                        let mut guard = f64::INFINITY;
                        let mut eye = Arrest::default();
                        let mut edges = 0;
                        let mut after = 0_f64;
                        let mut quiet = 0.;
                        let r = run(spec, n, 20., &[x, y, a, b], |t, s| {
                            if t < 12. {
                                prior = s.step.after;
                                if t >= 8. && prior != Motion::default() {
                                    quiet = t + 1. / n as f64;
                                }
                            } else if t < 16. {
                                side += s.incident[1].powi(2) / n as f64;
                                if eye
                                    .read(Light {
                                        sent: s.incident[0],
                                        back: s.step.out[0],
                                    })
                                    .unwrap()
                                {
                                    edges += 1;
                                }
                            } else {
                                guard = guard
                                    .min(spec.law.preload - 2. * spec.law.side * s.incident[1]);
                                after = after.max(s.step.peak);
                            }
                        })?;
                        let first = r
                            .strikes
                            .iter()
                            .filter(|v| (8.0..12.).contains(&v.time))
                            .count();
                        let second: Vec<_> = r
                            .strikes
                            .iter()
                            .filter(|v| (12.0..16.).contains(&v.time))
                            .collect();
                        writeln!(table,"{n},{word},{tag},{aa},{bb},{},{},{first},{},{},{:.12},{},{side:.12},{:.12},{edges},{after:.12},{guard:.12},{:.12},{:.6e}",
                            count(a)?,count(b)?,second.len(),number(second.first().map(|v|v.time)),second.iter().map(|v|v.energy).sum::<f64>(),
                            prior==Motion::default(),12.-quiet,r.live(),r.residual())?;
                    }
                }
            }
        }
    }
    save(dir, "questions", table)
}

// The same power profile with a moving sign boundary. Include cases outside
// the three prepared histories so a working query can have a false meaning.
fn challenge(dir: &Path) -> Result<()> {
    let mut table = String::from(
        "n,switch,history,source,peak,hit,energy,slack,late,phase_a,phase_b,front,error\n",
    );
    for n in [256, 2048] {
        for j in 0..=64 {
            let split = j as f64 / 256.;
            let mut drive = vec![];
            if j > 0 {
                drive.push(aether_toll::lab::Pulse::new(0., split, -WRITE));
            }
            if j < 64 {
                drive.push(aether_toll::lab::Pulse::new(split, 0.25 - split, WRITE));
            }
            let mut peak = 0_f64;
            let mut slack = f64::INFINITY;
            let mut front = 0_f64;
            let mut e = 0.;
            let base = run(cavity(), n, 8., &drive, |t, s| {
                if t < 4. {
                    peak = peak.max(s.step.peak);
                } else {
                    slack = slack.min(0.125 - s.incident[1]);
                    front = front.max(s.step.out[0].abs());
                    e += s.incident[1].powi(2) / n as f64;
                }
            })?;
            let prior = base.strikes.iter().filter(|e| e.time < 4.).count();
            let mut read = [0, 0];
            for (index, phase) in [PHASES[1], PHASES[3]].into_iter().enumerate() {
                let mut lamps = drive.clone();
                lamps.push(Probe::fixed(phase).light(2));
                let t = run(cavity(), n, 12., &lamps, |_, _| {})?;
                read[index] = t.strikes.iter().filter(|e| e.time >= 8.).count();
            }
            let name = match j {
                0 => "++",
                32 => "-+",
                64 => "--",
                _ => "other",
            };
            writeln!(table,"{n},{split},{name},{:.12},{peak:.12},{prior},{e:.12},{slack:.12},{},{},{},{front:.12},{:.5e}",
                base.book.input,base.strikes.len()-prior,read[0],read[1],base.residual())?;
        }
    }
    save(dir, "challenge", table)
}
