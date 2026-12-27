//! A finite reader between two mirrored rigs. The two back rays are
//! absorbed *on the moving reader*, even if one returns after the other.
use crate::{
    bench::{check, Record},
    mechanics::{Body, Rig},
    ray::{Direction, Ray},
    Result,
};

/// Coordinates on each arm point outwards from the initial reader location.
/// Its own velocity is positive to the right.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    pub arms: [Rig; 2],
    pub reader: Body,
    pub c: f64,
    pub light: [f64; 2],
}

#[derive(Debug)]
pub struct Comparison {
    pub returned: [f64; 2],
    pub turned_at: [f64; 2],
    pub received_at: [f64; 2],
    pub first_velocity: f64,
    pub reader: Body,
    pub arms: [Rig; 2],
    pub records: [Record; 2],
    pub cost: f64,
    pub heat: f64,
    pub residual: f64,
    pub momentum_error: f64,
}

pub(crate) fn meet(body: Body, now: f64, side: f64, origin: f64, turn: f64, c: f64) -> Result<f64> {
    // origin - c(t - turn) = side * (x + v(t - now)).
    let at = (origin + c * turn - side * (body.x - body.v * now)) / (c + side * body.v);
    if at >= turn && at + 1e-14 >= now && at.is_finite() {
        Ok(at.max(now))
    } else {
        Err("unresolved reader crossing")
    }
}

pub fn place(mut rig: Rig, distance: f64) -> Rig {
    rig.center += distance;
    rig.die.x += distance;
    rig
}

impl Scale {
    pub fn compare(self) -> Result<Comparison> {
        let Self {
            mut arms,
            reader,
            c,
            light,
        } = self;
        if !(reader.valid()
            && reader.x == 0.
            && reader.v.abs() < c
            && arms.iter().all(|a| a.center > 0.))
        {
            return Err("reader must be inside the span");
        }
        let side = [-1., 1.];
        let start = |a: [Rig; 2], r: Body| {
            (
                a[0].energy() + a[1].energy() + r.kinetic(),
                r.momentum() - a[0].momentum() + a[1].momentum(),
            )
        };
        let (e0, p0) = start(arms, reader);
        let mut mobile = reader.kick((light[0] - light[1]) / c);
        if !(mobile.v.abs() < c && mobile.valid()) {
            return Err("unresolved emission");
        }
        let cost = light[0] + light[1] + mobile.kinetic() - reader.kinetic();
        let mut records = [Record::default(), Record::default()];
        let mut origin = [0.; 2];
        let mut returned = [0.; 2];
        let mut turned_at = [0.; 2];
        let mut received_at = [0.; 2];
        for i in 0..2 {
            let ray = Ray {
                energy: light[i],
                direction: Direction::Right,
                c,
            };
            let s = ray.to_hammer(0., arms[i])?;
            turned_at[i] = s.dt;
            let r = records[i].receive(s);
            origin[i] = r.hammer().x;
            let exchange = ray.reflect(r.hammer())?;
            arms[i] = r.kick(exchange.impulse);
            returned[i] = exchange.outgoing.ok_or("missing comparison wave")?.energy;
            received_at[i] = meet(mobile, 0., side[i], origin[i], turned_at[i], c)?;
        }
        let first = usize::from(received_at[1] < received_at[0]);
        let last = 1 - first;
        let t = received_at[first];
        // The first impulse may bring an initially late second receipt inside
        // the window. Only a realised intersection is subject to this cut.
        if t > 256. {
            return Err("receipt outside the window");
        }
        mobile = mobile.after(t);
        let heat;
        let first_velocity;
        if received_at[last] == t {
            // One joint absorption. Avoid imposing an order on a tie.
            let before = mobile.kinetic();
            mobile = mobile.kick((returned[0] - returned[1]) / c);
            heat = returned[0] + returned[1] + before - mobile.kinetic();
            first_velocity = mobile.v;
        } else {
            let incoming = |i: usize| Ray {
                energy: returned[i],
                c,
                direction: if i == 0 {
                    Direction::Right
                } else {
                    Direction::Left
                },
            };
            let one = incoming(first).absorb(mobile)?;
            first_velocity = one.after.v;
            received_at[last] = meet(one.after, t, side[last], origin[last], turned_at[last], c)?;
            if received_at[last] > 256. {
                return Err("receipt outside the window");
            }
            let two = incoming(last).absorb(one.after.after(received_at[last] - t))?;
            mobile = two.after;
            heat = one.heat + two.heat;
        }
        // Bring both independent arms to the final physical event.
        for i in 0..2 {
            let dt = received_at[last] - turned_at[i];
            arms[i] = records[i].receive(arms[i].advance(dt, 0.)?);
            if arms[i].center <= side[i] * mobile.x {
                return Err("reader outside the span");
            }
        }
        if !(mobile.valid() && mobile.v.abs() < c && cost >= 0. && heat >= 0.) {
            return Err("unresolved comparison");
        }
        let (e1, p1) = start(arms, mobile);
        let residual = e0 + cost - e1 - heat - records[0].energy_out() - records[1].energy_out();
        let momentum_error = p1 - p0;
        check(residual, momentum_error)?;
        Ok(Comparison {
            returned,
            turned_at,
            received_at,
            first_velocity,
            reader: mobile,
            arms,
            records,
            cost,
            heat,
            residual,
            momentum_error,
        })
    }
}
