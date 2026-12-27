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

fn relay(dir: &Path) -> Fallible {
    use aether_keel::relay::Delay;
    let mut w=table(dir,"relay","series,case,offset,shift,span,mass,sent,k,status,base_left,base_right,base_x,base_v,price,write_left,write_right,x,v,back_left,back_right,read_left,read_right,first_v,final_v,left,right,energy_error,momentum_error")?;
    let mut run = |series: &str, name: &str, offset, z, span, m, e, k| -> Fallible {
        let s = scale(name, name, offset)?;
        // The short pair alone supplies a reference, never an instruction.
        let r = s.compare()?;
        let [a, b] = r.received_at;
        let (x, v) = (r.reader.x, r.reader.v);
        let mut q = Delay::centred(span, z, e);
        for body in &mut q.ends {
            body.mass = m;
        }
        match q.launch(s) {
            Ok(y) => {
                let [l, r] = y.output.map(|p| p.energy);
                row!(w;series,name,f(offset),f(z),f(span),f(m),f(e),k,"ok",f(a),f(b),f(x),f(v),f(y.price),
                     f(y.deposits[0]),f(y.deposits[1]),f(y.after_write.x),f(y.after_write.v),
                     f(y.incident[0]),f(y.incident[1]),f(y.arrivals[0]),f(y.arrivals[1]),f(y.after_first.v),
                     f(y.reader.v),f(l),f(r),f(y.residual),f(y.momentum_error));
            }
            Err(err) => {
                row!(w;series,name,f(offset),f(z),f(span),f(m),f(e),k,err,f(a),f(b),f(x),f(v),
                    "NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA","NA");
            }
        }
        Ok(())
    };
    for name in PREPARATIONS {
        for distance in [0.5, 0.75, 1., 1.25, 1.5] {
            for z in [-1. / 2048., -1. / 8192., 0., 1. / 8192., 1. / 2048.] {
                run("shift", name, distance, z, 2., 0.5, WEAK, 0)?;
            }
        }
    }
    for sign in [-1., 1.] {
        let offset = 1. + sign * 0.5;
        for k in 1..=32 {
            run(
                "limit",
                "away",
                1. + sign * 2f64.powi(-k),
                0.,
                2.,
                0.5,
                WEAK,
                k,
            )?;
        }
        for k in (6..=18).step_by(2) {
            run("power", "away", offset, 0., 2., 0.5, 2f64.powi(-k), k)?;
        }
        for a in [0.5, 1., 1.5, 2., 4., 8., 32.] {
            run("delay", "away", offset, 0., a, 0.5, WEAK, 0)?;
        }
        let early = 0.75 + offset / 2.;
        for (i, a) in [early, early + 5. / 4096., 2.].into_iter().enumerate() {
            for mass in [1. / 128., 1. / 48., 0.5] {
                run("overlap", "away", offset, 0., a, mass, WEAK, i as i32)?;
            }
        }
    }
    w.finish()
}

pub fn run(dir: &Path) -> Fallible {
    relay(dir)?;
    comparisons(dir)?;
    pilots(dir)?;
    price(dir)
}
