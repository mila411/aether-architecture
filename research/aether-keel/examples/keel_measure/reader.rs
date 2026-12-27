use super::{f, flag, table, val, Fallible, Path};
use aether_keel::{
    fixtures::{apply, ask, receipt, scale, PREPARATIONS, WEAK},
    mechanics::{Body, Stop},
    ray::ping,
};
fn comparisons(dir: &Path) -> Fallible {
    for (name, offsets, skews) in [
        (
            "scale",
            &[
                0.375, 0.5, 0.625, 0.75, 0.875, 1., 1.125, 1.25, 1.375, 1.5, 1.625,
            ][..],
            &[0.][..],
        ),
        (
            "bias",
            &[1.][..],
            &[
                -0.125, -0.0625, -0.03125, -0.015625, 0., 0.015625, 0.03125, 0.0625, 0.125,
            ][..],
        ),
    ] {
        let mut w=table(dir,name,"left,right,offset,skew,left_energy,right_energy,left_turn,right_turn,left_time,right_time,first_v,x,v,kinetic,cost,heat,probe_back,probe_flight,probe_v,probe_cost,energy_error,momentum_error")?;
        for left in PREPARATIONS {
            for right in PREPARATIONS {
                for &offset in offsets {
                    for &skew in skews {
                        let mut s = scale(left, right, offset)?;
                        s.light = [WEAK * (1. + skew), WEAK * (1. - skew)];
                        let x = s.compare()?;
                        let p = ping(
                            Body {
                                mass: 0.5,
                                x: -0.25,
                                v: 0.,
                            },
                            x.reader,
                            s.c,
                            WEAK / 16.,
                        )?;
                        row!(w;left,right,f(offset),f(skew),f(x.returned[0]),f(x.returned[1]),f(x.turned_at[0]),f(x.turned_at[1]),
                            f(x.received_at[0]),f(x.received_at[1]),f(x.first_velocity),f(x.reader.x),f(x.reader.v),f(x.reader.kinetic()),
                            f(x.cost),f(x.heat),f(p.returned),f(p.time),f(p.target.v),f(p.cost),
                            f(x.residual.abs()+p.residual.abs()),f(x.momentum_error.abs()+p.momentum_error.abs()));
                    }
                }
            }
        }
        w.finish()?;
    }
    Ok(())
}

fn price(dir: &Path) -> Fallible {
    let mut w=table(dir,"price","case,sent,status,prior,returned,tag,probe_work,decision,copy_work,tail_work,total,probe_cost,copy_cost,stable,energy_error,momentum_error")?;
    for name in PREPARATIONS {
        for energy in [
            1. / 65536.,
            WEAK,
            1. / 1024.,
            1. / 256.,
            1. / 64.,
            1. / 16.,
            0.125,
            0.25,
            0.375,
            0.5,
            0.625,
            0.75,
            0.9,
            1.,
        ] {
            let (old, x) = match ask(name, energy) {
                Ok(x) => x,
                Err(e) => {
                    row!(w;name,f(energy),format!("probe {e}"),"NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA");
                    continue;
                }
            };
            let b = old.events(Stop::Die).count();
            let back = x.turn.outgoing.unwrap().energy;
            let tag = receipt(energy, back)?;
            let p = x.record.events(Stop::Die).count();
            let decision = if tag == "W" { "original" } else { "copy" };
            let o = apply(x.after, decision);
            let status = match &o {
                Ok(_) => "ok".into(),
                Err(e) => format!("after {e}"),
            };
            let valid = o.ok();
            let v = valid.as_ref();
            let count = |n: Option<usize>| n.map_or_else(|| "NA".into(), |x| x.to_string());
            row!(w;name,f(energy),status,b,f(back),tag,p,decision,count(v.map(|y|y.during_copy)),count(v.map(|y|y.during_tail)),
                count(v.map(|y|b+p+y.during_copy+y.during_tail)),f(x.send.cost),val(v.map(|y|y.cost)),
                count(v.map(|y|flag(y.rest.rig.seated()&&y.rest.rig.die.v>=y.rest.rig.drift))),
                val(v.map(|y|x.residual.abs()+y.residual)),val(v.map(|y|x.momentum_error.abs()+y.momentum_error)));
        }
    }
    w.finish()
}

fn pilots(dir: &Path) -> Fallible {
    let mut w=table(dir,"pilots","left,right,divisor,sent,initial_v,first_time,first_back,first_v,first_cost,second_time,second_back,second_v,second_cost,final_lamp_v,energy_error,momentum_error")?;
    for left in PREPARATIONS {
        for right in PREPARATIONS {
            let s = scale(left, right, 1.)?;
            let body = s.compare()?.reader;
            let lamp = Body {
                mass: 0.5,
                x: -0.25,
                v: 0.,
            };
            for divisor in [1, 2, 4, 8, 16, 32, 64, 128, 256] {
                let e = WEAK / divisor as f64;
                let a = ping(lamp, body, s.c, e)?;
                let b = ping(a.lamp, a.target, s.c, e)?;
                let de = lamp.kinetic() + body.kinetic() + a.cost + b.cost
                    - a.heat
                    - b.heat
                    - b.lamp.kinetic()
                    - b.target.kinetic();
                let dp =
                    lamp.momentum() + body.momentum() - b.lamp.momentum() - b.target.momentum();
                row!(w;left,right,divisor,f(e),f(body.v),f(a.time),f(a.returned),f(a.target.v),f(a.cost),f(b.time),f(b.returned),
                    f(b.target.v),f(b.cost),f(b.lamp.v),f(de),f(dp));
            }
        }
    }
    w.finish()
}

pub fn run(dir: &Path) -> Fallible {
    comparisons(dir)?;
    pilots(dir)?;
    price(dir)
}
