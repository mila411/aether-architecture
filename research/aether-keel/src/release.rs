//! An optional material boundary at zero axial separation. A coasting,
//! seated hammer can reach the free end without any lamp. The contact
//! gives an impulse, never a flash. Relative motion then drives the ports.
use crate::{
    bench::{check, Record, Road},
    mechanics::Rig,
    Result,
};

#[derive(Clone, Copy, Debug)]
pub struct Touch {
    pub time: f64,
    pub impulse: f64,
    pub released: Road,
}
#[derive(Debug)]
pub struct Release {
    pub touch: Option<Touch>,
    pub after: Road,
    pub record: Record,
    pub residual: f64,
    pub momentum_error: f64,
}

/// This extension admits one separated elastic contact on the axial rail.
/// A second encounter requires another material law.
pub fn meeting(road: Road) -> Result<Option<Touch>> {
    meeting_until(road, f64::INFINITY)
}
fn meeting_until(road: Road, cut: f64) -> Result<Option<Touch>> {
    let rig = road.rig;
    rig.validate()?;
    if !(rig.seated()
        && rig.die.v >= rig.drift
        && rig.gap() > 0.
        && road.length() > 0.
        && road.end.valid())
    {
        return Err("need a coasting seat with a receding die");
    }
    let closing = road.end.v - rig.drift;
    if closing <= 0. {
        return Ok(None);
    }
    let time = road.length() / closing;
    if time > cut {
        return Ok(None);
    }
    let h = rig.law.hammer;
    let m = road.end.mass;
    let impulse = 2. * h * m / (h + m) * closing;
    let center = rig.center + rig.drift * time;
    let rig = Rig {
        center,
        die: rig.die.after(time),
        ..rig
    }
    .kick(impulse);
    let mut end = road.end.kick(-impulse);
    end.x = center;
    if !(end.v < rig.drift && rig.drift <= rig.die.v && end.valid() && time.is_finite()) {
        return Err("outside single free encounter sector");
    }
    let released = Road { rig, end, ..road };
    check(
        released.energy_in_bodies() - road.energy_in_bodies(),
        released.momentum() - road.momentum(),
    )?;
    Ok(Some(Touch {
        time,
        impulse,
        released,
    }))
}

/// The acquisition grid begins in the dark. When contact falls inside an
/// interval, project the *whole* trajectory, including the quiet fraction.
pub fn release(road: Road, n: usize, mut light: impl FnMut([f64; 2])) -> Result<Release> {
    if !(1..=4096).contains(&n) || !n.is_power_of_two() {
        return Err("invalid observation rate");
    }
    let touch = meeting_until(road, 4.)?;
    let mut record = Record::default();
    let mut rig = road.rig;
    let mut end = road.end;
    let h = 1. / n as f64;
    for i in 0..4 * n {
        let t = i as f64 * h;
        let offset = if let Some(x) = touch.filter(|x| x.time > t && x.time <= t + h) {
            rig = x.released.rig;
            end = x.released.end;
            x.time - t
        } else {
            0.
        };
        let span = h - offset;
        record.duration += offset;
        end = end.after(span);
        if span > 0. {
            let mut s = rig.advance(span, 0.)?;
            if offset > 0. {
                let rate = span / h;
                s.out = s.out.map(|amplitude| amplitude * rate);
                s.spread += s.escaped * (1. - rate);
                s.escaped *= rate;
            }
            let sample = s.out;
            rig = record.receive(s);
            light(sample);
        } else {
            light([0.; 2]);
        }
    }
    let after = Road { rig, end, ..road };
    let residual = road.energy_in_bodies() - after.energy_in_bodies() - record.energy_out();
    let momentum_error = after.momentum() - road.momentum();
    check(residual, momentum_error)?;
    Ok(Release {
        touch,
        after,
        record,
        residual,
        momentum_error,
    })
}
