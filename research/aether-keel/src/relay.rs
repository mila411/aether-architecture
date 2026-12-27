//! The same reader absorbs on its two short arms and reflects on two
//! longer arms. Both pairs leave together. No ordering between absorption and reflection is imposed.
//! The returning long pair has no access to order, displacement or records
//! except through its intersections and the ordinary reflection law.
use crate::{
    balance::{meet, Scale},
    bench::{check, Record},
    mechanics::{Body, Rig},
    ray::{Direction, Ray},
    Result,
};

/// Initial coordinates are signed. Both extra reflectors start at rest.
#[derive(Clone, Copy, Debug)]
pub struct Delay {
    pub ends: [Body; 2],
    pub energy: f64,
}

#[derive(Debug)]
pub struct Relay {
    /// Times, in left and right order, at which the absorptive port was hit.
    pub deposits: [f64; 2],
    pub after_write: Body,
    pub turns: [f64; 2],
    pub incident: [f64; 2],
    pub arrivals: [f64; 2],
    pub after_first: Body,
    pub output: [Ray; 2],
    pub origins: [f64; 2],
    pub reader: Body,
    pub ends: [Body; 2],
    pub arms: [Rig; 2],
    pub price: f64,
    pub residual: f64,
    pub momentum_error: f64,
}

impl Delay {
    /// The left and right paths to the mirrors have lengths a-z and a+z.
    pub fn centred(half_span: f64, shift: f64, energy: f64) -> Self {
        Self {
            ends: [shift - half_span, shift + half_span].map(|x| Body {
                mass: 0.5,
                x,
                v: 0.,
            }),
            energy,
        }
    }

    /// Stop when all four rays have met the reader. Both
    /// output packets are live. No absorber or hidden reset closes the path.
    pub fn launch(self, scale: Scale) -> Result<Relay> {
        let c = scale.c;
        let [left, right] = self.ends;
        if !(left.x < 0.
            && right.x > 0.
            && left.v == 0.
            && right.v == 0.
            && scale.reader.x == 0.
            && scale.reader.v == 0.
            && scale.reader.valid()
            && scale.light[0] == scale.light[1]
            && scale.arms.iter().all(|a| a.center > 0.))
        {
            return Err("need balanced emission between resting ends");
        }
        // Each simultaneous pair has zero net launch momentum. The four
        // independent outward trips only meet their own free surfaces.
        let side = [-1., 1., -1., 1.];
        let outward = [Direction::Left, Direction::Right].map(|direction| Ray {
            energy: self.energy,
            c,
            direction,
        });
        let mut turn = [0., 0., -left.x / c, right.x / c];
        let mut origin = [0., 0., -left.x, right.x];
        let mut front = [outward[1], outward[0], outward[1], outward[0]];
        let mut ends = self.ends;
        let mut arms = scale.arms;
        let mut loss = 0.;
        for i in 0..2 {
            let tx = outward[i].reflect(ends[i])?;
            front[2 + i] = tx.outgoing.ok_or("missing return")?;
            ends[i] = tx.after;
            // Both short arms use coordinates increasing away from the reader.
            let ray = Ray {
                direction: Direction::Right,
                c,
                energy: scale.light[i],
            };
            let s = ray.to_hammer(0., arms[i])?;
            turn[i] = s.dt;
            let mut report = Record::default();
            let r = report.receive(s);
            loss += report.energy_out();
            let tx = ray.reflect(r.hammer())?;
            origin[i] = r.hammer().x;
            arms[i] = r.kick(tx.impulse);
            front[i].energy = tx.outgoing.ok_or("missing signal")?.energy;
        }

        let mut reader = scale.reader;
        let mut now = 0.;
        let mut arrived = [None; 4];
        let mut output = outward;
        let mut origins = [0.; 2];
        let mut first = None;
        let mut after_write = reader;
        while arrived.contains(&None) {
            // A change of velocity invalidates every extrapolated time.
            // Include the turns themselves as boundaries so a future
            // turn cannot veto an earlier receipt.
            let mut next = f64::INFINITY;
            let mut times = [f64::INFINITY; 4];
            for i in 0..4 {
                if arrived[i].is_some() {
                    continue;
                }
                if turn[i] > now {
                    next = next.min(turn[i]);
                } else {
                    times[i] = meet(reader, now, side[i], origin[i], turn[i], c)?;
                    next = next.min(times[i]);
                }
            }
            if next <= now || next > 256. {
                return Err("unresolved relay event");
            }
            reader = reader.after(next - now);
            for i in 0..2 {
                // Precomputed short-arm arcs cover the interval through
                // their own turn. Thereafter even a quiet rail keeps moving.
                if turn[i] <= now {
                    let mut report = Record::default();
                    arms[i] = report.receive(arms[i].advance(next - now, 0.)?);
                    loss += report.energy_out();
                }
                let center = if next < turn[i] {
                    scale.arms[i].advance(next, 0.)?.end.center
                } else {
                    arms[i].center
                };
                let end = ends[i].after((next - turn[i + 2]).max(0.));
                if center <= side[i] * reader.x || side[i] * (end.x - reader.x) <= 0. {
                    return Err("arm reached reader");
                }
            }
            now = next;
            if !times.contains(&now) {
                continue;
            }
            let near = times.map(|t| t - now <= 1e-12);
            if (near[2] || near[3]) && near.iter().filter(|x| **x).count() > 1 {
                return Err("coincident reflections");
            }
            let i = times
                .iter()
                .position(|&t| t == now)
                .ok_or("missing intersection")?;
            // Two absorptions may share an event. The two-body reflection
            // law admits no simultaneous partner, even across a turn.
            for (j, t) in arrived.iter().enumerate() {
                if (i >= 2 || j >= 2) && t.is_some_and(|t| now - t <= 1e-12) {
                    return Err("coincident reflections");
                }
            }
            if times[0] == now && times[1] == now {
                // Simultaneous absorption has a single net impulse.
                let v = reader.kinetic();
                reader = reader.kick(front[0].momentum() + front[1].momentum());
                let heat = front[0].energy + front[1].energy + v - reader.kinetic();
                if !(reader.valid() && reader.v.abs() < c && heat >= 0.) {
                    return Err("unresolved absorption");
                }
                loss += heat;
                arrived[0] = Some(now);
                arrived[1] = Some(now);
                after_write = reader;
                continue;
            }
            if i < 2 {
                let exchange = front[i].absorb(reader)?;
                reader = exchange.after;
                loss += exchange.heat;
                after_write = reader;
            } else {
                let exchange = front[i].reflect(reader)?;
                origins[i - 2] = reader.x;
                output[i - 2] = exchange.outgoing.ok_or("lost output")?;
                reader = exchange.after;
                first.get_or_insert(reader);
            }
            arrived[i] = Some(now);
        }
        let [Some(a), Some(b), Some(l), Some(r)] = arrived else {
            return Err("missing return");
        };
        let arrivals = [l, r];
        for i in 0..2 {
            ends[i] = ends[i].after(now - turn[2 + i]);
            if !ends[i].valid()
                || side[i] * origins[i] + c * (now - arrivals[i]) >= side[i] * ends[i].x
            {
                return Err("output already at a mirror");
            }
        }
        let price = scale.light[0] + scale.light[1] + 2. * self.energy;
        let residual = scale.arms[0].energy() + scale.arms[1].energy() + price
            - loss
            - arms[0].energy()
            - arms[1].energy()
            - reader.kinetic()
            - ends[0].kinetic()
            - ends[1].kinetic()
            - output[0].energy
            - output[1].energy;
        let momentum_error = arms[1].momentum() - arms[0].momentum()
            + reader.momentum()
            + ends[0].momentum()
            + ends[1].momentum()
            + output[0].momentum()
            + output[1].momentum()
            - (scale.arms[1].momentum() - scale.arms[0].momentum());
        check(residual, momentum_error)?;
        Ok(Relay {
            deposits: [a, b],
            after_write,
            turns: [turn[2], turn[3]],
            incident: [front[2].energy, front[3].energy],
            arrivals,
            after_first: first.ok_or("lost reader turn")?,
            output,
            origins,
            reader,
            ends,
            arms,
            price,
            residual,
            momentum_error,
        })
    }
}
