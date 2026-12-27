use super::{f, flag, table, val, Fallible, Path};
use aether_keel::{
    bench::{expose, inquire, twin, Road},
    fixtures::{prepare, prepare_road, PREPARATIONS, WEAK},
    mechanics::Stop,
    release::{meeting, release},
};
use aether_toll::{
    instrument::{twins, TWIN_HORIZON},
    lab::prepared,
    loopback::End,
};

type Tape = Vec<[u64; 4]>;
fn different(a: &Tape, b: &Tape) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}
fn reference(dir: &Path) -> Fallible {
    let mut w = table(
        dir,
        "control",
        "model,n,cut,samples,unequal,blows_a,blows_b,late_a,late_b,drift_a,drift_b,energy_error",
    )?;
    for n in [64, 128, 256] {
        for (name, end) in [("toll", End::Load(31.)), ("dump", End::DUMP)] {
            let go = |a| {
                let (mut mount, body, drive) = twins(a);
                mount.end = end;
                let mut light = Tape::new();
                let log = prepared(
                    mount,
                    n,
                    body,
                    TWIN_HORIZON as f64,
                    &[drive],
                    |_| true,
                    |_, s| {
                        let [a, b] = s.incident;
                        let [x, y] = s.step.out;
                        light.push([a, b, x, y].map(f64::to_bits));
                    },
                )?;
                Ok::<_, &'static str>((log, light))
            };
            let (a, x) = go(true)?;
            let (b, y) = go(false)?;
            row!(w;name,n,f(TWIN_HORIZON as f64),x.len(),different(&x,&y),a.strikes.len(),b.strikes.len(),
                val(a.strikes.iter().find(|x|x.time>=4.).map(|x|x.time)),
                val(b.strikes.iter().find(|x|x.time>=4.).map(|x|x.time)),f(0.),f(0.),f(a.residual().abs().max(b.residual().abs())));
        }
        // A rigidly carried die is another stop in the relative coordinate.
        // Its inertia is included in the seat. Internal impulses cancel.
        for carried in [true, false] {
            let go = |a| {
                let mut tape = Tape::new();
                let mut strikes = 0;
                let mut defect = 0.;
                let mut drift = 0.;
                if carried {
                    let (spec, mut p, _) = twins(a);
                    let contact = spec.law.contact()?;
                    for _ in 0..n / 64 {
                        let s = contact.advance(p, [-8., 0.], 1. / n as f64)?;
                        p = s.after;
                        tape.push([-8., 0., s.out[0], s.out[1]].map(f64::to_bits));
                        strikes += flag(s.die.is_some());
                        defect += s.defect.abs();
                    }
                } else {
                    let (rig, record) = expose(twin(a), n, |s| tape.push(s.map(f64::to_bits)))?;
                    drift = rig.drift;
                    strikes = record.events(Stop::Die).count();
                    defect = record.defects;
                }
                Ok::<_, &'static str>((tape, strikes, drift, defect))
            };
            let (x, a, u, de) = go(true)?;
            let (y, b, v, df) = go(false)?;
            row!(w;if carried{"carried"}else{"free"},n,f(1./64.),x.len(),different(&x,&y),a,b,"NA","NA",f(u),f(v),f(de.max(df)));
        }
    }
    w.finish()
}

fn strips(dir: &Path) -> Fallible {
    let mut w=table(dir,"dark","case,n,initial_q,initial_speed,initial_h,initial_s,initial_d,initial_v,initial_u,initial_e,initial_p,unequal,blows,hit,seat,impulse,work,heat,light,spread,center,drift,die_x,die_v,energy,momentum,energy_error,momentum_error")?;
    let mut samples = table(dir, "strips", "case,n,slot,front,side,out_front,out_side")?;
    for n in [64, 128, 256, 512, 1024, 2048, 4096] {
        let mut reference = Tape::new();
        for name in PREPARATIONS {
            let start = prepare(name)?;
            let mut tape = vec![];
            let (r, b) = expose(start, n, |s| tape.push(s))?;
            assert!(r.seated());
            for (i, s) in tape.iter().enumerate() {
                row!(samples;name,n,i,f(s[0]),f(s[1]),f(s[2]),f(s[3]));
            }
            let bits: Tape = tape.iter().map(|s| s.map(f64::to_bits)).collect();
            if name == "toward" {
                reference.clone_from(&bits)
            }
            let hit = b.events(Stop::Die).next();
            let seat = b.events(Stop::Seat).next().ok_or("missing seat")?;
            row!(w;name,n,f(start.q),f(start.speed),f(start.hammer().x),f(start.pedestal().x),f(start.die.x),f(start.drift),f(start.die.v),
                f(start.energy()),f(start.momentum()),different(&reference,&bits),b.events(Stop::Die).count(),
                val(hit.map(|e|e.at)),f(seat.at),f(hit.map_or(0.,|e|e.impulse)),f(hit.map_or(0.,|e|e.loss)),f(seat.loss),f(b.mean_out),f(b.spread),
                f(r.center),f(r.drift),f(r.die.x),f(r.die.v),f(r.energy()),f(r.momentum()),
                f(start.energy()+b.incident-r.energy()-b.energy_out()),f(r.momentum()-start.momentum()));
        }
    }
    w.finish()?;
    samples.finish()
}

fn masses(dir: &Path) -> Fallible {
    let mut w=table(dir,"masses","seat_mass,hammer_mass,die_mass,beta,blows,unequal,drift,die_speed,gain,energy_error,momentum_error")?;
    for b in [
        1. / 32.,
        1. / 24.,
        1. / 16.,
        0.125,
        0.25,
        1.,
        4.,
        16.,
        128.,
        1024.,
    ] {
        for d in [1. / 32., 0.125, 0.5, 2.] {
            let go = |a| {
                let mut r = twin(a);
                r.law.seat = b;
                r.law.hammer = 1. / (64. - 1. / b);
                r.center = r.q * (1. - r.law.beta());
                r.die.mass = d;
                let mut light = vec![];
                let (end, rec) = expose(r, 128, |s| light.push(s.map(f64::to_bits)))?;
                Ok::<_, &'static str>((end, rec, light))
            };
            let (r, log, x) = go(true)?;
            let (s, _, y) = go(false)?;
            assert!(r.seated() && s.seated());
            let read = inquire(Road::observation(r))?;
            row!(w;f(b),f(r.law.hammer),f(d),f(r.law.beta()),log.events(Stop::Die).count(),different(&x,&y),
                 f(r.drift),f(r.die.v),f(read.turn.outgoing.unwrap().energy/WEAK),f(log.defects+read.residual.abs()),
                 f(log.momentum_defects+read.momentum_error.abs()));
        }
    }
    w.finish()
}

fn light(dir: &Path) -> Fallible {
    let mut w=table(dir,"probe","case,wait,sent,status,distance,flight,returned,gain,price,absorption,work,drift,after_v,mirror_v,energy_error,momentum_error")?;
    let mut p = table(dir, "precision", "case,bits,sent_bin,received_bin,tag")?;
    for name in PREPARATIONS {
        for wait in [0., 0.125, 0.5, 1., 2., 2.5, 2.75] {
            for energy in [
                1. / 1048576.,
                1. / 65536.,
                WEAK,
                1. / 256.,
                1. / 16.,
                0.125,
                0.25,
                0.5,
                0.625,
                0.75,
                0.9,
                1.,
            ] {
                let result = prepare_road(name, 128, wait).and_then(|(mut r, _)| {
                    r.energy = energy;
                    Ok((r, inquire(r)?))
                });
                match result {
                    Err(e) => {
                        row!(w;name,f(wait),f(energy),e,"NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA")
                    }
                    Ok((r, read)) => {
                        let back = read.turn.outgoing.unwrap().energy;
                        row!(w;name,f(wait),f(energy),"ok",f(r.length()),f(read.outbound+read.inbound),f(back),f(back/energy),f(read.send.cost),f(read.catch.heat),
                            read.record.events(Stop::Die).count(),f(r.rig.drift),f(read.after.rig.drift),f(read.after.end.v),f(read.residual),f(read.momentum_error));
                        if energy == WEAK && wait == 0.5 {
                            for bits in 8..=28 {
                                let bin = |e: f64| (e * 2f64.powi(bits)).round() as u64;
                                row!(p;name,bits,bin(energy),bin(back),if bin(back)>bin(energy){"W"}else{"T"});
                            }
                        }
                    }
                }
            }
        }
    }
    w.finish()?;
    p.finish()
}

fn passive(dir: &Path) -> Fallible {
    let mut w=table(dir,"release","case,n,length_setting,status,time,impulse,end_v,drift,seat,nonzero,light,spread,heat,energy_error,momentum_error")?;
    let mut tape = table(dir, "wave", "case,n,length_setting,slot,front,side")?;
    for name in PREPARATIONS {
        for distance in [1., 1.018] {
            for n in [1, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096] {
                let (mut road, _) = prepare_road(name, 128, 0.)?;
                road.energy = 0.;
                road.end.mass = 1. / 64.;
                road.end.x = -distance;
                let mut waves = Vec::new();
                let r = release(road, n, |x| waves.push(x))?;
                let seat = r.record.events(Stop::Seat).next();
                row!(w;name,n,f(distance),if meeting(road)?.is_some(){"met"}else{"separating"},
                    val(r.touch.map(|x|x.time)),f(r.touch.map_or(0.,|x|x.impulse)),f(r.after.end.v),f(r.after.rig.drift),
                    val(seat.map(|x|x.at)),waves.iter().filter(|w|w[0]!=0.).count(),f(r.record.mean_out),f(r.record.spread),
                    f(seat.map_or(0.,|x|x.loss)),f(r.residual),f(r.momentum_error));
                if (8..=512).contains(&n) {
                    for (i, s) in waves.iter().enumerate().take(3 * n).skip(5 * n / 2) {
                        row!(tape;name,n,f(distance),i,f(s[0]),f(s[1]));
                    }
                }
            }
        }
    }
    w.finish()?;
    tape.finish()
}
pub fn run(dir: &Path) -> Fallible {
    reference(dir)?;
    strips(dir)?;
    masses(dir)?;
    light(dir)?;
    passive(dir)
}
