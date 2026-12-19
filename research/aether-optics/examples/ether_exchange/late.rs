//! Laboratory controls for the later record. Keep the same two local
//! listening windows even when a planned operation is omitted. Neither
//! vote depends on the past. Compare like signs in the two worlds.
use super::experiment::{prepare, separate};
use super::medium::{Mesh, FAR};
use super::trace::{Trace, LEN};
use super::world::{seeds, Pair, Past, Verdict, LAMPS};
use super::Result;

fn record(p: &Past, early: bool, late: [bool; 2]) -> Result<[Pair; 2]> {
    let mut first = LAMPS;
    if !early {
        for lamp in &mut first {
            lamp.angle = 0.;
        }
    }
    let plus: Verdict = &|_: &Trace| Ok(true);
    let report = std::array::from_fn(|k| {
        let mut lamp = LAMPS[k];
        lamp.alarm = 2.5;
        if !late[k] {
            lamp.angle = 0.;
        }
        (plus, lamp)
    });
    let run = p.travel(first, Some(report))?;
    if run.audit.pre_tilt != 0. || run.audit.dark != 0. {
        return Err("old light seen early");
    }
    Ok([run.first, run.report.ok_or("missing later record")?])
}

fn rms(a: &Trace, b: &Trace) -> f64 {
    (a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>() / LEN as f64).sqrt()
}

pub fn run(small: bool) -> Result {
    let m = if small {
        Mesh::sheet(81, 8)
    } else {
        Mesh::sheet(193, 12)
    };
    let dark = m.grow(&seeds(FAR))?;
    let none = prepare(m, &dark, FAR, 0., 0.)?;
    let [live, plane, strip, outside] = separate(m, &dark, &none, FAR, true)?;
    let [free, _, _, direct] = separate(m, &dark, &none, FAR, false)?;
    let free_none = prepare(
        free.mesh,
        &dark.copy_with(free.mesh, |_, s| s)?,
        FAR,
        0.,
        0.,
    )?;
    println!("n,ticks,state,probe,a_first,b_first,a_second,b_second,a_dark,b_dark,a_lit,b_lit");
    for (probe, early, late) in [
        ("both", true, [true, true]),
        ("listen", true, [false, false]),
        ("wait", false, [true, true]),
        ("from_a", true, [true, false]),
        ("quiet", false, [false, false]),
    ] {
        let blank = record(&none, early, late)?;
        let zero = [0.; LEN];
        for (state, sample) in [
            ("live", &live),
            ("plane", &plane),
            ("strip", &strip),
            ("outside", &outside),
            ("direct", &direct),
            ("free", &free),
        ] {
            if !matches!(probe, "both" | "listen") && state != "live" {
                continue;
            }
            let control = if state == "free" {
                record(&free_none, early, late)?
            } else {
                blank
            };
            let trial = record(sample, early, late)?;
            let delta = |window: usize, k: usize| rms(&trial[window][k], &control[window][k]);
            println!("{},{},{state},{probe},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                m.n,m.ticks,delta(0,0),delta(0,1),delta(1,0),delta(1,1),
                rms(&control[1][0],&zero),rms(&control[1][1],&zero),rms(&trial[1][0],&zero),rms(&trial[1][1],&zero));
        }
    }
    Ok(())
}
