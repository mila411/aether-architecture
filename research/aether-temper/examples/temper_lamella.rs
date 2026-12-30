#![forbid(unsafe_code)]
mod common;
use aether_lamella::{bench::Book, cases::prepare, world::World};
use aether_temper::{
    bench::Mark,
    predecessor::{Law, Pad},
    Launch, MARK,
};
use common::{at, Error, Output};
use std::io::Write;
fn main() -> Result<(), Error> {
    let output = Output::new()?;
    let l = Launch::prepare()?;
    let mut csv=output.file("lamella.csv","id,name,mode,past,q,spring,rate,feedback,time,first_sign,first_slide,peak,end,e,v,y,skin,body,flow,dry,drag,work,temperature,ratio,hand0,loss0,back0,hand1,loss1,back1,d_energy,d_momentum,d_arm,d_pad,thermal_error")?;
    let mut id = 0;
    for name in ["firm", "soft"] {
        for (mode, past) in [
            ("normal", "mixed"),
            ("normal", "equal"),
            ("skew", "equal"),
            ("elastic", "mixed"),
        ] {
            for q in [4, 16, 32] {
                for spring in [0., 0.03125] {
                    for (rate, feedback) in [(0., false), (0.125, false), (0.125, true), (2., true)]
                    {
                        let law = Law { rate, feedback };
                        let mut t = prepare(name, q, past, mode)?;
                        t.setup.bridge.load.spring = spring;
                        let mut world = World::new(t.setup, q, t.past.speeds(l))?;
                        let initial = world.total();
                        let mut costs = Book::default();
                        let mut pad = Pad::default();
                        let mut marks = [Mark::default(); 2];
                        let mut tick = 0;
                        for time in [32, 192, 800] {
                            if (mode != "normal" || past != "mixed") && (q != 4 || time > 32) {
                                continue;
                            }
                            if q == 32 && time > 32 {
                                continue;
                            }
                            id += 1;
                            if output.sample
                                && !(q == 4
                                    && time == 32
                                    && spring == 0.
                                    && mode == "normal"
                                    && past == "mixed")
                            {
                                continue;
                            }
                            while tick < time * 64 * q {
                                tick += 1;
                                costs.add(law.tick(&mut world, &mut pad, tick)?);
                                for (mark, site) in marks.iter_mut().zip(world.surfaces()) {
                                    mark.see(tick, site.y[0] / MARK)
                                }
                            }
                            let cost = costs.clone().finish(initial, world.total())?;
                            let d = MARK.powi(2);
                            let x = world.receiver();
                            let err = pad.skin + pad.body - pad.flow - pad.dry - pad.drag;
                            assert!(err.abs() < 1e-10 * d);
                            let sign = if pad.first_change == 0. {
                                0
                            } else {
                                pad.first_change.signum() as i8
                            };
                            write!(csv,"{id},{name},{mode},{past},{q},{spring},{rate},{},{time},{sign},{},{},{},{},{},{},",u8::from(feedback),pad.first_slide,pad.peak_offset/MARK,x.permanent()/MARK,x.elastic/MARK,x.v/MARK,x.y/MARK)?;
                            write!(
                                csv,
                                "{},{},{},{},{},{},{},{},",
                                pad.skin / d,
                                pad.body / d,
                                pad.flow / d,
                                pad.dry / d,
                                pad.drag / d,
                                cost.paid / d,
                                pad.peak_temperature,
                                pad.peak_ratio
                            )?;
                            for m in marks {
                                write!(csv, "{},{},{},", at(m.first), at(m.lost), at(m.back))?
                            }
                            writeln!(
                                csv,
                                "{:e},{:e},{:e},{:e},{:e}",
                                cost.energy_error,
                                cost.momentum_error,
                                cost.line_error,
                                cost.load_error,
                                err / d
                            )?;
                        }
                    }
                }
            }
        }
    }
    csv.flush()?;
    Ok(())
}
