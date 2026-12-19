//! Two clocks on opposite sides of an actual process boundary. No lab
//! time, material constants or sensor locations are in the saved sea.
use super::exchange::{levels, Pair};
use super::{law, num, Check, FLOW};
use crate::lab::{radar, tank};
use aether_sea::{
    tide::{self, Aperture, Outcome, Plan},
    Axes, Sea, Shear,
};
use std::{env, fs::File, io::Read};

fn watch(span: f64, seed: u64) -> Plan {
    Plan {
        aperture: Aperture::Single,
        seed,
        ..Plan::new(2, span, 1. / Pair::default().ticks as f64)
    }
}

pub(super) fn launch(out: &str, impulse: f64) -> Check {
    let w = Pair {
        amplitude: impulse,
        ..Pair::default()
    }
    .sea()?;
    tank::publish(&w, out)
}

fn load(path: &str, mode: &str) -> Check<Sea> {
    let axes = match mode {
        "joint" => Axes::All,
        "split" => Axes::Split,
        _ => return Err("expected joint or split".into()),
    };
    let law = law(Shear { axes, ..FLOW });
    let n = Pair::default().n;
    let mut data = Vec::new();
    File::open(path)?
        .take((n * n * law.sample_bytes()) as u64 + 1)
        .read_to_end(&mut data)?;
    Ok(Sea::thaw([n, n], 36. / n as f64, law, &data)?)
}

// Sample both outgoing edges at their origin. The measurement uses
// the current depletion, regardless of earlier locations or identities.
pub(super) fn inspect(path: &str, mode: &str) -> Check {
    let w = load(path, mode)?;
    let [nx, ny] = w.shape();
    let mut groups = [Vec::new(), Vec::new()];
    let cut = 0.5 / w.law().depth;
    for y in 0..ny {
        for x in 0..nx {
            let idx = usize::from(w.at(x, y).unwrap().hollow() > cut);
            groups[idx].extend(w.optical_relaxation(x, y).unwrap());
        }
    }
    let budget = w.budget();
    eprintln!(
        "holes={}  energy={:.10e}  shear={:.10e}  peak_strain={:.10e}",
        w.patches().len(),
        budget.energy,
        budget.shear,
        budget.peak_strain
    );
    println!("mode,origin,edges,min_tau_w,median_tau_w,max_tau_w");
    for (name, mut v) in ["outside", "core"].into_iter().zip(groups) {
        v.sort_by(f64::total_cmp);
        let len = v.len();
        let mid = (!v.is_empty()).then(|| 0.5 * (v[len / 2] + v[(len - 1) / 2]));
        println!(
            "{mode},{name},{len},{},{},{}",
            num(v.first().copied()),
            num(mid),
            num(v.last().copied())
        );
    }
    Ok(())
}

pub(super) fn sail(path: &str, out: &str, span: f64, mode: &str, seed: u64) -> Check {
    let start = load(path, mode)?;
    let run = tide::distributed(&start, watch(span, seed), &env::current_exe()?)?;
    tank::save(&run.sea, out)?;
    let q = run.logs.iter().map(|a| a.heat).sum::<f64>();
    let e = start.budget().energy;
    let end = run.sea.budget();
    eprintln!(
        "heat={q:.10e}  shear={:.10e}  balance={:.10e}",
        end.shear,
        end.energy + q - e
    );
    for (name, log) in ["A", "B"].into_iter().zip(&run.logs) {
        let peak = num(levels(&log.readings)[1]);
        eprintln!(
            "{name}  steps={}  lost={}  signed_peak_tilt={peak}",
            log.bulk, log.lost
        );
    }
    radar::dump(&run.logs[0].readings, &run.logs[1].readings, true);
    Ok(())
}

fn report(case: &str, w: &Sea, p: Plan, out: &Outcome, prior: Option<&Outcome>) -> Check {
    let equal = if let Some(other) = prior {
        if other.sea.freeze() != out.sea.freeze() || other.logs != out.logs {
            return Err("transport delay changed the medium".into());
        }
        "true"
    } else {
        ""
    };
    let cores = out.sea.patches();
    let a = &out.logs[0];
    let b = &out.logs[1];
    let first = levels(&a.readings).map(num).join(",");
    let second = levels(&b.readings).map(num).join(",");
    let start = w.budget();
    let end = out.sea.budget();
    let heat = a.heat + b.heat;
    let error = (end.energy + heat - start.energy) / start.energy;
    println!(
        "{case},{:?},{},{:.10e},{},{},{},{},{equal},{},{},{},{},{},{},{first},\
         {second},{:.9e},{heat:.9e},{error:.9e}",
        w.law().shear.unwrap().axes,
        p.seed,
        p.max_step,
        p.delay,
        a.bulk,
        b.bulk,
        a.gap.max(b.gap),
        cores.len(),
        num(cores.first().map(|m| m.centre[0])),
        a.lost,
        b.lost,
        a.readings.len(),
        b.readings.len(),
        end.shear
    );
    Ok(())
}

pub(super) fn peers() -> Check {
    println!(
        "case,axes,seed,max_step,delay,steps_a,steps_b,gap,delay_equal,count,x,\
         lost_a,lost_b,samples_a,samples_b,light_a,tilt_a,turns_a,light_b,tilt_b,\
         turns_b,shear,heat,error"
    );
    let p = watch(16., 211);
    let exe = env::current_exe()?;
    let initial = Pair::default().sea()?.freeze();
    for axes in [Axes::All, Axes::Split] {
        let n = Pair::default().n;
        let w = Sea::thaw(
            [n; 2],
            36. / n as f64,
            law(Shear { axes, ..FLOW }),
            &initial,
        )?;
        let baseline = tide::distributed(&w, p, &exe)?;
        report("base", &w, p, &baseline, None)?;
        let late = Plan { delay: true, ..p };
        let trial = tide::distributed(&w, late, &exe)?;
        report("delayed", &w, late, &trial, Some(&baseline))?;
        let fine = Plan {
            max_step: p.max_step * 0.5,
            ..p
        };
        report("fine", &w, fine, &tide::distributed(&w, fine, &exe)?, None)?;
    }
    Ok(())
}

// Let the original dial reader recover for more than two rotations.
// A later peak at the source is also tested with the receiver absent.
pub(super) fn echo() -> Check {
    use aether_sea::chronometer;
    println!(
        "axes,amplitude,partner,span,steps_a,steps_b,tilt_a,turns_a,tilt_b,\
         turns_b,emission,reception,return,complete"
    );
    let p = watch(32., 211);
    let exe = env::current_exe()?;
    for axes in [Axes::All, Axes::Split] {
        for (amplitude, b) in [(1e-5, true), (0.05, true), (0.05, false)] {
            let w = Pair {
                material: Shear { axes, ..FLOW },
                amplitude,
                b,
                ..Pair::default()
            }
            .sea()?;
            let run = tide::distributed(&w, p, &exe)?;
            let (first, second) = (&run.logs[0], &run.logs[1]);
            if first.lost
                || second.lost
                || first.readings.is_empty()
                || second.readings.is_empty() == b
            {
                return Err("lost or unexpected dial".into());
            }
            let a = levels(&first.readings);
            let other = levels(&second.readings);
            let marks = chronometer::read_tilt(&first.readings, &second.readings)?;
            println!(
                "{axes:?},{amplitude},{b},{},{},{},{},{},{},{},{},{},{},{}",
                p.span,
                first.bulk,
                second.bulk,
                num(a[1]),
                num(a[2]),
                num(other[1]),
                num(other[2]),
                num(marks.emission.map(|m| m.turn)),
                num(marks.reception.map(|m| m.turn)),
                num(marks.reflection.map(|m| m.turn)),
                marks.complete().is_some()
            );
        }
    }
    Ok(())
}
