//! Light below the isolated lifting threshold. Each repeated illumination is paid.
use super::{save, Path, Result, GRIDS};
use aether_toll::{
    contact::Motion,
    instrument::{cavity, prepare, Probe, WORDS, WRITE},
    lab::run,
    loopback::{End, Mount},
    orbit::Orbit,
};
use std::fmt::Write;

pub fn gather(dir: &Path) -> Result<()> {
    let mut out=String::from("n,history,lap,paid,peak,peak_speed,signal,detected,die,locked,old,new,delta,tail,contrast,slack,escaped,loss,residual\n");
    let mut tap = String::from(
        "n,history,end,amp,phase,cost,motion,change,detected,die,peak_speed,difference\n",
    );
    let q = Probe::new(0.375, 0.25, 1. / 32.);
    for n in GRIDS {
        let h = 1. / n as f64;
        for w in WORDS {
            let (mut orbit, _) = Orbit::prepare(cavity(), n, w, WRITE)?;
            let initial = orbit.clone();
            let mut circuit = cavity().make(n)?;
            let [a, b] = prepare(w, WRITE)?;
            for j in 0..4 * n {
                let t = j as f64 * h;
                circuit.step(a.at(t) + b.at(t))?;
            }
            for lap in 1..=32 {
                let (s, next) = orbit.query(q)?;
                let next = next.ok_or("weak probe failed to return")?;
                let mut max = 0_f64;
                let mut signal = 0_f64;
                let mut contrast = 0_f64;
                for j in 0..4 * n {
                    let a = q.light(0).at(j as f64 * h);
                    let e = circuit.step(a)?;
                    let diff = a + e.step.out[0];
                    assert_eq!(e.incident[1], orbit.trace()[j]);
                    assert_eq!(-e.step.out[1], next.trace()[j]);
                    max = max.max(diff.abs());
                    signal += h * diff * diff;
                    contrast += h * (next.trace()[j] - initial.trace()[j]).powi(2);
                }
                assert_eq!(circuit.motion(), Motion::default());
                let live = circuit.energy_in_flight().iter().sum::<f64>();
                let still = next.trace().iter().copied().fold(0., f64::max);
                writeln!(out,"{n},{w},{lap},{:.12},{:.12e},{max:.12},{signal:.12e},{},{},{},{:.12},{live:.12},{:.12e},{still:.12},{contrast:.12e},{:.12},{:.12},{:.12e},{:.5e}",
                    s.incident,s.peak,max>1./1024.,s.strikes.len(),s.locked(),orbit.energy(),s.difference,s.slack,s.escaping,s.loss,
                    orbit.energy()+s.incident-live-s.loss-s.escaping)?;
                orbit = next;
            }
        }
    }
    for n in [256, 2048] {
        for word in WORDS {
            let [a, b] = prepare(word, WRITE)?;
            for (tag, end) in [("fixed", End::Clamp), ("drain", End::DUMP)] {
                for phase in [0.125, 0.375, 0.625, 0.875] {
                    for amp in [
                        0.,
                        1. / 64.,
                        30. / 1024.,
                        31. / 1024.,
                        32. / 1024.,
                        33. / 1024.,
                        34. / 1024.,
                        1. / 16.,
                        0.125,
                    ] {
                        let p = Probe::new(phase, 0.25, amp);
                        let (mut high, mut change, mut peak) = (0_f64, 0_f64, 0_f64);
                        let r = run(
                            Mount { end, ..cavity() },
                            n,
                            12.,
                            &[a, b, p.light(2)],
                            |t, s| {
                                if t >= 8. {
                                    let u = s.incident[0] + s.step.out[0];
                                    high = high.max(u.abs());
                                    peak = peak.max(s.step.peak);
                                    change += u * u / n as f64;
                                }
                            },
                        )?;
                        writeln!(tap,"{n},{word},{tag},{amp},{phase},{:.12},{peak:.10e},{},{},{},{high:.10},{change:.10e}",
                            0.25*amp*amp,change>0.,high>1./1024.,r.strikes.iter().filter(|e|e.time>=8.).count())?;
                    }
                }
            }
        }
    }
    save(dir, "touch", tap)?;
    save(dir, "wear", out)?;
    let mut window = String::from(
        "n,history,prior,phase,cost,speed,visible,changed,detected,contact,residual,edges,intervals\n",
    );
    for n in GRIDS {
        for w in WORDS {
            let (mut o, _) = Orbit::prepare(cavity(), n, w, WRITE)?;
            for i in 0..=32 {
                for phase in [0.375, 0.625] {
                    let p = Probe::new(phase, 0.25, 1. / 32.);
                    let (t, _) = o.query(p)?;
                    let mut high = 0_f64;
                    // One physical question may give several separate indications.
                    // Record half-open intervals outside the cavity and the receiver.
                    let mut intervals: Vec<std::ops::Range<usize>> = vec![];
                    let mut energy = 0.;
                    let mut x = Motion::default();
                    let c = cavity().law.contact()?;
                    for (j, &side) in o.trace().iter().enumerate() {
                        let a = p.light(0).at(j as f64 / n as f64);
                        let step = c.advance(x, [a, side], 1. / n as f64)?;
                        x = step.after;
                        let u = (a + step.out[0]).abs();
                        high = high.max(u);
                        if u > 1. / 1024. {
                            if let Some(last) = intervals.last_mut().filter(|l| l.end == j) {
                                last.end += 1;
                            } else {
                                intervals.push(j..j + 1);
                            }
                        }
                        energy += a * a / n as f64;
                    }
                    let mut direct = 0_f64;
                    if [0, 1, 13, 14, 32].contains(&i) {
                        aether_toll::instrument::touch(n, w, i, phase, |s| {
                            direct = direct.max((s.sent + s.back).abs());
                            Ok(())
                        })?;
                        assert_eq!(direct, high);
                    }
                    let ticks = intervals.iter().map(|r| r.len()).sum::<usize>();
                    let times = if intervals.is_empty() {
                        "-".to_owned()
                    } else {
                        intervals
                            .iter()
                            .map(|r| format!("{}-{}", r.start, r.end))
                            .collect::<Vec<_>>()
                            .join("_")
                    };
                    writeln!(
                        window,
                        "{n},{w},{i},{phase},{energy:.12},{high:.12},{ticks},{:.12e},{},{},{:.5e},{},{times}",
                        t.difference,
                        ticks > 0,
                        t.strikes.len(),
                        o.energy() + energy - t.escaping - t.loss - t.next,
                        intervals.len()
                    )?;
                }
                o = o.query(q)?.1.unwrap();
            }
        }
    }
    save(dir, "shift", window)
}
