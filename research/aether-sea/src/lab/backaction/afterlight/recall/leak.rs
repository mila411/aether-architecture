//! Follow the first leakage all the way to a working (or silent) clock.
//! The first crossing is diagnostic. It does not actuate either device.
use super::*;

fn trial(sea: &Medium, name: &str, width: f64, threshold: f64) -> Result {
    let law = sea.law();
    let mut scene = named(name)?;
    scene.material.rounding = width;
    let mut crossing = None;
    let clock = Clock {
        threshold,
        ..Clock::default()
    };
    let r = world::launch(sea.clone(), scene, clock, |k, r, _| {
        if r.track.projected > scene.material.yield_energy {
            crossing.get_or_insert(k);
        }
    })?;
    let earliest = crossing.map(|k| k + law.cells / 3 - 1);
    let cause = match (r.wake, earliest) {
        (None, _) => "asleep",
        (Some(_), None) => "no_crossing",
        (Some(k), Some(start)) if k < start => "precursor",
        _ => "unresolved",
    };
    let e = r.bench.eye();
    println!("{name},{},{},{width},{threshold},{},{},{},{},{},{},{cause},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.5e},{}",
        law.cells,law.rate,mark(r.track.first),mark(r.front),mark(crossing),mark(earliest),mark(r.wake),mark(r.finish),
        e.status().name(),e.sealed(),r.track.projected,r.track.emitted,r.received,e.stored(),r.track.err.max(r.err),
        tape(e.tape()));
    Ok(())
}

pub(super) fn survey() -> Result {
    println!("case,n,rate,width,threshold,source,front,crossing,earliest,wake,finish,cause,status,bins,projection,emitted,received,stored,error,{RECORD}");
    for (n, lag) in GRIDS {
        let law = hosts::mesh(n, lag);
        let sea = world::quiet(law)?;
        for name in ["dark", "cue", "equal", "separate", "alone", "opposite"] {
            if law != Law::default() && !matches!(name, "dark" | "cue" | "equal") {
                continue;
            }
            for width in [0., 0.0001, 0.001, 0.01, 0.1] {
                for threshold in [1e-6, 1e-9, 1e-12] {
                    trial(&sea, name, width, threshold)?;
                }
            }
        }
    }
    Ok(())
}
