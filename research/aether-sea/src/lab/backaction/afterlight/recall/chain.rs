//! All the possible prompting light now comes from the earlier dark test.
use super::*;

fn trial(test: &str, law: Law, f: f64, length: usize) -> Result {
    let mut input = Scene::dark();
    input.gap = 0.25;
    input.material.turns = [2., 2.125];
    let mut a = named("alone")?;
    a.material.turns = [f, f];
    let mut transmission = 1. / 6.;
    match test {
        "no_old" => a.first = 0.,
        "closed" => transmission = 0.,
        "unison" => input.material.turns[1] = 2.,
        "later" => {
            input.prefix += 0.75;
            a.prefix += 0.75;
        }
        "scan" | "refine" => (),
        _ => return Err("unknown wiring"),
    }
    let delay = length * law.rate / 48;
    let lamp = Lamp {
        material: input.material,
        initial: input.guide(law.rate)?,
        transmission,
        length: delay,
    };
    let r = world::observe(
        world::quiet(law)?,
        a,
        Clock::default(),
        Some(lamp),
        |_, _, _| {},
    )?;
    let b = &r.bench;
    let e = b.eye();
    let c = b.upstream().ok_or("missing lamp")?;
    if r.first_delivery
        != r.relay
            .first
            .filter(|_| transmission > 0.)
            .map(|k| k + delay)
        || r.track
            .first
            .is_some_and(|k| r.first_delivery.is_none_or(|j| k < j))
    {
        return Err("signal outside the guide cone");
    }
    if (r.track.incident - r.delivered - a.first).abs() > 1e-11
        || (r.relay.emitted - r.escaped - r.delivered - b.in_flight() / UNIT).abs() > 1e-10
    {
        return Err("guide energy lost");
    }
    println!("{test},{},{},{f},{length},{delay},{},{},{},{},{},{},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.5e},{}",
        law.cells,law.rate,mark(r.relay.first),mark(r.first_delivery),mark(r.track.first),mark(r.front),mark(r.wake),mark(r.finish),
        e.status().name(),e.sealed(),c.energy(),r.relay.heat(),r.relay.emitted,r.escaped,b.in_flight()/UNIT,r.delivered,a.first,b.body().energy(),r.track.heat(),r.track.emitted,r.track.emitted-r.delivered,
        b.sea().budget().light,r.received,e.stored(),r.err.max(r.track.err).max(r.relay.err),tape(e.tape()));
    Ok(())
}

pub(super) fn survey() -> Result {
    println!("test,n,rate,f,length,delay,c_emit,arrival,a_emit,front,wake,finish,status,bins,c_bound,c_heat,from_c,escaped,travelling,delivered,a_input,a_bound,a_heat,from_a,excess,flying,received,stored,error,{RECORD}");
    for f in [3., 3.5, 3.75, 4., 4.125, 4.25, 4.5, 5.] {
        for length in 2..=14 {
            trial("scan", Law::default(), f, length)?;
            if matches!(f, 4. | 4.125) {
                for (n, lag) in GRIDS {
                    let law = hosts::mesh(n, lag);
                    if law != Law::default() {
                        trial("refine", law, f, length)?;
                    }
                }
                if matches!(length, 6 | 12) {
                    for test in ["no_old", "closed", "unison", "later"] {
                        trial(test, Law::default(), f, length)?;
                    }
                }
            }
        }
    }
    Ok(())
}
