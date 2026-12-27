use super::{f, flag, table, val, Fallible, Path};
use aether_keel::{
    bench::{launch, stroke, Road, Route, Voyage},
    fixtures::{termination, WEAK},
    mechanics::{Body, Stop},
    ray::ping,
    survey::reach,
};

const ROUTES: [&str; 6] = [
    "free",
    "scheduled",
    "ghost",
    "clamped",
    "absorbed",
    "diverted",
];
fn clear(x: Road) -> bool {
    x.rig.seated() && x.rig.gap() > 0. && x.rig.die.v >= x.rig.drift && x.end.v <= x.rig.drift
}

fn lengths(dir: &Path, name: &str, energy: f64) -> Fallible {
    let mut w=table(dir,name,"route,l,length,outbound,inbound,arrival,turn_x,hammer_x,mirror_x,separation,gap,drift,die_speed,extension,sent,price,return_energy,escaped,clamp_p,arrival_j,blows,first,first_work,first_seat,second,second_work,reach,margin,critical,heat,emitted,final_energy,final_gap,recession,clear,energy_error,momentum_error")?;
    for i in 1..=192 {
        let mut road = stroke(i as f64 / 64.);
        road.energy = energy;
        for route in ROUTES {
            let v = launch(road, termination(route)?, 1.5)?;
            let at = v.outbound + v.inbound;
            let b = v.before;
            let a = v.after;
            let end = road.end.after(v.outbound);
            let mut die = v.record.events(Stop::Die);
            let first = die.next().ok_or("no early or late stroke")?;
            let second = die.next();
            let seat = v
                .record
                .events(Stop::Seat)
                .next()
                .ok_or("no seat landing")?;
            let limit = reach(&v);
            if let Some(r) = limit {
                assert_eq!(r.margin > 0., second.is_some())
            }
            assert!(die.next().is_none() && clear(a));
            let heat = v.record.events(Stop::Seat).map(|e| e.loss).sum::<f64>()
                + v.arrival.map_or(0., |x| x.heat);
            row!(w;route,i,f(road.length()),f(v.outbound),f(v.inbound),f(at),f(end.x),f(b.rig.hammer().x),f(b.end.x),
                 f(b.length()),f(b.rig.gap()),f(b.rig.drift),f(b.rig.die.v),f(b.rig.q),f(energy),f(v.send.cost),f(v.reflected.energy),
                 f(v.escaped.map_or(0.,|r|r.energy)),f(v.clamp_impulse),f(v.arrival.map_or(0.,|x|x.impulse)),
                 v.record.events(Stop::Die).count(),f(first.at),f(first.loss),f(seat.at),val(second.map(|i|i.at)),f(second.map_or(0.,|i|i.loss)),
                 val(limit.map(|x|x.reach)),val(limit.map(|x|x.margin)),val(limit.map(|x|x.critical_time)),
                 f(heat),f(v.record.mean_out+v.record.spread),f(a.energy_in_bodies()),f(a.rig.gap()),
                 f(a.rig.die.v-a.rig.drift),flag(clear(a)),f(v.residual),f(v.momentum_error));
        }
    }
    w.finish()
}

// Positions are sampled from a common origin, never accumulated on this grid.
fn path(road: Road, v: &Voyage, t: f64) -> Fallible<(Road, Option<f64>)> {
    let incidence = v.outbound + v.inbound;
    let turn = road.end.after(v.outbound);
    let (r, dt) = if t < incidence {
        (road.rig.kick(v.send.impulse), t)
    } else {
        (v.before.rig.kick(v.arrival.unwrap().impulse), t - incidence)
    };
    let rig = if dt > 0. { r.advance(dt, 0.)?.end } else { r };
    let (end, ray) = if t < v.outbound {
        (road.end.after(t), Some(-road.c * t))
    } else {
        let end = Body {
            v: v.before.end.v,
            ..turn
        }
        .after(t - v.outbound);
        (
            end,
            (t <= incidence).then_some(turn.x + road.c * (t - v.outbound)),
        )
    };
    Ok((Road { rig, end, ..road }, ray))
}

fn trajectories(dir: &Path) -> Fallible {
    let mut w = table(
        dir,
        "path",
        "l,time,kind,seat_x,hammer_x,die_x,end_x,light_x,extension,gap,hammer_v,die_v,work",
    )?;
    for l in [96, 111, 112, 114] {
        let road = stroke(l as f64 / 64.);
        let v = launch(road, Route::Free, 1.5)?;
        let mut events = vec![
            (0., "emit", 0.),
            (v.outbound, "mirror", 0.),
            (v.outbound + v.inbound, "return", 0.),
        ];
        for e in &v.record.contacts {
            events.push(if e.kind == Stop::Die {
                (e.at, "die", e.loss)
            } else {
                (e.at, "seat", 0.)
            });
        }
        for i in 1..=256 {
            let t = i as f64 / 128.;
            if !events.iter().any(|(s, _, _)| *s == t) {
                events.push((t, "sample", 0.))
            }
        }
        events.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t, kind, work) in events {
            let (x, light) = path(road, &v, t)?;
            // At an impact use the right limit from that actual event.
            let rig = v
                .record
                .contacts
                .iter()
                .find(|e| e.at == t)
                .map_or(x.rig, |e| e.after);
            row!(w;l,f(t),kind,f(rig.pedestal().x),f(rig.hammer().x),f(rig.die.x),f(x.end.x),val(light),
                 f(rig.q),f(rig.gap()),f(rig.hammer().v),f(rig.die.v),f(work));
        }
    }
    w.finish()
}

fn mirrors(dir: &Path) -> Fallible {
    let mut w=table(dir,"mirrors","l,mass,velocity,status,arrival,reflected,blows,mirror_x,mirror_v,flight,probe_back,probe_cost,probe_v,clear,energy_error,momentum_error")?;
    for l in [96, 111, 112, 114] {
        for m in [0.125, 0.25, 0.5, 0.75, 1., 1.5, 2., 4., 16., 64., 1024.] {
            for velocity in [-0.125, 0., 0.125] {
                let mut road = stroke(l as f64 / 64.);
                road.end.mass = m;
                road.end.v = velocity;
                match launch(road, Route::Free, 1.5) {
                    Ok(v) => {
                        let target = v.after.end;
                        let echo = ping(
                            Body {
                                mass: 0.5,
                                x: target.x - 1.,
                                v: 0.,
                            },
                            target,
                            road.c,
                            WEAK,
                        )?;
                        row!(w;l,f(m),f(velocity),"ok",f(v.outbound+v.inbound),f(v.reflected.energy),
                            v.record.events(Stop::Die).count(),f(target.x),f(target.v),f(echo.time),f(echo.returned),f(echo.cost),f(echo.target.v),
                            flag(clear(v.after)),f(v.residual.abs()+echo.residual.abs()),f(v.momentum_error.abs()+echo.momentum_error.abs()));
                    }
                    Err(e) => {
                        row!(w;l,f(m),f(velocity),e,"NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA")
                    }
                }
            }
        }
    }
    w.finish()
}

fn cuts(dir: &Path) -> Fallible {
    let mut w = table(
        dir,
        "tail",
        "l,tail,route,status,blows,seated,gap,recession,clear,energy_error,momentum_error",
    )?;
    for i in 48..=60 {
        let mut r = stroke(i as f64 / 32.);
        r.energy = 0.6;
        r.rig.law.seat = 1.;
        r.rig.die.mass = 0.25;
        for route in ["free", "scheduled"] {
            for tail in [0.01, 0.5, 1.5, 4., 16.] {
                match launch(r, termination(route)?, tail) {
                    Ok(v) => {
                        row!(w;i,f(tail),route,"ok",v.record.events(Stop::Die).count(),flag(v.after.rig.seated()),
                        f(v.after.rig.gap()),f(v.after.rig.die.v-v.after.rig.drift),flag(clear(v.after)),f(v.residual),f(v.momentum_error))
                    }
                    Err(e) => row!(w;i,f(tail),route,e,"NA","NA","NA","NA","NA","NA","NA"),
                }
            }
        }
    }
    w.finish()
}

pub fn run(dir: &Path) -> Fallible {
    lengths(dir, "length", 0.72)?;
    lengths(dir, "power", 0.88)?;
    trajectories(dir)?;
    mirrors(dir)?;
    cuts(dir)
}
