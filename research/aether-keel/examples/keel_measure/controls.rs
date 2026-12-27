//! Controls for the assumptions retained by the one-launch experiment.
use super::{f, flag, table, Fallible, Path};
use aether_keel::{
    bench::{launch, stroke, Circuit, Route},
    mechanics::Stop,
};
use aether_toll::{
    instrument::{cavity, twins, Probe, ROUND, WRITE},
    orbit::Orbit,
};

fn weld(dir: &Path) -> Fallible {
    let mut w = table(
        dir,
        "weld",
        "case,n,reduced,speed,initial_e,work,seat,center_v,light,spread,unequal,energy_error",
    )?;
    for n in [64, 128, 256, 512, 1024, 2048, 4096] {
        let mut prior = Vec::new();
        for a in [true, false] {
            let (spec, mut p, _) = twins(a);
            let mut law = spec.law;
            // Same physical seat and die now carried as a rigid unit.
            let hammer = 1. / 48.;
            let base = 1. / 16. + 1. / 8.;
            law.mass = hammer * base / (hammer + base);
            let solver = law.contact()?;
            p.v *= ((1. / 64.) / law.mass).sqrt();
            let start = p;
            let (mut loss, mut heat, mut power, mut spread) = (0., 0., 0., 0.);
            let mut tape = vec![];
            let h = 1. / n as f64;
            for _ in 0..n / 64 {
                let s = solver.advance(p, [-8., 0.], h)?;
                p = s.after;
                tape.push(s.out.map(f64::to_bits));
                power += h * (s.out[0] * s.out[0] + s.out[1] * s.out[1]);
                spread += s.spread.iter().sum::<f64>();
                loss += s.die.map_or(0., |x| x.energy);
                heat += s.seat.map_or(0., |x| x.energy);
            }
            assert!(p.x == 0. && p.v == 0.);
            if a {
                prior.clone_from(&tape)
            }
            let diff = prior.iter().zip(tape).filter(|(x, y)| **x != *y).count();
            let de = law.energy(start) + 1. - loss - heat - power - spread;
            row!(w;if a{"toward"}else{"away"},n,f(law.mass),f(start.v),f(law.energy(start)),f(loss),f(heat),f(0.),f(power),f(spread),diff,f(de));
        }
    }
    w.finish()
}

fn shifts(dir: &Path) -> Fallible {
    let mut w=table(dir,"translation","l,mode,change,sent,cost,status,first,first_work,arrival,reflected,blows,clear,energy_error,momentum_error")?;
    for l in [111, 112] {
        for mode in ["position", "energy", "price"] {
            for u in [-0.5, -0.25, -0.125, -0.0625, 0., 0.0625, 0.125, 0.25, 0.5] {
                let mut r = stroke(l as f64 / 64.);
                if mode == "position" {
                    r.rig.center += u;
                    r.rig.die.x += u;
                    r.end.x += u;
                } else {
                    r.rig.drift = u;
                    r.rig.die.v = u;
                    r.end.v = u;
                }
                let m = r.rig.law.hammer;
                if mode == "price" {
                    let a = r.c + u;
                    let price = 0.8496;
                    r.energy = r.c * (2. * price) / (a + (a * a + 2. * price / m).sqrt());
                }
                let p = r.energy / r.c;
                let cost = r.energy + p * (r.rig.drift + p / (2. * m));
                match launch(r, Route::Free, 1.5) {
                    Ok(x) => {
                        let first = x.record.events(Stop::Die).next().ok_or("missing blow")?;
                        let a = x.after;
                        let clear = a.rig.seated()
                            && a.rig.gap() > 0.
                            && a.rig.die.v > a.rig.drift
                            && a.rig.drift > a.end.v;
                        row!(w;l,mode,f(u),f(r.energy),f(x.send.cost),"ok",f(first.at),f(first.loss),f(x.inbound+x.outbound),f(x.reflected.energy),x.record.events(Stop::Die).count(),flag(clear),f(x.residual),f(x.momentum_error));
                    }
                    Err(e) => {
                        row!(w;l,mode,f(u),f(r.energy),f(cost),e,"NA","NA","NA","NA","NA","NA","NA","NA")
                    }
                }
            }
        }
    }
    w.finish()
}

fn orbit(dir: &Path) -> Fallible {
    let mut w=table(dir,"orbit","kind,lap,status,time,period,incident,next,span,seat_v,mirror_v,landed,blows,work,heat,ports,mechanical,energy_error,momentum_error")?;
    let (mut toll, _) = Orbit::prepare(cavity(), 2048, "++", WRITE)?;
    let energy = toll.energy();
    for i in 1..=32 {
        let (report, next) = toll.query(Probe::new(0., 0.25, 0.))?;
        let end = next.ok_or("lost Toll control")?;
        assert!(report.locked() && end.trace() == toll.trace());
        row!(w;"toll",i,"ok",f(i as f64*ROUND),f(ROUND),f(toll.energy()),f(end.energy()),f(2.),f(0.),f(0.),1,0,f(0.),f(0.),f(0.),f(0.),f(toll.energy()-end.energy()),"NA");
        toll = end;
    }
    for name in ["near", "remote", "short", "long"] {
        let mut r = stroke(match name {
            "short" => 111. / 64.,
            "long" => 112. / 64.,
            _ => 8.,
        });
        if matches!(name, "near" | "remote") {
            r.energy = energy;
            r.rig.law.side = 0.5;
            if name == "remote" {
                r.rig.die.x = 4096.
            }
        }
        let (mut state, tx) = Circuit::start(r)?;
        let (mut time, mut spent) = (0., 0.);
        for i in 1..=32 {
            let before = state.section().energy;
            let lap = match state.lap() {
                Ok(x) => x,
                Err(e) => {
                    row!(w;name,i,e,"NA","NA",f(before),"NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA");
                    break;
                }
            };
            state = lap.next;
            time += lap.record.duration;
            spent += lap.record.energy_out();
            let now = state.section();
            row!(w;name,i,"ok",f(time),f(lap.record.duration),f(before),f(now.energy),f(now.length()),f(now.rig.pedestal().v),
                f(now.end.v),flag(lap.seated_on_arrival),lap.record.events(Stop::Die).count(),
                f(lap.record.events(Stop::Die).map(|i|i.loss).sum()),
                f(lap.record.events(Stop::Seat).map(|i|i.loss).sum()),
                f(lap.record.mean_out+lap.record.spread),f(now.energy_in_bodies()),
                f(tx.cost-state.energy()-spent),f(state.momentum()));
        }
    }
    w.finish()
}

/// Intervene only between laps. Use each original outgoing state,
/// then change the distance to the die independently of the optical span.
/// An isolated change of position leaves both budgets unchanged here.
fn crossed(dir: &Path) -> Fallible {
    use aether_keel::bench::Lap;
    let mut w = table(dir, "crossed", "mode,source,die,span,gap,total,p,incident,back,turn,period,blows,work,incoming_v,next,energy_error,momentum_error")?;
    let first = |l| -> Fallible<_> { Ok(Circuit::start(stroke(l as f64 / 64.))?.0.lap()?.next) };
    let states = [first(111)?, first(112)?];
    let solve = |i: usize, j: usize, span: f64| -> Fallible<(Circuit, Lap)> {
        let mut s = states[i].section();
        if i != j {
            s.rig.die.x = s.rig.hammer().x + states[j].section().rig.gap();
        }
        if span != s.length() {
            s.end.x = s.rig.hammer().x - span;
        }
        let start = Circuit::from_section(s)?;
        assert_eq!(start.energy(), states[i].energy());
        assert_eq!(start.momentum(), states[i].momentum());
        Ok((start, start.lap()?))
    };
    let mut record = |mode: &str, i, j, span| -> Fallible {
        let (start, lap) = solve(i, j, span)?;
        let road = start.section();
        let hits = lap.record.events(Stop::Die);
        let after = lap.next.section();
        let speed = lap.hammer_on_arrival.v;
        row!(w;mode,111+i,111+j,f(road.length()),f(road.rig.gap()),f(start.energy()),f(start.momentum()),
             f(road.energy),f(lap.back.energy),f(lap.turn),f(lap.record.duration),
             lap.record.events(Stop::Die).count(),f(hits.map(|x|x.loss).sum()),f(speed),f(after.energy),f(lap.residual),f(lap.momentum_error));
        Ok(())
    };
    for (i, state) in states.iter().enumerate() {
        for j in 0..2 {
            record("cross", i, j, state.section().length())?;
        }
    }

    // Can a different mirror position on the missed trajectory reproduce
    // one final reading of the actual short hit? Search the two channels
    // separately. The original time and energy never enter the evolution.
    let target = states[0].lap()?;
    for mode in ["energy", "time"] {
        let error = |x| -> Fallible<f64> {
            let (_, lap) = solve(1, 1, x)?;
            assert!(lap.record.events(Stop::Die).next().is_none());
            Ok(if mode == "energy" {
                target.next.section().energy - lap.next.section().energy
            } else {
                lap.record.duration - target.record.duration
            })
        };
        let mut lo = states[0].section().length() - 1. / 64.;
        let mut hi = states[1].section().length();
        assert!(error(lo)? < 0. && error(hi)? > 0.);
        for _ in 0..64 {
            let mid = (lo + hi) * 0.5;
            if mid == lo || mid == hi {
                break;
            }
            if error(mid)? < 0. {
                lo = mid
            } else {
                hi = mid
            }
        }
        assert!(error(hi)?.abs() < 1e-13);
        record(mode, 1, 1, hi)?;
    }
    w.finish()
}

pub fn run(dir: &Path) -> Fallible {
    crossed(dir)?;
    weld(dir)?;
    shifts(dir)?;
    orbit(dir)
}
